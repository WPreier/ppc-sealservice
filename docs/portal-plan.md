# Plan: Öffentliches Portal für PPC-Seal

Stand 17.12.2026 (Version 0.2.1). Auftrag Wolfgang Preier vom 17.12.2026, 23:24 Wiener Zeit. Dieser Plan ist die Grundlage für alle Stufen; jede Stufe wird erst nach Freigabe des Plans gebaut. Änderungen am Plan kommen mit Version und CHANGELOG-Eintrag in dieses Dokument.

## 1. Ziel

Unter `https://seals.ppc.at/` entsteht ein schlichtes, professionelles Portal (Deutsch und Englisch, später weitere Sprachen) mit:

1. **Einstiegsseite (anonym):** was PPC-Seal ist, kostenlos, Anmeldeformular, Login-Knopf, Link zum Support, Download der CRA-Dokumente mit Siegel.
2. **Anmeldeformular** für Firmen und Einzelentwickler von Software. Jede Anfrage prüft Wolfgang Preier persönlich; erst nach Freigabe entsteht ein Konto.
3. **Login nur mit Passkey plus Code per E-Mail**, ohne Passwort.
4. **Supportseite** mit Anfrage für technischen Support oder MFA-Reset (Passkey verloren).
5. **Kontobereich:** Liste aller versiegelten Dokumente mit allen Daten und Nachweis-Download, Kontingent, API-Zugang, Konto endgültig löschen.
6. **Kontingent:** 100 Siegel zum Start, danach höchstens 10 Siegel je Kalendermonat (Auslegung siehe Abschnitt 6, Frage F1).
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

seal-portal ──HMAC v2──▶ M-Con 127.0.0.1:8687 ──SMTP──▶ Mailserver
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
4. Wolfgang prüft auf dem Server mit `seal-portal anfrage liste|zeigen|annehmen|ablehnen|rueckfrage` (Verwaltung bewusst nur per SSH, keine Admin-Weboberfläche im Internet). Optional automatische Hilfen: UID über VIES prüfen, DNS-TXT-Nachweis der Domain, Nachweis über GitHub/GitLab.
5. Bei Annahme: Konto und Mandant (wie `seal-api mandant anlegen`) entstehen, 100 Startsiegel, Einladungslink per Mail (einmalig, 72 h). Bei Ablehnung: Mail mit kurzer Begründung; Daten werden nach der Frist in Abschnitt 5.2 gelöscht.

### 3.2 Angaben im Formular

Pflicht ist nur, was zur Identifizierung und zum Nachweis nötig ist (Datenminimierung, Art. 5 und 25 DSGVO). **Keine Ausweiskopien** im Formular; falls im Einzelfall nötig, fragt Wolfgang gezielt nach.

| Feld | Firma | Einzelentwickler |
|---|---|---|
| Art (Firma / Einzelentwickler) | Pflicht | Pflicht |
| Name der Firma bzw. Vor- und Nachname | Pflicht | Pflicht |
| Rechtsform | Pflicht | – |
| Firmenbuch-/Handelsregisternummer und Gericht | Pflicht, falls eingetragen | – |
| UID-Nummer (USt-IdNr.) | wenn vorhanden | wenn vorhanden |
| Anschrift (Straße, PLZ, Ort, Land) | Pflicht | Pflicht |
| Ansprechperson (Name, Funktion) | Pflicht | – |
| E-Mail (bevorzugt mit der Domain der Website) | Pflicht | Pflicht |
| Telefon | freiwillig | freiwillig |
| Website | Pflicht | freiwillig |
| Öffentlicher Nachweis der Entwicklertätigkeit (Repository, Profil auf GitHub/GitLab, Produktseite) | freiwillig | Pflicht |
| Software/Produkt, das versiegelt werden soll, und Zweck (z. B. CRA-Dokumente, SBOM, Release-Artefakte) | Pflicht | Pflicht |
| Erwartete Menge je Monat | freiwillig | freiwillig |
| Bevorzugte Sprache (de/en) | Pflicht | Pflicht |
| Bestätigung: Angaben wahr, Nutzungsbedingungen, Datenschutzhinweis gelesen | Pflicht | Pflicht |

