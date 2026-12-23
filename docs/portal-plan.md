# Plan: Öffentliches Portal für PPC-Seal

*English: [portal-plan.md](en/portal-plan.md)*

Stand 18.12.2026 (Version 0.2.3, nach Wolfgangs Antworten vom 18.12.2026, 00:00). Auftrag Wolfgang Preier vom 17.12.2026, 23:24 Wiener Zeit. Dieser Plan ist die Grundlage für alle Stufen; jede Stufe wird erst nach Freigabe des Plans gebaut. Änderungen am Plan kommen mit Version und CHANGELOG-Eintrag in dieses Dokument.

## 1. Ziel

Unter `https://seals.ppc.at/` entsteht ein schlichtes, professionelles Portal (Deutsch und Englisch, weitere Sprachen seit 0.3.1, siehe [sprachen.md](sprachen.md)) mit:

1. **Einstiegsseite (anonym):** was PPC-Seal ist, kostenlos, Anmeldeformular, Login-Knopf, Link zum Support, Download der CRA-Dokumente mit Siegel.
2. **Anmeldeformular** für Softwareentwickler in beruflicher Tätigkeit (Firmen und Einzelunternehmer), **weltweit**. Privatpersonen sind ausgeschlossen, weil sie keine CRA-Pflichten haben. Jede Anfrage prüft Wolfgang Preier persönlich; erst nach Freigabe entsteht ein Konto.
3. **Login nur mit Passkey plus Code per E-Mail**, ohne Passwort.
4. **Supportseite** mit Anfrage für technischen Support oder MFA-Reset (Passkey verloren).
5. **Kontobereich:** Liste aller versiegelten Dokumente mit allen Daten und Nachweis-Download, Kontingent, API-Zugang, Konto endgültig löschen.
6. **Kontingent:** 100 Siegel zum Start, dazu 10 Siegel je Monat, **kumulativ** (wer lange nichts versiegelt, spart an). Das Kontingent soll nur verhindern, dass Unsinn gespeichert wird (Abschnitt 3.6).
7. **CRA-Dokumente von PPC-Seal selbst**, für jeden anonym herunterladbar, jeweils mit eigenem Siegel (Nachweis).

Grundsätze: so viel wie möglich statisches HTML und CSS, JavaScript nur wo nötig (Passkey, Hash im Browser, Proof-of-Work gegen Bots), barrierefrei nach WCAG 2.2 AA, alle Sicherheitsfunktionen, keine fremden Server (keine CDNs, keine fremden Schriften, kein Tracking).

## 2. Architektur

```
Internet ──HTTPS──▶ sedat (TLS mit öffentlichem Zertifikat, Ratenbegrenzung, Sicherheitsköpfe)
                      ├── /                    → Seda 127.0.0.1:9080   (statische Seiten, im RAM)
                      ├── /de/ /en/ /assets/   → Seda
                      ├── /cra/                → Seda (Dokumente + Nachweise)
                      ├── /portal/api/         → seal-portal 127.0.0.1:8093 (neu)
                      └── /v1/ /log/ /schluessel/ /siegel/ → seal-api 127.0.0.1:8092 (besteht)

seal-portal ──HMAC v2──▶ M-Con 127.0.0.1:8687 (POST /v1/messages; Zustellung, SPF/DKIM und Warteschlange sind Sache von M-Con)
seal-portal ──SQL (eigene Rolle)──▶ PostgreSQL (Schema portal; liest Einträge von seal-api nur lesend)
seal-api    ──SQL──▶ PostgreSQL (prüft Kontingent beim Einreichen)
```

* **TLS nur außen:** Das öffentliche Zertifikat liegt ausschließlich bei sedat. Intern laufen alle Dienste nur auf `127.0.0.1`; jede interne Schnittstelle ist mit geheimen Schlüsseln abgesichert: seal-api (HMAC je Mandant, besteht), M-Con (HMAC v2, `key_id` `seal-portal`), PostgreSQL (eigene Rolle je Dienst mit Passwort aus Datei, Socket statt TCP). Geheimnisse liegen unter `/etc/seal/` (root, 0600) und kommen über systemd `LoadCredential` in die Dienste, nie in Umgebungsvariablen oder ins Repository.
* **seal-portal** wird ein eigenes Programm (neues Crate `crates/seal-portal`, Rust, axum wie seal-api). Grund: Das öffentliche Formular ist die größte Angriffsfläche und soll den Log-Schreiber `seal-api` nicht berühren. Eigener Systembenutzer `portal`, eigene DB-Rolle mit minimalen Rechten.
* **Seda** liefert alle Seiten aus dem RAM; sie werden beim Bauen aus Vorlagen und Sprachdateien erzeugt (Abschnitt 4). Seda nimmt nur `GET`/`HEAD` an; Formulare gehen per `POST` an `/portal/api/…`, die Antwort ist eine Weiterleitung (303) auf eine statische Bestätigungs- oder Fehlerseite. So funktionieren Anmeldung und Support auch ohne JavaScript.
* **Startseite bisher:** `seal-api` liefert `/` selbst aus. Mit Stufe 1 übernimmt Seda `/`; seal-api behält nur `/v1/`, `/log/`, `/schluessel/`, `/siegel/`. nginx und Apache bekommen die gleiche Aufteilung (statisches Verzeichnis statt Seda).

