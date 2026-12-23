# Änderungen

*English: [CHANGELOG.en.md](CHANGELOG.en.md)*

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/versionierung.md](docs/versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## [0.4.2] (23.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Ausgabe von kmbhelp 23.12.2026, 20:07: Einspielen von 0.4.0). Was: Fehler in der sedat-Konfiguration behoben, Hilfsskript, Doku.

* **Fehler behoben:** `deploy/sedat/sedat.toml` leitete die API nicht richtig weiter: sedat entfernte `/v1`, `/log`, `/seals` und `/keys` aus dem Pfad, und bei einem sedat, das für andere Seiten das PROXY-Protokoll sendet, antwortete `seal-api` mit `400`. Die API-Routen setzen jetzt `strip_prefix = false` und `proxy_protocol_outbound = "off"`; das braucht **sedat ab 0.3.3**.
* **Neu `deploy/sedat/seal-sedat-block`:** tauscht in einer mit anderen Seiten geteilten `sedat.toml` nur den Block für `seals.ppc.at` aus (prüfen, übernehmen mit Sicherung, zurück).
* **Tests:** mit sedat 0.3.3, Seda 0.2.11 und dem echten `seal-api` durchgespielt, Konfiguration wie auf kmbhelp mit mehreren Seiten: Einreichen, Nachweis, Log, Schlüssel, Portal; andere Seiten unverändert, Rückweg geprüft.

## [0.4.1] (23.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Meldung 23.12.2026, 19:50: Fehler beim Einspielen von 0.4.0 auf kmbhelp). Was: Doku.

* `docs/installation.md`, Abschnitt 12: ausdrücklich als `sealsadmin`, zuerst den neuen Quellstand holen; bei einem mit anderen Seiten geteilten sedat `sedat.toml` nie ersetzen, nur den Block für `seals.ppc.at` austauschen.
* `docs/fehlersuche.md`: `portal-build not found` und fehlendes `seal-portal-veroeffentlichen`.

## [0.4.0] (23.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 23.12.2026, 19:34: „Schreibe bitte alle API auf Englisch und alle verwendeten ordnernamen auf Englisch um“). Was: API und Ordnernamen auf Englisch. **Nicht abwärtskompatibel:** Die deutschen Namen der API gelten nicht mehr; Zuordnung alt/neu in `docs/api.md`, Einspielen auf dem Server in `docs/installation.md`, Abschnitt 12.

* **API, Pfade:** `/v1/proof/{hash}` (bisher `/v1/nachweis/{hash}`), `/v1/health` (`/v1/gesund`), `/seals/` (`/siegel/`), `/keys/` (`/schluessel/`).
* **API, Köpfe:** `PPC-Time` (bisher `PPC-Zeit`), `PPC-Signature` (`PPC-Signatur`); `seal-api kopf` gibt die neuen Köpfe aus.
* **API, Felder und Werte:** alle JSON-Felder, Statuswerte und Fehlercodes (`code`) englisch, Format des Nachweises `ppc-proof/1` (bisher `ppc-nachweis/1`). Meldungen in allen 22 Sprachen nennen die neuen Namen.
* **Unverändert:** Rechenverfahren der Signatur, Datenbank, Signaturschlüssel, Mandanten, Blätter, Kacheln, Checkpoints, Einstellungen (`SEAL_…`) und Verwaltungsbefehle (deutsch und englisch).
* **Eingänge:** sedat (Routen, Gesundheitsprüfung), nginx und Apache auf die neuen Pfade umgestellt.
* **Ordner im Repository:** `crates/portal-build` (bisher `portal-bau`, auch das Programm heißt so), `crates/seal-api/texts` (`texte`), `portal/content` (`inhalt`), `portal/texts` (`texte`), `portal/templates` (`vorlagen`), `security` (`sicherheit`), Bau-Ergebnisse `build/sbom`, `build/security-report`, `build/release` (`ziel/…`).
* **Ordner der Webseiten**, damit auch die Adressen: `registration/`, `classification/`, `imprint/`, `privacy/`, `terms/`, `accessibility/`, `error/` (bisher `anmeldung/`, `einordnung/`, `impressum/`, `datenschutz/`, `nutzungsbedingungen/`, `barrierefreiheit/`, `fehler/`), in jeder Sprache gleich.
* **Weitere Ordner:** vorige Fassung des Portals `/var/www/seals.old` (bisher `seals.alt`), Verlauf auf dem Zweig `sicherheitsberichte` unter `reports/` (`berichte/`), neue Sicherungen in den Projektdateien unter `backup/` (`sicherung/`).
* **Tests:** alle Rust-Tests mit PostgreSQL 16, Probelauf von `seal-api` (Einreichen, Nachweis, alle Pfade; alte Pfade liefern `404`), alle 309 Seiten im Browser, nginx 1.24 (ohne `http2 on`) und Apache 2.4 mit den neuen Pfaden.
* **Portal-Plan:** Die Stufen 2 bis 7 rücken um eine Version weiter (0.5.0 bis 0.10.0).

## [0.3.1] (23.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 23.12.2026, 00:34: komplette App auf Englisch, alle Benutzer-Oberflächen in allen lebenden EU-Sprachen mit mehr als 1 Million Muttersprachlern ohne Griechisch und Bulgarisch, Deutsch und Englisch bleiben, alles verlinken und dokumentieren). Was: 22 Sprachen, Programme und Doku auf Englisch.

* **22 Sprachen** für Portal und API: Deutsch, Englisch, neu Dänisch, Estnisch, Finnisch, Französisch, Galicisch, Italienisch, Katalanisch, Kroatisch, Lettisch, Litauisch, Niederländisch, Polnisch, Portugiesisch, Rumänisch, Schwedisch, Slowakisch, Slowenisch, Spanisch, Tschechisch, Ungarisch. Auswahl mit Zahlen, Quellen und Grenzfällen in `docs/sprachen.md`.
* **Kennzeichnung:** Alle Fassungen außer Deutsch sind maschinell übersetzt und noch nicht von Muttersprachlern geprüft; das steht in der Fußzeile mit Link auf die deutsche Fassung (Schalter `maschinell` je Sprachdatei). Rechtstexte gibt es nur auf Deutsch (verbindlich) und Englisch; die anderen Sprachen zeigen den englischen Text mit Hinweis.
* **Portal:** aufklappbare Sprachauswahl auf jeder Seite (ohne JavaScript), `hreflang` für alle Sprachen, CRA-Dokumente auf Deutsch und Englisch (neu `SECURITY.en.md`, `CHANGELOG.en.md`). 323 Dateien, davon 309 Seiten.
* **API:** `fehler` und `hinweis` in der Sprache aus `Accept-Language` (ohne Kopf Deutsch), dazu `Content-Language`; neues, in jeder Sprache gleiches Feld `code` für Programme. Bestehende Felder, Pfade und Statuswerte unverändert.
* **Programme:** `seal-api`, `portal-bau` und `seal-portal-veroeffentlichen` sprechen Deutsch und Englisch (`SEAL_SPRACHE`, sonst nach der Umgebung); englische Befehlsnamen zusätzlich (`key generate`, `tenant add` …). Neu in `deploy/seal.env`: `SEAL_SPRACHE=de`.
* **nginx und Apache:** Fehlerseiten in der Sprache der aufgerufenen Adresse.
* **Dokumentation** vollständig auf Englisch: `docs/en/`, `README.en.md`, `CHANGELOG.en.md`, `CONTRIBUTING.en.md`, `SECURITY.en.md`, `deploy/README.en.md`, `sicherheit/audits/README.en.md`; jedes Dokument verlinkt auf die andere Sprache. `ci/version.sh` prüft auch die englischen Dateien.
* **Weiterhin nur Deutsch:** Bezeichner und Kommentare im Code und in den Konfigurationsdateien, Skripte unter `ci/`, automatischer Sicherheitsbericht.
* **Tests:** Sprachlisten in Portal, API, nginx und Apache gleich, jede Seite mit allen Sprachen verlinkt, Kennzeichnung, Doku in beiden Sprachen mit gültigen Links; Meldungen der API in allen Sprachen. Alle 309 Seiten HTML-geprüft und im Browser in hell und dunkel mit axe-core ohne Verstoß; Fehlerseiten mit nginx 1.24 und Apache 2.4.58 durchgespielt.
* `crates/seal-api/src/startseite.html` entfällt; `seal-api` erzeugt die kurze Seite jetzt je Sprache.

## [0.3.0] (18.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Planfreigabe 18.12.2026, 00:52: „Ja bitte mach weiter“; Stufe 1 aus `docs/portal-plan.md`). Was: Portal Stufe 1 (statische Webseiten Deutsch und Englisch), neues Programm `portal-bau`, Server-Konfiguration, Tests, Doku.

* **Neues Programm `portal-bau`** (`crates/portal-bau`): baut aus `portal/` (Seitenliste `seiten.toml`, Sprachdateien `texte/de.toml` und `en.toml`, lange Texte in Markdown unter `inhalt/<sprache>/`, Vorlagen mit minijinja) das fertige Verzeichnis `portal/dist/`. Neue Sprache = neue Textdatei plus Markdown-Ordner. Herstellerangaben aus `[workspace.metadata.hersteller]` (ergänzt um Titel, UID, Unternehmensgegenstand, Kammer, Gewerbebehörde, Dienstadresse `sealservice@ppc.at`).
* **Seiten** je Sprache: Startseite, Konto beantragen, Anmelden, Support (diese drei „in Vorbereitung“ mit Kontaktadresse bis Stufe 2/3/5), CRA-Dokumente (SECURITY.md, CHANGELOG, NOTICE, LICENSE mit Größe und SHA-256, Links auf SBOM und Sicherheitsbericht), Rechtliche Einordnung (CRA, eIDAS, NISG 2026 nach Plan 5.3), Impressum (§ 5 ECG, § 25 MedienG), Datenschutzhinweis (inkl. öffentliches Log bleibt bei Kontolöschung, nur die Zuordnung entfällt), Nutzungsbedingungen (nur Unternehmer, Kontingent kumulativ), Erklärung zur Barrierefreiheit, Fehlerseiten 404/429/500/503; dazu Sprachwahl unter `/`, `/.well-known/security.txt` (RFC 9116, Ablauf 180 Tage nach dem Bauen), `robots.txt`.
* **Gestaltung:** nur HTML und CSS, kein JavaScript, keine fremden Server, keine Cookies; Farben aus dem Logo, hell und dunkel, Logo mit `<picture>`, Favicon (Pinguin) als SVG.
* **Tests:** 9 Rust-Tests (gleiche Schlüssel in allen Sprachen, kein Inline-Skript/-Stil, keine fremden Ressourcen, eine `h1`, Sprungmarke, `alt`, eindeutige `id`, interne Links, `security.txt`, Prüfsummen der CRA-Dokumente, CSP in allen Eingängen gleich). Neu `portal/tests/pruefen.mjs` (Playwright, axe-core 4.14.1, html-validate 11.29.0): alle 29 Seiten HTML-geprüft, in hell und dunkel mit echter CSP ohne Verletzung und ohne axe-Verstoß gegen WCAG 2.2 A/AA, kein waagrechtes Scrollen bei 320 px, Tastatur (Sprungmarke). Neuer CI-Job „Portal“.
* **Server:** `/` und alles außer `/v1`, `/log`, `/siegel`, `/schluessel` ist jetzt das Portal aus `/var/www/seals`. sedat: fünf Routen, Portal über **Seda** (neu `deploy/seda/ppc-seal.toml`, Site `ppcseal` auf `127.0.0.1:8094`), eigene CSP ohne `unsafe-inline` per `response_headers`, HSTS mit `includeSubDomains`, Stand sedat 0.3.1. nginx: Portal mit Köpfen aus neuem Snippet `deploy/nginx/ppc-seal-portal.conf`, nur GET/HEAD, eigene Fehlerseiten, Markdown als Text. Apache: dasselbe, andere Methoden mit `405`. Neu `deploy/portal/seal-portal-veroeffentlichen` (tauscht `/var/www/seals` in einem Schritt, lädt Seda neu). Durchgespielt mit Testzertifikat und einer Attrappe für `seal-api`: nginx, Apache sowie die Kette sedat 0.3.1 → Seda 0.2.11 (Status, Inhaltstypen, alle Köpfe, 404, POST abgelehnt, API mit strenger CSP unverändert; im Browser keine CSP-Verletzung).
* `deploy/www/index.html` entfällt; die kurze Seite für direkten Aufruf von `seal-api` liegt jetzt in `crates/seal-api/src/startseite.html`.
* Doku: neu `docs/portal.md`; `docs/installation.md` (Bauen des Portals in 7, Portal in 9A/9B/9C mit Seda, neuer Abschnitt 10a, Abnahme, neue Version), `docs/neustart.md` (Portal und Seda), `docs/fehlersuche.md` (fünf neue Fälle), `docs/api.md`, `docs/architektur.md`, `deploy/README.md`, README, Plan (Stufe 1 fertig).

## [0.2.3] (18.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung 18.12.2026, 00:06: „bitte streiche Preise und Abrechnung“). Was: Doku.

* PPC-Seal bleibt kostenlos und ohne Gewinnabsicht: „Preise, Abrechnung über PPCShop“ aus dem Stand D5 im README gestrichen, `docs/api.md` (Offen) und `docs/portal-plan.md` (5.3) nachgezogen.

## [0.2.2] (18.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Antworten 18.12.2026, 00:00 auf die offenen Fragen F1–F6 und die Hinweise im Plan 0.2.1; Wunsch: Logo als SVG). Was: Doku (Plan), Logo.

* `docs/portal-plan.md` nach Wolfgangs Entscheidungen: Kontingent kumulativ (100 zum Start, 10 je Monat ohne Obergrenze, Prüfung in `seal-api`, ganze Anfrage oder nichts), nur Entwickler in beruflicher Tätigkeit, Anmeldung weltweit, Identitätsnachweis nur behördlich prüfbar (EU-UID über VIES, Handels-/Firmenregister, Gewerberegister, LEI, andere Behörde mit Link; Liste der Prüfstellen in `portal/register.toml`), kein Foto, keine Ausweiskopie, Domain/DNS/Repository kein Nachweis; Mails über M-Con mit Absender `sealservice@ppc.at` (eigener Client, HMAC v2, Idempotency-Key); Seda, sedat und M-Con laufen bereits auf kmbhelp.
* Neuer Abschnitt 5.3 „Pflichthinweise zu CRA, eIDAS und NISG“ mit Textentwurf und Anmerkungen, wo der Wortlaut rechtlich vorsichtiger sein muss.
* Neu `portal/assets/ppc-logo.svg` und `ppc-logo-dunkel.svg` (aus `Logo1.jpg` mit potrace nachgezeichnet, Schrift als Pfade), dazu `ppc-logo.png` und `ppc-logo-dunkel.png` (1972 × 1022, transparent).

## [0.2.1] (17.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 17.12.2026, 23:24: anonyme Einstiegsseite mit Anmeldeformular, Login nur mit Passkey und MFA per E-Mail, Supportseite, Kontobereich, Kontingent, CRA-Dokumente mit Siegel; „alles fein säuberlich planen und dokumentieren, dann in Stufen“). Was: Doku (Plan, Stufe 0).

* Neu `docs/portal-plan.md`: Ziel, Architektur (sedat außen mit TLS, Seda für statische Seiten, neues Programm `seal-portal`, M-Con für Mails, interne Schnittstellen mit geheimen Schlüsseln), Abläufe (Anmeldung mit persönlicher Prüfung, Login mit Passkey plus E-Mail-Code, Support und MFA-Reset, Kontobereich, Kontingent, CRA-Dokumente mit Siegel), Sprachen und Barrierefreiheit (WCAG 2.2 AA), Sicherheit, rechtliche Pflichten, offene Fragen F1–F6, Vorschläge V1–V7, sieben Stufen 0.3.0 bis 0.9.0, internes und externes Testkonzept.
* README: Stand D5 und Link auf den Plan.

## [0.2.0] (11.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 11.12.2026, 00:47: „Bitte mach weiter mit der Entwicklung“, nächster Schritt Meilenstein D1). Was: neues Programm `seal-api`, Doku, Server-Konfiguration, CI.

* **Neues Programm `seal-api`** (`crates/seal-api`, D1 erster Teil), lauscht standardmäßig auf `127.0.0.1:8092`:
  * `POST /v1/hashes` (1 bis 1000 SHA-256-Hashes, idempotent je Mandant), `GET /v1/nachweis/{hash}` (`ppc-nachweis/1` mit Einschlussbeweis und signiertem Checkpoint, `425` bis zum nächsten Checkpoint), `GET /v1/gesund`.
  * Anmeldung je Mandant mit HMAC-SHA256 (`PPC-Client`, `PPC-Zeit` ±120 s, `PPC-Nonce` einmalig, `PPC-Signatur`), Ratenbegrenzung je Mandant (10/s, Spitze 50).
  * Öffentlich: `/log/`, `/log/checkpoint`, `/log/{jahr}/checkpoint`, `/log/{jahr}/tile/…` (C2SP tlog-tiles, Hash- und Eintragskacheln), `/schluessel/`, `/siegel/` (noch leer), `/` (Startseite, auch für sedat).
  * Je Kalenderjahr (UTC) ein Log `seals.ppc.at/log/<jahr>`; Blatt = `SHA-256(0x00 ‖ mandant ‖ hash)` (offene Frage aus 0.1.0 damit entschieden).
  * Checkpoints alle `SEAL_TAKT` Sekunden (Standard 60), signiert als Notiz nach C2SP signed-note mit **Ed25519 und ML-DSA-65**. Übergangslösung bis zur Signier-VM: Schlüssel in `/etc/seal/signatur.key` (nur root), an den Dienst über systemd `LoadCredential`.
  * Speicher in PostgreSQL (Tabellen legt `seal-api` selbst an; Einträge und Checkpoints per Trigger unveränderlich). Beim Start Prüfung aller Einträge gegen den letzten Checkpoint.
  * Verwaltungsbefehle: `seal-api schluessel erzeugen|zeigen`, `seal-api mandant anlegen|liste|sperren|entsperren`, `seal-api kopf` (Anmeldeköpfe für Tests), `seal-api hilfe`.
* `seal-log`: neues Modul `baum` (wachsender Baum, Beweise in `O(log² n)`, Kacheln als Ausschnitt; bitgleich zu `merkle` geprüft in `tests/baum.rs`), `kacheln::pfad_lesen`.
* Abhängigkeiten neu u. a. axum, tokio, tokio-postgres, deadpool-postgres, ed25519-dalek 3 (curve25519-dalek 5.1, nicht betroffen von RUSTSEC-2026-0620), ml-dsa 0.1; `cargo deny check` grün.
* CI: PostgreSQL 17 als Dienst, Ablauftest von der Einreichung bis zum geprüften Nachweis (`SEAL_TEST_DATENBANK`).
* `deploy/`: `seal.env` festgelegt (neu `SEAL_TAKT`), `seal-api.service` mit `LoadCredential=signatur:/etc/seal/signatur.key`, Startseite mit Links, Hinweise „bis D1“ in nginx, Apache und sedat entfernt.
* Doku: `docs/api.md` neu (Anmeldung, Beispiele für PowerShell und Bash, alle Pfade), `docs/installation.md` Abschnitt 10 vollständig (Programm, Signaturschlüssel, Dienst, erster Mandant, Probelauf) und 11/12 ergänzt, `docs/neustart.md` und `docs/fehlersuche.md` ohne D1-Vorbehalte, neue Fälle für `seal-api` und API-Fehler; `docs/architektur.md`, `docs/log-format.md`, README nachgezogen.

## [0.1.14] (11.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Rückmeldung 11.12.2026, 00:45: `cargo build` erzeugt kein `seal-api`, `sudo install target/release/seal-api …` scheitert; gebaut wurde als root). Was: Doku.

* `docs/installation.md`: Abschnitt 10 heißt „erst ab D1, jetzt überspringen“ und beginnt mit einem Warnhinweis; nach dem Bauen in Abschnitt 7 ausdrücklich, dass bis D1 nur `libseal_log.rlib` entsteht und kein `seal-api`; Bauen ausdrücklich als `sealsadmin` ohne `sudo` (mit `whoami`), auch in Abschnitt 10 und 12.
* `docs/neustart.md`: `seal-api`-Abschnitt als „erst ab D1“ gekennzeichnet.
* `docs/fehlersuche.md`: fehlendes `seal-api` bis D1 als normal erklärt; neue Fälle `Permission denied` in `target/` nach einem Build als root (Lösung `chown -R sealsadmin:sealsadmin /opt/ppc-sealservice`) und `cannot stat 'target/release/seal-api'`.

## [0.1.13] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Vorgabe 10.12.2026, 23:03: Standardport von ppc-sealservice von 8080 auf 8092). Was: Server-Konfiguration und Doku.

* `seal-api` lauscht standardmäßig auf **`127.0.0.1:8092`** statt `127.0.0.1:8080`: `deploy/seal.env` (`SEAL_ADRESSE`), `deploy/nginx/seals.ppc.at` (upstream), `deploy/apache/seals.ppc.at.conf` (alle `ProxyPass`), `deploy/sedat/sedat.toml` (upstream).
* Doku angepasst: `docs/installation.md` (neuer Hinweis zum Port unter „Schreibweise“, Tabellen, Prüfbefehle), `docs/fehlersuche.md`, `deploy/README.md`. Im Code gibt es noch keinen Standardwert, weil `seal-api` erst mit D1 entsteht; er wird dann 8092.

## [0.1.12] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 22:49: für nginx, Apache und sedat je eine passende Konfiguration für den Dienst PPC-Seal). Was: Server-Konfiguration und Doku.

* `deploy/nginx/seals.ppc.at` vollständig: Port 80 nur ACME (webroot `/var/www/letsencrypt`) und `308` auf HTTPS; Port 443 mit TLS 1.2/1.3, HTTP/2, Let's-Encrypt-Zertifikat; `/v1/` an `seal-api` mit Keepalive und Ratenbegrenzung (20/s je IP, Spitze 40, `429`); `/log/`, `/siegel/`, `/schluessel/` an `seal-api`; Platzhalter auf `/`, sonst `404`; 1 MiB, Zeitgrenzen; HSTS, `nosniff`, `no-referrer`, CSP; `X-Real-IP`/`X-Forwarded-For` gesetzt statt angehängt; eigene Logdateien.
* `deploy/apache/seals.ppc.at.conf` vollständig mit demselben Aufbau (HTTP/2 über `mod_http2`; ohne Ratenbegrenzung je IP, Hinweis in Datei und Doku).
* `deploy/sedat/sedat.toml` geprüft, unverändert (schon vollständig seit 0.1.7).
* nginx und Apache getestet (Ubuntu 24.04 mit nginx 1.24 bzw. Apache 2.4.58, Testzertifikat, Attrappe für `seal-api`): Umleitung, ACME-Pfad, API und Log über HTTP/2, `404` für Unbekanntes, `429` bei nginx.
* `docs/installation.md` 9A/9B: Zertifikat zuerst mit `certbot certonly --standalone`, dann vollständige Konfiguration, dann `certbot reconfigure` auf webroot mit `reload` (Erneuerung ohne Unterbrechung); `certbot --nginx`/`--apache` und `python3-certbot-*` entfallen. Abschnitt 10: Weiterleitung muss nicht mehr eingeschaltet werden. Abschnitt 12: Umstellung bestehender Server.
* `docs/fehlersuche.md`: neue Fälle (Zertifikat fehlt beim Start, `http2`-Direktive, `429` bei nginx, HTTP/2 bei Apache, Erneuerung über webroot prüfen); `docs/neustart.md`, `deploy/README.md` nachgezogen.

## [0.1.11] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Fehlermeldung 10.12.2026, 22:26: als `sealsadmin` in `/opt/ppc-sealservice` meldet bash `cargo: Kommando nicht gefunden`). Was: Doku.

* Ursache: `rustup` installiert nur für den angemeldeten Benutzer; Rust des früheren Benutzers gilt für `sealsadmin` nicht, und ohne `source "$HOME/.cargo/env"` kennt die laufende Sitzung `cargo` nicht.
* `docs/installation.md` Abschnitt 7: ausdrücklich als `sealsadmin` (Prüfung mit `whoami`), `.cargo/env` dauerhaft in `~/.bashrc`, Prüfung mit `command -v cargo` und `cargo clippy --version`; Abschnitt 12 (Umstieg auf `sealsadmin`): Rust neu einrichten.
* `docs/fehlersuche.md`: neue Fälle `cargo: Kommando nicht gefunden` und „altes Rust aus Debian“, Prüfbefehle `whoami` und `command -v cargo`.

## [0.1.10] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Vorgabe 10.12.2026, 20:55: Installationsverzeichnis beginnt immer mit `/opt`, also `/opt/ppc-sealservice`; Programme immer nach `/usr/local/bin`). Was: Doku und Server-Konfiguration.

* Quellcode und Build auf dem Server in **`/opt/ppc-sealservice`** statt `~/ppc-sealservice`, sedat in **`/opt/sedat`** statt `~/sedat` (Besitzer `sealsadmin`, damit ohne `sudo` gebaut wird); alle Befehle in `docs/installation.md`, `docs/neustart.md`, `docs/fehlersuche.md` angepasst.
* Programme ausnahmslos in **`/usr/local/bin`**: auch der certbot-Hook `sedat-zertifikat` (bisher `/usr/local/sbin`); `deploy/README.md` und Kopf von `deploy/sedat/sedat-zertifikat` angepasst.
* `docs/installation.md` Abschnitt 12: neuer Teil „Umzug nach /opt“ für Server, die vor 0.1.10 eingerichtet wurden (inkl. Umstellung des certbot-Hooks).

## [0.1.9] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 20:50: Benutzer für die Verwaltung in Doku und Standardkonfiguration auf `sealsadmin` ändern). Was: Doku und Server-Konfiguration.

* Verwaltungsbenutzer heißt jetzt fest **`sealsadmin`** statt des Platzhalters `admin` in `docs/installation.md`, `docs/neustart.md` und `docs/fehlersuche.md` (SSH-Anmeldung, `sudo`, `AllowUsers`, Rust und Quellcode im Home-Verzeichnis). Der Dienstbenutzer `seal` und der sedat-Benutzer `sedat` bleiben.
* `deploy/ssh/10-ppc.conf` neu: SSH-Härtung als Datei, `AllowUsers sealsadmin`; in `deploy/README.md` und README verlinkt.
* `docs/installation.md` Abschnitt 12 neu: neue Version einspielen (holen, prüfen, bauen, Konfiguration mit `diff` vergleichen, certbot-Änderungen nicht überschreiben) und Umstieg eines bestehenden Servers auf `sealsadmin`, ohne sich auszusperren.

## [0.1.8] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 18:33: überall PPC-Siegel in PPC-Seal bzw. ppc-seal ändern, README um alle Dokumente erweitern, besonders die Installationsdokumente). Was: Name und Doku.

* Produktname **PPC-Seal** statt PPC-Siegel (und statt der Schreibweise PPC-Seals) in README, NOTICE, CONTRIBUTING, `funding.json`, `docs/architektur.md`, `seal-log` (Crate-Beschreibung, Modul-Doku), `deploy/` (Platzhalterseite, `seal.env`, `seal-api.service`).
* Technische Kennungen dieses Dienstes klein als **ppc-seal**: Formatkennung `ppc-seal/1` (`docs/versionierung.md`), Checkpoint-Erweiterung `ppc-seal 1` im Test. Noch nichts davon ist im Betrieb, daher keine Übergangsregel nötig.
* Unverändert: das Crate `ppc-siegel` aus PPCShop (fremder Name), das deutsche Wort „Siegel“ für das Tagessiegel samt Pfad `/siegel/`, und frühere CHANGELOG-Einträge.
* README: Kurzlinks „Server einrichten“ ganz oben; Abschnitt Dokumentation neu gegliedert (Server installieren und betreiben mit Reihenfolge, jede Konfigurationsdatei unter `deploy/`, Aufbau, Entwicklung/Sicherheit, Recht); jetzt ist jedes Dokument im Repository verlinkt, auch `sicherheit/`, LICENSE, NOTICE und der aktuelle Sicherheitsbericht.

## [0.1.7] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 12:35: Dokumente um Anleitungen für Apache und sedat ergänzen; 12:37: sedat-Repository lesen, passende Config für den Server erstellen und genau wie nginx und Apache dokumentieren). Was: Server-Konfiguration und Doku.

* `deploy/` neu: Konfigurationsdateien für den Server statt Textblöcken in der Doku: `nginx/seals.ppc.at`, `apache/seals.ppc.at.conf`, `sedat/sedat.toml`, `sedat/sedat-zertifikat` (certbot-Hook), `sedat/override.conf` (systemd-Ergänzung), `systemd/seal-api.service`, `seal.env`, `www/index.html`, Übersicht in `deploy/README.md`.
* sedat-Konfiguration für sedat 0.2.17 (WPreier/sedat): TLS 443 mit Umleitung von 80, Rechteabgabe an `sedat`, Verwaltungs-Socket unter `/var/lib/sedat`, Route `seals.ppc.at` an `seal-api` mit Gesundheitsprüfung `/v1/gesund`, PROXY-Protokoll aus, Grenzen und Sperren, Sicherheitsköpfe, Audit-Log. Geprüft mit `sedat --validate` und einem Probelauf (HTTPS über HTTP/2, Umleitung, `health`/`ready`/`selftest` OK, Landlock und seccomp aktiv, Zertifikatswechsel per Reload).
* `docs/installation.md`: Abschnitt 9 „Eingang“ mit drei Varianten (9A nginx, 9B Apache, 9C sedat) und Vergleich; Abschnitte 8, 10 und 11 nutzen die Dateien aus `deploy/` und decken alle drei Eingänge ab.
* `docs/neustart.md`: Neu laden und Neustart für nginx, Apache und sedat (inkl. `restart_required`), sedat aktualisieren mit Rückweg, Prüfung je Eingang.
* `docs/fehlersuche.md`: Logs von Apache und sedat (Journal, `audit.jsonl`, `x-request-id`), eigene Abschnitte mit typischen Fehlern für nginx, Apache und sedat (Verwaltungs-Socket, Sperren, Ratenbegrenzung, Speichergrenze, seccomp), Zertifikat je Eingang.
* README verlinkt `deploy/`.

## [0.1.6] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 12:27: komplettes Installationsdokument ab Debian 13, eines für den Neustart, eines für die Fehlersuche). Was: Doku.

* `docs/installation.md` neu: vom frischen Debian 13 (nur Grundsystem) bis zum lauffähigen Server: Verwaltungsbenutzer und SSH-Schlüssel (Schritte am Windows-PC in PowerShell), SSH-Härtung, nftables, fail2ban, chrony, automatische Sicherheitsupdates, Rust über rustup, Bauen und Testen, Dienstbenutzer `seal`, PostgreSQL 17, Konfiguration (Entwurf), nginx mit Let's-Encrypt-Zertifikat, systemd-Einheit `seal-api` mit Härtung (aktiv ab D1), Abnahme.
* `docs/neustart.md` neu: wann was neu starten, einzelne Dienste, ganzer Server (auch vom Windows-PC), Prüfliste danach.
* `docs/fehlersuche.md` neu: Schnellprüfung, Logs, typische Fehler zu SSH, nginx, Zertifikat, `seal-api`, PostgreSQL, Platte, Uhr, Updates, Bauen, Serverstart; Diagnose sammeln.
* README: Abschnitt Dokumentation verlinkt die drei Anleitungen.

## [0.1.5] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung 10.12.2026, 03:40: Doku und Source von CC0 auf Apache 2.0). Was: Lizenz.

* Dokumentation steht jetzt wie der Code unter Apache-2.0; `LICENSES/CC0-1.0.txt` entfernt. Für die bis 0.1.4 veröffentlichten Fassungen der Doku gilt CC0 weiter (eine CC0-Widmung lässt sich nicht zurücknehmen).
* Angepasst: `NOTICE`, README, `CONTRIBUTING.md`, `docs/versionierung.md`, `funding.json` (Projekt PPC-Seals nur noch `spdx:Apache-2.0`).
* `deny.toml` erlaubt CC0 weiterhin für fremde Abhängigkeiten.

## [0.1.4] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Vorgabe 10.12.2026, 03:38: Befehle in PowerShell-Syntax für Windows). Was: Doku.

* `docs/versionierung.md`: neuer Abschnitt „Befehle unter Windows (PowerShell)“ für Tag, Prüfung und Sicherung, je Befehl eine Zeile statt `&&`.
* README: Befehle als PowerShell, `ci/`-Skripte über `bash` aus Git für Windows.

## [0.1.3] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Angaben 10.12.2026, 03:35: Lizenz Apache 2.0, Hersteller mit Anschrift und Kontakt). Was: Lizenz- und Herstellerangaben.

* `NOTICE` neu (Apache-2.0 Abschnitt 4): Copyright, Hersteller mit Anschrift, Web, E-Mail, Telefon, Lizenzen.
* `Cargo.toml`: Hersteller als `[workspace.metadata.hersteller]` (eine Quelle für alles Weitere), `authors` mit E-Mail, `homepage` https://www.ppc.at.
* SBOM: `ci/sbom_hersteller.py` trägt den Hersteller in jede CycloneDX-Datei ein (`metadata.manufacture`, `supplier`, `component.supplier`/`publisher`).
* README (Hersteller, Copyright, Lizenzabschnitt), `SECURITY.md` (Hersteller nach CRA Art. 13, Meldungen bis zum Start von security@ppc.at an preier@ppc.at), `funding.json` (Telefon).

## [0.1.2] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Auftrag 10.12.2026, 02:07: Projekt prüfen, Doku und Versionierung ergänzen, direkt in `main`, Sicherung auf Google Drive). Was: Versionierung, Release, SBOM, Doku.

* `ci/version.sh`: prüft, dass Cargo.toml, Cargo.lock, oberster CHANGELOG-Eintrag (mit Datum) und README dieselbe Version tragen; mit `--tag` auch den Tag. Läuft in der CI bei jedem Push.
* `ci/lieferkette.sh` und CI-Job „Lieferkette (SBOM)“: SBOM nach CycloneDX 1.5 je Crate mit Prüfsummen. Das Skript war in der Prüfliste (B-01) und im Sicherheitsbericht schon genannt, fehlte aber.
* `.github/workflows/release.yml`: Tag `vX.Y.Z` → Prüfung, Sicherheitsbericht muss GRÜN sein, SBOM, Quellarchiv, `SHA256SUMS`, GitHub-Release mit CHANGELOG-Text.
* `docs/versionierung.md`: Ablauf einer Änderung Schritt für Schritt, Arbeitsweise direkt in `main`, Tags je Version, Release, Sicherung als Git-Bundle (Google Drive `ppc-sealservice` und Projektdateien).
* `CONTRIBUTING.md` neu; README um Abschnitt Versionen/Releases/Sicherung und die neuen Skripte ergänzt; Prüfliste B-01 und B-07 in `docs/sicherheitsaudit.md` nachgezogen.

## [0.1.1] (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung 10.12.2026, 01:26: statt NLnet nur FLOSS/fund). Was: Förderangaben.

* `funding.json` nach Schema fundingjson.org v1.1.0 für FLOSS/fund: Träger, Projekte PPC-Seals, PPCShop PQ-Journal und ShopTest-Simulatoren, Bedarf 45.000 € (600 h) und freie Beträge, Kanal SEPA (Bankdaten nur auf Anfrage).
* `.well-known/funding-manifest-urls`: bestätigt, dass dieses Manifest für das Repository sprechen darf.

## [0.1.0] (9.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung O-102, 9.12.2026, 23:31; Repository und Adresse `seals.ppc.at` 23:42). Was: Grundgerüst.

* Rust-Workspace, Lizenz Apache-2.0 / CC0, `deny.toml`, Clippy-Regeln.
* `seal-log`: Merkle-Baum nach RFC 9162 (geprüft mit den Testvektoren von Certificate Transparency), Einschluss- und Konsistenzbeweise mit Prüfung (alle Beweise bis Größe 40 getestet, Fälschungen fallen auf), Kachelpfade und -inhalte nach C2SP tlog-tiles, Checkpoint-Text nach C2SP tlog-checkpoint.
* Dokumentation: Architektur, API v1 (Entwurf), Log-Format, Versionierung, Sicherheitsaudit.
* Sicherheitsbericht nach CRA (`ci/sicherheitsbericht.sh`), wöchentlich und nach jedem Merge, online auf dem Zweig `sicherheitsberichte`; CI für Format, Clippy, Tests, cargo deny.

[0.4.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.14...v0.2.0
[0.1.14]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/WPreier/ppc-sealservice/releases/tag/v0.1.0