Optional bietet das Formular einen **Domain-Nachweis** an: Nach dem Absenden erscheint ein Wert, der als DNS-TXT `_ppc-seal.<domain>` oder unter `https://<domain>/.well-known/ppc-seal.txt` hinterlegt wird; `seal-portal` prüft ihn auf Befehl.

### 3.3 Login (Passkey plus E-Mail-Code)

* **Erster Zugang** über den Einladungslink: Passkey anlegen (WebAuthn, `userVerification=required`, `residentKey=required`), danach Bestätigung mit 6-stelligem Code per E-Mail. Empfehlung im Konto: einen zweiten Passkey (zweites Gerät oder Sicherheitsschlüssel) hinterlegen, damit ein verlorenes Gerät nicht gleich den Support braucht.
* **Jeder Login:** Knopf „Anmelden“ → Passkey (ohne Benutzername, „discoverable credential“) → Code per E-Mail (6 Ziffern, 10 Minuten gültig, höchstens 5 Versuche, dann 15 Minuten Sperre) → Sitzung.
* **Sitzung:** Cookie `__Host-ppcseal` (`Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/`), nur zufällige Kennung, Inhalt serverseitig; 30 Minuten Leerlauf, höchstens 12 Stunden. Zusätzlich CSRF-Token in jedem Formular und Prüfung von `Origin`. Dieses Cookie ist technisch notwendig, daher kein Cookie-Banner (§ 165 Abs. 3 TKG 2021).
* **Heikle Aktionen** (Konto löschen, API-Schlüssel neu, Passkey entfernen) verlangen einen frischen Passkey-Nachweis.
* WebAuthn braucht JavaScript; die Seite erklärt das in einem `<noscript>`-Hinweis.

### 3.4 Support und MFA-Reset

* Formular mit Auswahl **„Technischer Support“** oder **„MFA-Reset (Passkey verloren)“**, Kontonummer oder E-Mail, Beschreibung. Bestätigung der E-Mail wie in 3.1; Weiterleitung an Wolfgang über M-Con, Eingangsbestätigung an den Kunden mit Vorgangsnummer.
* **MFA-Reset** nur nach persönlicher Prüfung durch Wolfgang (z. B. Rückruf an die hinterlegte Telefonnummer, Antwort von der hinterlegten Adresse, Domain-Nachweis). Danach `seal-portal konto mfa-reset <konto>`: alle Passkeys gesperrt, alle Sitzungen beendet, neuer Einladungslink. Der Kunde bekommt zusätzlich an die alte Adresse eine Info-Mail (Schutz vor Übernahme).

### 3.5 Kontobereich

* **Versiegelte Dokumente:** Tabelle mit Hash (SHA-256), Bezug (vom Kunden vergebener Name), Log-Jahr und Index, Zeitpunkt der Aufnahme, Checkpoint, Tagessiegel (sobald D1 zweiter Teil fertig ist), Status, Download des Nachweises (`ppc-nachweis/1`, JSON). Filter nach Zeitraum, Export als CSV und JSON. Seitenweise, ohne JavaScript bedienbar.
* **Neues Dokument versiegeln** direkt im Browser: Datei wählen, der Hash wird lokal mit WebCrypto berechnet, **die Datei verlässt den Rechner nicht**; nur der Hash geht an den Dienst. (Vorschlag, siehe V3.)
* **API-Zugang:** Mandanten-ID, HMAC-Schlüssel neu erzeugen (wird nur einmal angezeigt), Link auf `docs/api.md`.
* **Kontingent:** verbraucht/verfügbar dieses Monats und Startguthaben.
* **Konto endgültig löschen:** Bestätigung mit Passkey und Eingabe des Firmennamens; danach Kontodaten, Passkeys, Sitzungen, Anfragen und Support-Vorgänge gelöscht, Mandant gesperrt. **Einträge im Transparenz-Log bleiben** (Hashes sind unveränderlich und für Dritte prüfbar); nur die Verbindung zum gelöschten Konto entfällt. Das steht vorher deutlich auf der Seite und im Datenschutzhinweis. Abschluss-Mail an den Kunden.