## 3. Abläufe

### 3.1 Anmeldung (Neukunde)

1. Formular ausfüllen (Felder siehe 3.2), Nutzungsbedingungen und Datenschutzhinweis bestätigen, Proof-of-Work (ALTCHA, selbst gehostet wie bei PPCWeb; ohne JavaScript ersatzweise Wartezeit plus Ratenbegrenzung), unsichtbares Honigtopf-Feld.
2. `seal-portal` speichert die Anfrage im Zustand `unbestaetigt` und schickt über M-Con einen Bestätigungslink an die angegebene E-Mail (gültig 24 h, Double-Opt-in). Die Antwortseite sagt immer dasselbe, egal ob die Adresse schon bekannt ist (kein Ausspähen von Adressen).
3. Nach Klick: Zustand `zu_pruefen`, Mail an Wolfgang (nur Kurzinfo und Anfragenummer, keine vollständigen Daten in der Mail).
4. Wolfgang prüft auf dem Server mit `seal-portal anfrage liste|zeigen|annehmen|ablehnen|rueckfrage` (Verwaltung bewusst nur per SSH, keine Admin-Weboberfläche im Internet). Prüfgrundlage sind ausschließlich die behördlich prüfbaren Nachweise aus 3.2; `seal-portal` zeigt zu jedem Nachweis den Link auf den amtlichen Eintrag und prüft EU-UID-Nummern auf Befehl automatisch über VIES.
5. Bei Annahme: Konto und Mandant (wie `seal-api mandant anlegen`) entstehen, 100 Startsiegel, Einladungslink per Mail (einmalig, 72 h). Bei Ablehnung: Mail mit kurzer Begründung; Daten werden nach der Frist in Abschnitt 5.2 gelöscht.

### 3.2 Angaben im Formular und Identitätsnachweis

Pflicht ist nur, was zur Identifizierung und zum Nachweis nötig ist (Datenminimierung, Art. 5 und 25 DSGVO). Vorgabe Wolfgang (18.12.2026): **kein Foto, keine Ausweiskopie**. Als Nachweis gilt nur, was **bei einer Behörde oder einer behördlich beaufsichtigten Stelle öffentlich nachprüfbar** ist. Domain, DNS-Eintrag, Website, Repository, GitHub- oder Facebook-Konto sind **kein** Nachweis (dürfen als Zusatzinformation angegeben werden, zählen aber nicht).

**Stammdaten**

| Feld | Pflicht |
|---|---|
| Art: Firma (juristische Person, Gesellschaft) oder Einzelunternehmer (natürliche Person mit eingetragener beruflicher Tätigkeit) | ja |
| Name der Firma laut Register bzw. Vor- und Nachname laut Register | ja |
| Rechtsform (bei Firmen) | ja |
| Sitz bzw. Geschäftsanschrift laut Register (Straße, PLZ, Ort, Land) | ja |
| Ansprechperson (Name, Funktion) | bei Firmen ja |
| E-Mail für das Konto | ja |
| Telefon | ja (für Rückfragen und MFA-Reset) |
| Software/Produkt, das versiegelt werden soll, und Zweck (CRA-Dokumentation, SBOM, Release-Artefakte) | ja |
| Website, Repository (nur Zusatzinformation, kein Nachweis) | nein |
| Bevorzugte Sprache (de/en) | ja |
| Bestätigung: Angaben wahr, Nutzungsbedingungen und Datenschutzhinweis gelesen, Tätigkeit ist beruflich | ja |

**Nachweise (mindestens einer, mehrere möglich)**

Jeder Nachweis besteht aus: Art, Land, ausstellende Behörde oder Register (Auswahl aus einer Liste mit Link, oder „andere Stelle“ mit Name und Link), Nummer, Link auf den öffentlichen Eintrag (falls das Register direkte Links kennt). Der Name im Nachweis muss genau dem Namen im Formular entsprechen.

| Art | Beispiele für amtliche Prüfstellen (Liste wird gepflegt in `portal/register.toml`) |
|---|---|
| Umsatzsteuer-Identifikationsnummer (EU) | VIES der Europäischen Kommission (prüft Gültigkeit und meist Name und Anschrift) |
| Eintrag im Handels-/Firmenregister | AT Firmenbuch (über justiz.gv.at), DE Handelsregister, EU-weit BRIS über das Europäische Justizportal, CH Zefix/UID-Register, UK Companies House, US Business-Entity-Suche des jeweiligen Secretary of State, weitere je Land |
| Eintrag im Gewerberegister (Einzelunternehmer) | AT GISA, entsprechende Register anderer Länder, soweit öffentlich |
| Legal Entity Identifier (LEI, ISO 17442) | GLEIF-Suche; weltweit, von akkreditierten Stellen unter Aufsicht des Regulatory Oversight Committee ausgegeben, auch für Einzelunternehmer erhältlich. Empfohlener Weg für Länder ohne öffentlich durchsuchbares Register |
| Anderer behördlich prüfbarer Nachweis | Name der Behörde und Link auf die amtliche Prüfmöglichkeit; Wolfgang entscheidet im Einzelfall |

Die Liste der Prüfstellen erscheint im Formular als Auswahl je Land mit direktem Link zur amtlichen Suche, damit Antragsteller sehen, was gemeint ist. Sie wächst mit; neue Länder sind ein Eintrag in `portal/register.toml`. Der Antrag lässt sich ohne Nachweis nicht absenden.

### 3.3 Login (Passkey plus E-Mail-Code)

* **Erster Zugang** über den Einladungslink: Passkey anlegen (WebAuthn, `userVerification=required`, `residentKey=required`), danach Bestätigung mit 6-stelligem Code per E-Mail. Empfehlung im Konto: einen zweiten Passkey (zweites Gerät oder Sicherheitsschlüssel) hinterlegen, damit ein verlorenes Gerät nicht gleich den Support braucht.
* **Jeder Login:** Knopf „Anmelden“ → Passkey (ohne Benutzername, „discoverable credential“) → Code per E-Mail (6 Ziffern, 10 Minuten gültig, höchstens 5 Versuche, dann 15 Minuten Sperre) → Sitzung.
* **Sitzung:** Cookie `__Host-ppcseal` (`Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/`), nur zufällige Kennung, Inhalt serverseitig; 30 Minuten Leerlauf, höchstens 12 Stunden. Zusätzlich CSRF-Token in jedem Formular und Prüfung von `Origin`. Dieses Cookie ist technisch notwendig, daher kein Cookie-Banner (§ 165 Abs. 3 TKG 2021).
* **Heikle Aktionen** (Konto löschen, API-Schlüssel neu, Passkey entfernen) verlangen einen frischen Passkey-Nachweis.
* WebAuthn braucht JavaScript; die Seite erklärt das in einem `<noscript>`-Hinweis.

### 3.4 Support und MFA-Reset

* Formular mit Auswahl **„Technischer Support“** oder **„MFA-Reset (Passkey verloren)“**, Kontonummer oder E-Mail, Beschreibung. Bestätigung der E-Mail wie in 3.1; Weiterleitung an Wolfgang über M-Con, Eingangsbestätigung an den Kunden mit Vorgangsnummer.
* **MFA-Reset** nur nach persönlicher Prüfung durch Wolfgang (Rückruf an die hinterlegte Telefonnummer, Antwort von der hinterlegten Adresse, erneuter Abgleich mit dem amtlichen Nachweis aus 3.2). Danach `seal-portal konto mfa-reset <konto>`: alle Passkeys gesperrt, alle Sitzungen beendet, neuer Einladungslink. Der Kunde bekommt zusätzlich an die alte Adresse eine Info-Mail (Schutz vor Übernahme).

### 3.5 Kontobereich