### 3.6 Kontingent

* Jeder Hash, der in das Log eingetragen wird, ist ein **Siegel**. Wiederholt eingereichte Hashes (bereits vorhanden) zählen nicht.
* Geprüft wird in `seal-api` beim `POST /v1/hashes` in derselben Datenbanktransaktion wie das Eintragen; ist das Kontingent erschöpft, antwortet die API mit `429` und dem Fehlercode `kontingent_erschoepft` (in `docs/api.md` beschrieben). Der Kontobereich nutzt denselben Weg.
* Vorschlag zur Auslegung (Frage F1): Jeder Monat bringt 10 Siegel, die verfallen am Monatsende; erst wenn sie aufgebraucht sind, wird das Startguthaben von 100 angegriffen. Kontingente pro Konto kann Wolfgang mit `seal-portal konto kontingent` ändern.

### 3.7 CRA-Dokumente mit Siegel

* Bereich `/cra/` auf der Einstiegsseite, anonym, ohne Login: EU-Konformitätserklärung, Informationen und Anleitungen für Nutzer (CRA Anhang II), Unterstützungszeitraum, Richtlinie zur Offenlegung von Schwachstellen (SECURITY.md), SBOM (CycloneDX) je Version, Sicherheitsbericht je Version, `SHA256SUMS`, Release-Notizen.
* Jedes Dokument wird mit PPC-Seal selbst versiegelt (eigener Mandant `ppc-seal-selbst`, nicht kontingentiert); neben jeder Datei liegt der Nachweis `<datei>.nachweis.json`. Die Seite erklärt in zwei Sätzen, wie man den Nachweis mit `seal-verify` prüft (sobald D2 fertig ist; bis dahin mit `curl` und dem öffentlichen Log).
* Erzeugt werden die Dateien aus der Release-Pipeline (`release.yml`); das Versiegeln erledigt ein Befehl auf dem Server (`seal-portal cra versiegeln <release>`), weil die CI keinen Zugriff auf den Server hat.
* Zusätzlich `/.well-known/security.txt` (RFC 9116) mit Kontakt, Ablaufdatum und Link auf die Richtlinie.

## 4. Seiten, Sprachen, Gestaltung

* **Aufbau:** `/` leitet anhand von `Accept-Language` nicht automatisch um, sondern zeigt eine schlanke Sprachwahl mit Englisch als Rückfall (statisch, keine Logik nötig); Seiten unter `/de/…` und `/en/…`, gleiche Pfade in jeder Sprache, `hreflang`-Verweise, Sprachumschalter auf jeder Seite.
* **Seiten je Sprache:** Start, Anmeldung, Anmeldung-Bestätigung, Login, Konto (Dokumente, API, Kontingent, Löschen), Support, CRA-Dokumente, Impressum, Datenschutz, Nutzungsbedingungen, Barrierefreiheit, Fehlerseiten (404, 429, 500).
* **Mehrsprachigkeit vorbereitet:** Vorlagen in `portal/vorlagen/`, Texte je Sprache in `portal/texte/de.toml` und `en.toml`; ein kleines Bauprogramm (`seal-portal bauen` oder eigenes Crate) erzeugt das fertige Verzeichnis `portal/dist/`. Eine neue Sprache ist eine neue Textdatei. Ein Test prüft, dass jede Sprache jeden Schlüssel hat. Texte des Servers (E-Mails, Fehlermeldungen) liegen in denselben Dateien.
* **Gestaltung:** Logo `Logo1.jpg` (Google Drive `ppc-sealservice/images`), Farben aus dem Logo: Schwarz, Weiß, Gelb (für Akzente, nicht für Text auf Weiß, weil der Kontrast nicht reicht). Systemschriften, kein Schriften-Download. Eine CSS-Datei, hell und dunkel nach `prefers-color-scheme`, mobil zuerst.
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
| Begriff „Siegel“ | eIDAS (VO 910/2014 i. d. F. 2024/1183), UWG | PPC-Seal ist **kein qualifizierter Vertrauensdienst**; die Seiten dürfen nicht den Eindruck eines „qualifizierten elektronischen Siegels“ erwecken (Hinweis V1) |
| NIS2 | NISG 2026 | prüfen, ob PPC-Seal als (nicht qualifizierter) Vertrauensdienst gilt; Ergebnis dokumentieren (Hinweis V2) |
| Verbraucher | KSchG, VGG | Vorschlag: Dienst nur für Unternehmer und Entwickler im Rahmen ihrer beruflichen Tätigkeit (Frage F3) |