* **Versiegelte Dokumente:** Tabelle mit Hash (SHA-256), Bezug (vom Kunden vergebener Name), Log-Jahr und Index, Zeitpunkt der Aufnahme, Checkpoint, Tagessiegel (sobald D1 zweiter Teil fertig ist), Status, Download des Nachweises (`ppc-nachweis/1`, JSON). Filter nach Zeitraum, Export als CSV und JSON. Seitenweise, ohne JavaScript bedienbar.
* **Neues Dokument versiegeln** direkt im Browser: Datei wählen, der Hash wird lokal mit WebCrypto berechnet, **die Datei verlässt den Rechner nicht**; nur der Hash geht an den Dienst. (Vorschlag, siehe V3.)
* **API-Zugang:** Mandanten-ID, HMAC-Schlüssel neu erzeugen (wird nur einmal angezeigt), Link auf `docs/api.md`.
* **Kontingent:** aktuelles Guthaben, bisher verbraucht, nächste Gutschrift.
* **Konto endgültig löschen:** Bestätigung mit Passkey und Eingabe des Firmennamens; danach Kontodaten, Passkeys, Sitzungen, Anfragen und Support-Vorgänge gelöscht, Mandant gesperrt. **Einträge im Transparenz-Log bleiben** (Hashes sind unveränderlich und für Dritte prüfbar); nur die Verbindung zum gelöschten Konto entfällt. Das steht vorher deutlich auf der Seite und im Datenschutzhinweis. Abschluss-Mail an den Kunden.

### 3.6 Kontingent (Entscheidung Wolfgang, 18.12.2026)

* Jeder Hash, der neu in das Log eingetragen wird, ist ein **Siegel**. Bereits vorhandene Hashes zählen nicht.
* **Guthaben:** 100 bei der Freigabe des Kontos, dazu **10 am Ersten jedes Monats**, ohne Obergrenze angespart (kumulativ). Beispiel: Wer 5 Jahre nichts versiegelt, hat danach 100 + 5 × 12 × 10 = 700 Siegel frei. Der Zweck ist nur, Unsinn im Log zu verhindern.
* Umsetzung ohne Zeitgeber: Guthaben = 100 + 10 × (Anzahl Monatsersten seit der Freigabe) + Sondergutschriften − verbrauchte Siegel; berechnet beim Einreichen.
* Geprüft wird in `seal-api` beim `POST /v1/hashes` in derselben Datenbanktransaktion wie das Eintragen; reicht das Guthaben nicht für alle neuen Hashes der Anfrage, wird **keiner** eingetragen und die API antwortet `429` mit dem Fehlercode `kontingent_erschoepft` und dem aktuellen Guthaben (in `docs/api.md` beschrieben). Der Kontobereich nutzt denselben Weg.
* Sondergutschriften setzt Wolfgang mit `seal-portal konto gutschrift <konto> <anzahl> <grund>`; sie werden protokolliert.

### 3.7 CRA-Dokumente mit Siegel

* Bereich `/cra/` auf der Einstiegsseite, anonym, ohne Login: EU-Konformitätserklärung, Informationen und Anleitungen für Nutzer (CRA Anhang II), Unterstützungszeitraum, Richtlinie zur Offenlegung von Schwachstellen (SECURITY.md), SBOM (CycloneDX) je Version, Sicherheitsbericht je Version, `SHA256SUMS`, Release-Notizen.
* Jedes Dokument wird mit PPC-Seal selbst versiegelt (eigener Mandant `ppc-seal-selbst`, nicht kontingentiert); neben jeder Datei liegt der Nachweis `<datei>.nachweis.json`. Die Seite erklärt in zwei Sätzen, wie man den Nachweis mit `seal-verify` prüft (sobald D2 fertig ist; bis dahin mit `curl` und dem öffentlichen Log).
* Erzeugt werden die Dateien aus der Release-Pipeline (`release.yml`); das Versiegeln erledigt ein Befehl auf dem Server (`seal-portal cra versiegeln <release>`), weil die CI keinen Zugriff auf den Server hat.
* Zusätzlich `/.well-known/security.txt` (RFC 9116) mit Kontakt, Ablaufdatum und Link auf die Richtlinie.

## 4. Seiten, Sprachen, Gestaltung

* **Aufbau:** `/` leitet anhand von `Accept-Language` nicht automatisch um, sondern zeigt eine schlanke Sprachwahl mit Englisch als Rückfall (statisch, keine Logik nötig); Seiten unter `/de/…` und `/en/…`, gleiche Pfade in jeder Sprache, `hreflang`-Verweise, Sprachumschalter auf jeder Seite.
* **Seiten je Sprache:** Start, Anmeldung, Anmeldung-Bestätigung, Login, Konto (Dokumente, API, Kontingent, Löschen), Support, CRA-Dokumente, Impressum, Datenschutz, Nutzungsbedingungen, Barrierefreiheit, Fehlerseiten (404, 429, 500).
* **Mehrsprachigkeit vorbereitet:** Vorlagen in `portal/vorlagen/`, Texte je Sprache in `portal/texte/de.toml` und `en.toml`; ein kleines Bauprogramm (`seal-portal bauen` oder eigenes Crate) erzeugt das fertige Verzeichnis `portal/dist/`. Eine neue Sprache ist eine neue Textdatei. Ein Test prüft, dass jede Sprache jeden Schlüssel hat. Texte des Servers (E-Mails, Fehlermeldungen) liegen in denselben Dateien.
* **Gestaltung:** Logo als SVG (`portal/assets/ppc-logo.svg`, nachgezeichnet aus `Logo1.jpg` in Google Drive `ppc-sealservice/images`), Farben aus dem Logo: Schwarz, Weiß, Gelb `#FFBE00` (für Akzente, nicht für Text auf Weiß, weil der Kontrast nicht reicht). Systemschriften, kein Schriften-Download. Eine CSS-Datei, hell und dunkel nach `prefers-color-scheme`, mobil zuerst.
* **Barrierefreiheit (WCAG 2.2 AA, EN 301 549):** semantisches HTML, Sprungmarke „Zum Inhalt“, sichtbarer Fokus, alle Felder mit `<label>`, Fehlermeldungen am Feld und gesammelt oben mit `aria-describedby`, `autocomplete`-Attribute, Kontrast mindestens 4,5:1, Bedienung nur mit Tastatur, Zoom bis 400 %, `prefers-reduced-motion`, Alternativtext für das Logo, keine Zeitlimits ohne Hinweis, Proof-of-Work ohne Bilderrätsel. Erklärung zur Barrierefreiheit als eigene Seite.

## 5. Sicherheit und Recht

### 5.1 Sicherheit

* Köpfe von sedat für alle Antworten: `Content-Security-Policy` ohne `unsafe-inline` (`default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; form-action 'self'; connect-src 'self'; worker-src 'self' blob:; frame-ancestors 'none'; base-uri 'none'`), `Strict-Transport-Security` mit `includeSubDomains; preload`, `X-Content-Type-Options`, `Referrer-Policy: no-referrer`, `Permissions-Policy` (bisher), `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin`. Kein Inline-Skript, kein Inline-Stil.
* Ratenbegrenzung doppelt: sedat je IP, `seal-portal` je IP und je E-Mail-Adresse (Anmeldung, Login-Code, Support).
* Eingaben: Längenbegrenzung, Normalisierung (Unicode NFC), Ablehnen von Steuerzeichen, Ausgabe nur maskiert; E-Mails aus festen Vorlagen, keine Kundentexte im Betreff.
* Datenbank: E-Mail-Codes und Einladungs-Token nur als Hash gespeichert, Passkeys nur öffentlicher Schlüssel; Sicherungen verschlüsselt.
* Protokoll sicherheitsrelevanter Ereignisse (Login, fehlgeschlagene Codes, MFA-Reset, Löschung) ohne Inhalte, 90 Tage.
* Abhängigkeiten über `cargo deny`, Sicherheitsbericht und SBOM wie bisher; `seal-portal` kommt in `ci/sicherheitsbericht.sh` und die SBOM.

### 5.2 Rechtliche Pflichten (Österreich, EU)

Kein Rechtsrat; vor dem öffentlichen Start sollte jemand mit Rechtsbefugnis die Texte gegenlesen.