## 6. Offene Fragen an Wolfgang

* **F1 Kontingent:** Gilt „100 zum Start, max. 10 je Monat“ wie in 3.6 vorgeschlagen (monatliche 10 zuerst, Startguthaben danach, nichts wird angespart)? Oder sind die 100 eine Obergrenze für den ersten Monat und danach 10?
* **F2 Absender der E-Mails:** z. B. `noreply@seals.ppc.at` (braucht SPF, DKIM und DMARC für `seals.ppc.at`) oder `noreply@ppc.at`? Antworten der Kunden an `support@ppc.at` oder `preier@ppc.at`?
* **F3 Kundenkreis:** nur Unternehmer und Entwickler in beruflicher Tätigkeit (einfachere Rechtslage) oder auch Privatpersonen?
* **F4 Länder:** Anmeldung weltweit oder nur EU/EWR (wegen Prüfbarkeit von UID und Firmenbuch)?
* **F5 Logo:** Gibt es das Logo als SVG oder PNG mit transparentem Hintergrund? Sonst wird `Logo1.jpg` verkleinert und als WebP plus JPEG eingebunden; für den Dunkelmodus bekommt es eine weiße Fläche.
* **F6 Seda und sedat auf kmbhelp:** Laufen beide schon dort (für PPCWeb)? Dann bekommt PPC-Seal in Seda eine eigene Site auf einem eigenen Port und in sedat einen eigenen Host-Eintrag.

## 7. Vorschläge

* **V1** Im Text immer „PPC-Seal-Nachweis“ bzw. „Siegel von PPC-Seal“ sagen und auf jeder Seite kurz erklären, dass es sich um einen unabhängig prüfbaren Integritätsnachweis handelt, nicht um ein qualifiziertes elektronisches Siegel nach eIDAS.
* **V2** NIS2/NISG 2026 kurz rechtlich klären lassen, bevor Fremdkunden aufgenommen werden.
* **V3** „Im Browser versiegeln“ (Hash lokal mit WebCrypto) senkt die Einstiegshürde stark und bleibt datensparsam.
* **V4** Zwei Passkeys je Konto empfehlen, damit MFA-Resets selten werden.
* **V5** Admin nur per SSH-Befehl, keine Admin-Weboberfläche: kleinste Angriffsfläche.
* **V6** Statusseite (D4) später unter `/status/` als statische Seite, die ein Zeitgeber neu schreibt.
* **V7** Mailversand: Bestätigungs- und Login-Mails ohne Links mit Nachverfolgung, nur Klartext plus einfaches HTML, Absender mit DKIM signiert, damit sie nicht im Spam landen.

## 8. Stufen

Jede Stufe ist ein prüfbarer Schritt: eigene Version, CHANGELOG, Commit direkt in `main`, Tag (pusht Wolfgang), Sicherung als Git-Bundle in Google Drive `ppc-sealservice` und in `sicherung/`. Eine Stufe beginnt erst, wenn die vorige abgenommen ist.

| Stufe | Version | Inhalt | Abnahme |
|---|---|---|---|
| 0 | 0.2.1 | Dieser Plan | Wolfgang gibt Plan frei, beantwortet F1–F6 |
| 1 | 0.3.0 | Statische Seiten DE/EN: Start, Impressum, Datenschutz, Nutzungsbedingungen, Barrierefreiheit, Fehlerseiten, CRA-Bereich (noch ohne Siegel); Bauprogramm für Vorlagen und Texte; Seda-Site, sedat-Routen, Sicherheitsköpfe; nginx/Apache gleichgezogen | Seiten im Browser, alle Tests grün |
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