| Thema | Grundlage | Umsetzung |
|---|---|---|
| Impressum | § 5 ECG, § 25 MedienG, § 14 UGB (falls im Firmenbuch) | eigene Seite, Daten aus `[workspace.metadata.hersteller]` |
| Datenschutzhinweis | Art. 13 DSGVO | Zweck, Rechtsgrundlage (Art. 6 Abs. 1 lit. b für Konto, lit. f für Sicherheitsprotokolle), Speicherdauer, Rechte, Beschwerde bei der Datenschutzbehörde |
| Verzeichnis der Verarbeitungen, TOM | Art. 30, 32 DSGVO | `docs/datenschutz-intern.md` (nicht öffentlich nötig, aber im Repo) |
| Speicherfristen | Art. 5 Abs. 1 lit. e DSGVO | unbestätigte Anfragen 7 Tage, abgelehnte 6 Monate, Sicherheitsprotokolle 90 Tage, Kontodaten bis zur Löschung |
| Löschen vs. Log | Art. 17 DSGVO | Log enthält nur Hashes und eine zufällige Mandanten-ID; nach der Löschung ist sie keiner Person mehr zuordenbar. Deutlich offenlegen. |
| Cookies | § 165 Abs. 3 TKG 2021 | nur technisch notwendiges Sitzungs-Cookie, kein Banner |
| Nutzungsbedingungen | ABGB, KSchG | auch für kostenlosen Dienst: Leistungsbeschreibung, keine Verfügbarkeitszusage, Haftung, Kündigung, Kontingent, anwendbares Recht |
| Barrierefreiheit | BaFG (seit 28.6.2025), WCAG 2.2 AA | Kleinstunternehmen sind bei Dienstleistungen ausgenommen; wird trotzdem eingehalten und erklärt |
| CRA | Verordnung (EU) 2024/2847 | Meldepflichten gelten seit 11.9.2026, alles andere ab 11.12.2027; Dokumente unter `/cra/`, `security.txt` |
| Begriff „Siegel“ | eIDAS (VO 910/2014 i. d. F. 2024/1183), UWG | Pflichthinweis auf den Seiten, siehe 5.3 |
| NIS2 | NISG 2026 | Einschätzung mit Begründung auf den Seiten, siehe 5.3 |
| Verbraucher | KSchG, VGG | nur Unternehmer in beruflicher Tätigkeit (Entscheidung 18.12.2026); Bestätigung im Formular, Nutzungsbedingungen schließen Verbraucher aus |

### 5.3 Pflichthinweise zu CRA, eIDAS und NISG

Vorgabe Wolfgang (18.12.2026): Es muss ausdrücklich darauf hingewiesen werden, dass PPC-Seal nach den Bestimmungen des CRA erstellt ist, aber nach eIDAS und UWG kein qualifiziertes elektronisches Siegel darstellt, und dass PPC-Seal als kostenloser Open-Source-Dienst ohne Gewinnabsicht nicht unter das NISG 2026 fällt.

Textentwurf (Startseite kurz, Nutzungsbedingungen und eigene Seite „Rechtliche Einordnung“ ausführlich):

> **Was PPC-Seal ist:** PPC-Seal ist ein kostenloser Dienst ohne Gewinnabsicht, betrieben mit Open-Source-Software auf einer Open-Source-Plattform, für alle Softwareentwickler, die ihre Unterlagen nach dem Cyber Resilience Act (Verordnung (EU) 2024/2847) nachweisbar unverändert aufbewahren müssen, etwa SBOM, technische Dokumentation, Konformitätserklärung oder Sicherheitsberichte. Der Dienst selbst wurde nach den Vorgaben des CRA entwickelt und dokumentiert. Jedes Siegel ist ohne PPC unabhängig prüfbar.
>
> **Was PPC-Seal nicht ist:** PPC-Seal ist kein Vertrauensdiensteanbieter im Sinne der eIDAS-Verordnung (EU) 910/2014. Ein Siegel von PPC-Seal ist **kein qualifiziertes elektronisches Siegel** und kein qualifizierter elektronischer Zeitstempel; es hat nicht die Rechtswirkungen nach Art. 35 Abs. 2 und Art. 41 Abs. 2 eIDAS.
>
> **NISG 2026:** Nach unserer Einschätzung unterliegt PPC-Seal nicht dem NISG 2026: Der Dienst wird nicht gegen Entgelt erbracht und ist daher kein Vertrauensdienst im Sinne von Art. 3 Nr. 16 eIDAS („in der Regel gegen Entgelt erbracht“), und der Betreiber erreicht als Kleinstunternehmen nicht die Größenschwellen der übrigen erfassten Sektoren.

Anmerkungen zur Formulierung (warum sie vom Wortlaut der Vorgabe abweicht):

* **„nach CRA gültiges Siegelservice“** steht so nicht im Text: Der CRA kennt weder Siegeldienste noch eine Zulassung oder „Gültigkeit“ solcher Dienste. Eine solche Aussage könnte selbst als irreführende Angabe nach § 2 UWG gelten. Sicher und trotzdem deutlich ist: „nach den Vorgaben des CRA entwickelt und dokumentiert“ und „unterstützt bei den Pflichten des CRA“.
* **„unterliegt nicht dem NISG“** ist eine rechtliche Schlussfolgerung; „kostenlos“ und „Open Source“ allein nehmen nicht aus. Tragend ist die Begründung oben (kein Entgelt, damit kein Vertrauensdienst nach eIDAS; Kleinstunternehmen). Deshalb „nach unserer Einschätzung“ mit Begründung. Die Begründung hängt an der Unentgeltlichkeit: PPC-Seal bleibt kostenlos (Entscheidung Wolfgang 18.12.2026: Preise und Abrechnung gestrichen). Sollte sich das je ändern, ist die Einschätzung neu zu machen.
* **CRA für PPC-Seal selbst:** Freie Open-Source-Software, die nicht im Rahmen einer Geschäftstätigkeit bereitgestellt wird, fällt nicht unter den CRA (Erwägungsgründe 18 und 19). Die CRA-Dokumente von PPC-Seal sind daher als **freiwillig nach den Vorgaben des CRA** erstellt zu bezeichnen, nicht als Pflichterfüllung.
* Kein Rechtsrat; vor dem öffentlichen Start sollte jemand mit Rechtsbefugnis die Texte gegenlesen.

## 6. Entscheidungen (Wolfgang, 18.12.2026)

* **F1 Kontingent:** kumulativ, 100 zum Start und 10 je Monat (3.6).
* **F2 E-Mail:** Absender und Antwortadresse `sealservice@ppc.at`. Zustellung, SPF, DKIM und DMARC regelt M-Con. Einbindung nach `docs/API.md` von M-Con: `POST /v1/messages` mit HMAC v2 (`X-MCon-Key`, `X-MCon-Timestamp`, `X-MCon-Nonce`, `X-MCon-Signature`) und `Idempotency-Key` (= Ereignis-ID in `seal-portal`, damit nichts doppelt geht); eigener Client `seal-portal` in M-Con mit `allowed_from: [sealservice@ppc.at]` und eigenem Secret (≥ 32 Byte) in `/etc/seal/mcon.secret`; `reply_to` `sealservice@ppc.at`; Status über `GET /v1/messages/{id}`.
* **F3 Kundenkreis:** nur Entwickler in beruflicher Tätigkeit; Privatpersonen nicht.
* **F4 Länder:** weltweit; daher international gültige, behördlich prüfbare Nachweise (3.2).
* **F5 Logo:** als Vektor aus `Logo1.jpg` nachgezeichnet: `portal/assets/ppc-logo.svg` (hell), `ppc-logo-dunkel.svg` (Dunkelmodus, weiße Schrift, weißer Rand um den Pinguin), dazu PNG mit transparentem Hintergrund (1972 × 1022). Einbindung mit `<picture>` und `prefers-color-scheme`, ohne Inline-Stil.
* **F6 Server:** Seda, sedat und M-Con laufen bereits auf kmbhelp. PPC-Seal bekommt in Seda eine eigene Site auf eigenem Port, in sedat einen eigenen Host-Eintrag `seals.ppc.at` und in M-Con einen eigenen Client.

## 7. Vorschläge

* **V1** Im Text immer „Siegel von PPC-Seal“ sagen, nie „elektronisches Siegel“ allein; Pflichthinweis aus 5.3 in der Fußzeile jeder Seite verlinken.
* **V2** Die Einschätzung zu NISG und eIDAS aus 5.3 vor dem Start einmal gegenlesen lassen und bei jeder Änderung am Preismodell neu prüfen.
* **V3** „Im Browser versiegeln“ (Hash lokal mit WebCrypto) senkt die Einstiegshürde stark und bleibt datensparsam.
* **V4** Zwei Passkeys je Konto empfehlen, damit MFA-Resets selten werden.
* **V5** Admin nur per SSH-Befehl, keine Admin-Weboberfläche: kleinste Angriffsfläche.
* **V6** Statusseite (D4) später unter `/status/` als statische Seite, die ein Zeitgeber neu schreibt.
* **V7** Mails ohne Links mit Nachverfolgung, Klartext plus einfaches HTML, Texte in beiden Sprachen aus den Sprachdateien.

## 8. Stufen

Jede Stufe ist ein prüfbarer Schritt: eigene Version, CHANGELOG, Commit direkt in `main`, Tag (pusht Wolfgang), Sicherung als Git-Bundle in Google Drive `ppc-sealservice` und in `sicherung/`. Eine Stufe beginnt erst, wenn die vorige abgenommen ist.

| Stufe | Version | Inhalt | Abnahme |
|---|---|---|---|
| 0 | 0.2.1, 0.2.2 | Dieser Plan; 0.2.2 mit Wolfgangs Entscheidungen und dem Logo als SVG | Wolfgang gibt Plan frei |
| 1 ✓ | 0.3.0 | **Fertig 18.12.2026** ([portal.md](portal.md)). Statische Seiten DE/EN: Start, Impressum, Datenschutz, Nutzungsbedingungen, Rechtliche Einordnung (5.3), Barrierefreiheit, Fehlerseiten, CRA-Bereich (noch ohne Siegel); Bauprogramm für Vorlagen und Texte; Seda-Site, sedat-Routen, Sicherheitsköpfe; nginx/Apache gleichgezogen | Seiten im Browser, alle Tests grün |
| 2 | 0.4.0 | `seal-portal` Grundgerüst, Datenbankschema, Anmeldeformular mit ALTCHA, Double-Opt-in über M-Con, Prüfbefehle für Wolfgang | Probe-Anmeldung bis zur Freigabe |
| 3 | 0.5.0 | Einladung, Passkey anlegen, Login mit Passkey plus E-Mail-Code, Sitzungen | Login mit zwei Geräten |
| 4 | 0.6.0 | Kontobereich: Dokumentliste, Nachweis-Download, Export, API-Schlüssel, Kontingent in `seal-api`, Versiegeln im Browser, Konto löschen | Ablauf von Anmeldung bis Löschung |
| 5 | 0.7.0 | Supportseite, MFA-Reset-Ablauf | Reset an einem Testkonto |
| 6 | 0.8.0 | CRA-Dokumente versiegeln (Mandant `ppc-seal-selbst`), Nachweise neben den Dateien, `security.txt` | Nachweis eines Dokuments von außen geprüft |
| 7 | 0.9.0 | Inbetriebnahme auf kmbhelp: Installationsdoku, Neustart, Fehlersuche, externe Prüfungen (Abschnitt 9.2), Behebung der Funde | Alle externen Prüfungen bestanden |

## 9. Tests

### 9.1 Intern (in der CI bei jedem Push)

* Rust: Einheitstests, Ablauftests mit PostgreSQL (wie bisher), `cargo fmt`, `cargo clippy -D warnings`, `cargo deny`.
* Bauprogramm: jede Sprache hat jeden Textschlüssel; erzeugtes HTML gültig (HTML-Prüfer `vnu`), keine toten internen Links, kein Inline-Skript oder -Stil (Prüfung gegen die CSP).
* Barrierefreiheit automatisch mit axe-core über Playwright (Chromium) auf jeder Seite in beiden Sprachen, plus Tastaturtest der Formulare.
* Ende-zu-Ende mit Playwright: Anmeldung inkl. Bestätigungsmail (M-Con im Testmodus bzw. Attrappe), Freigabe per Befehl, Passkey mit virtuellem WebAuthn-Gerät, E-Mail-Code, Dokument versiegeln, Nachweis laden, Kontingent erschöpft, Support, MFA-Reset, Konto löschen.
* Sicherheit: Tests für CSRF, Sitzungsablauf, Ratenbegrenzung, falsche Codes, Wiederverwendung von Token, Formularfelder mit Steuerzeichen und überlangen Eingaben.

### 9.2 Extern (vor der Freigabe, Ergebnis in `docs/pruefberichte/`)

* TLS: SSL Labs (Ziel A+), `testssl.sh`.
* Köpfe: Mozilla HTTP Observatory (Ziel A+), securityheaders.com.
* HTML/CSS: W3C Validator.
* Barrierefreiheit: WAVE, manuelle Prüfung mit Screenreader (NVDA unter Windows) und nur Tastatur.
* Mail: mail-tester.com (SPF, DKIM, DMARC).
* Angriffstest mit OWASP ZAP (Basis-Scan) gegen das Portal.
* Manuelle Abnahme durch Wolfgang je Stufe nach einer Prüfliste in `docs/portal-abnahme.md`.

## 10. Dokumentation, die mitwächst

`docs/portal-plan.md` (dieser Plan), `docs/portal.md` (Aufbau und Betrieb), `docs/api.md` (Kontingent-Fehler), `docs/installation.md`, `docs/neustart.md`, `docs/fehlersuche.md` (seal-portal, Seda, M-Con), `docs/datenschutz-intern.md`, `docs/portal-abnahme.md`, `deploy/` (Seda-Site, sedat-Routen, `seal-portal.service`, M-Con-Client), README mit Links auf alles Neue.
