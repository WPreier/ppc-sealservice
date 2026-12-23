# Portal: Aufbau und Betrieb

*English: [portal.md](en/portal.md)*

Stand 0.3.1 (23.12.2026), Stufe 1 aus dem [Plan](portal-plan.md). Das Portal sind die Webseiten unter `https://seals.ppc.at/`: anonyme Einstiegsseite, rechtliche Seiten und CRA-Dokumente in 22 Sprachen ([sprachen.md](sprachen.md)). Anmeldung, Login und Support sind als Seiten vorhanden, die Funktionen folgen ab Stufe 2 (0.4.0).

## Aufbau

```
portal/
├── seiten.toml            Seiten (Pfad, Vorlage), Fehlerseiten, CRA-Dokumente aus dem Repository
├── texte/<sprache>.toml   alle kurzen Texte, eine Datei je Sprache (22 Sprachen)
├── inhalt/de/, inhalt/en/ lange Texte in Markdown (Rechtliche Einordnung, Impressum, Datenschutz,
│                          Nutzungsbedingungen, Barrierefreiheit)
├── vorlagen/              HTML-Vorlagen (minijinja), security.txt, robots.txt
├── assets/                portal.css, Logo (SVG hell/dunkel, PNG), favicon.svg
├── tests/                 Browser-Prüfungen (Node.js, Playwright, axe-core, html-validate)
└── dist/                  Ergebnis von portal-bau (nicht im Repository)
```

Das Programm [`portal-bau`](../crates/portal-bau) (Rust) baut daraus `portal/dist/`:

| Pfad | Inhalt |
|---|---|
| `/` | Sprachwahl (22 Sprachen) |
| `/de/`, `/en/`, `/fr/` … | Startseite |
| `/<sprache>/anmeldung/`, `login/`, `support/` | Seiten „in Vorbereitung“ mit Kontaktadresse (Funktion ab 0.4.0) |
| `/<sprache>/cra/` | CRA-Dokumente mit Größe und SHA-256; die Dateien selbst unter `/cra/` |
| `/<sprache>/einordnung/`, `impressum/`, `datenschutz/`, `nutzungsbedingungen/`, `barrierefreiheit/` | rechtliche Seiten; Text auf Deutsch und Englisch, in den anderen Sprachen der englische Text mit Hinweis |
| `/<sprache>/fehler/404.html` usw. | Fehlerseiten für nginx und Apache |
| `/.well-known/security.txt` | Kontakt für Sicherheitsmeldungen nach RFC 9116, läuft 180 Tage nach dem Bauen ab |
| `/assets/` | CSS, Logo, Favicon |

Die Herstellerangaben im Impressum und in der Fußzeile kommen aus `[workspace.metadata.hersteller]` in der [Cargo.toml](../Cargo.toml), der einzigen Quelle dafür (ab 0.3.0 mit Titel, UID, Unternehmensgegenstand, Kammer, Behörde und der Dienstadresse `sealservice@ppc.at`).

## Grundsätze

* **Nur HTML und CSS**, kein JavaScript in Stufe 1. Kein Inline-Skript, kein Inline-Stil, keine fremden Server (keine Schriften, keine CDNs, kein Tracking), keine Cookies.
* **Barrierefrei** nach WCAG 2.2 AA: Sprungmarke, Landmarken, eine `h1` je Seite, sichtbarer Fokus, Kontraste hell und dunkel, Bedienung mit Tastatur, kein waagrechtes Scrollen bei 320 px Breite.
* **Mehrsprachig:** Jede Seite gibt es in jeder Sprache unter demselben Pfad, mit `hreflang`-Verweisen und aufklappbarer Sprachauswahl (`<details>`, ohne JavaScript). Maschinell übersetzte Fassungen sind in der Fußzeile gekennzeichnet.
* Rohes HTML in den Markdown-Texten wird als Text ausgegeben, damit nichts an der CSP vorbei in die Seiten kommt.

## Bauen und prüfen (Windows, PowerShell)

Im Wurzelverzeichnis des Repositorys:

```powershell
cargo run -p portal-bau
cargo test -p portal-bau
```

`portal-bau` meldet `323 Dateien nach portal/dist geschrieben.` Die Seiten lassen sich ohne Server ansehen, aber die Links beginnen mit `/`; besser über einen kleinen lokalen Server, z. B. mit Python: `python -m http.server 8000 --directory portal/dist`, dann `http://localhost:8000/de/`.

Die Rust-Tests prüfen: gleiche Schlüssel in allen Sprachdateien, alle Markdown-Texte auf Deutsch und Englisch, jede Seite mit allen Sprachen verlinkt, Kennzeichnung maschineller Übersetzungen, Sprachliste in nginx und Apache, jedes Dokument auf Deutsch und Englisch mit gültigen Links, kein `<script>`, kein Inline-Stil, kein Ereignis-Attribut, keine fremden Ressourcen, genau eine `h1`, `lang`, Sprungmarke und Sprungziel, `alt` und Größe bei Bildern, eindeutige `id`, alle internen Links erreichbar, `security.txt` nach RFC 9116, SHA-256 der CRA-Dokumente auf der Seite, und dass die CSP in sedat, nginx und Apache wortgleich ist.

Browser-Prüfungen (Node.js 22; einmalig `npm ci` und den Browser holen):

```powershell
cd portal\tests
npm ci
npx playwright install chromium
node pruefen.mjs ..\dist
```

Geprüft werden alle Seiten: HTML mit html-validate (Regeln `recommended` und `a11y`), im Browser mit derselben CSP wie bei sedat (keine Verletzung, keine Konsolenfehler), axe-core gegen WCAG 2.0, 2.1 und 2.2 A/AA und Best Practices in hellem und dunklem Modus, waagrechtes Scrollen bei 320 px (auch mit offener Sprachauswahl), erster Tabulator-Schritt auf „Zum Inhalt springen“ und Sprung nach `#inhalt`. Beides läuft in der CI bei jedem Push (Job „Portal“).

## Texte ändern, neue Sprache

* **Text ändern:** in `portal/texte/<sprache>.toml` (immer in allen Sprachen) bzw. `portal/inhalt/<sprache>/<seite>.md` (Deutsch und Englisch). Danach `cargo test -p portal-bau`.
* **Neue Seite:** Eintrag in `portal/seiten.toml`, Texte unter `[seiten.<id>]` in jeder Sprachdatei, bei `inhalt = true` eine Markdown-Datei auf Deutsch und Englisch.
* **Neue Sprache, Übersetzung prüfen und freigeben:** siehe [sprachen.md](sprachen.md).

## Auslieferung

Gebaut wird auf dem Server als `sealsadmin` in `/opt/ppc-sealservice`, veröffentlicht mit [`seal-portal-veroeffentlichen`](../deploy/portal/seal-portal-veroeffentlichen) nach `/var/www/seals` (siehe [installation.md](installation.md), Abschnitt 10a). Das Skript tauscht das Verzeichnis in einem Schritt aus, behält die vorige Fassung als `/var/www/seals.alt` und lädt Seda neu.

| Eingang | Wer liefert `/var/www/seals` aus | Konfiguration |
|---|---|---|
| sedat (kmbhelp) | Seda, Site `ppcseal` auf `127.0.0.1:8094`, alles im RAM | [`deploy/seda/ppc-seal.toml`](../deploy/seda/ppc-seal.toml), Routen in [`deploy/sedat/sedat.toml`](../deploy/sedat/sedat.toml) |
| nginx | nginx direkt | [`deploy/nginx/seals.ppc.at`](../deploy/nginx/seals.ppc.at), Köpfe in [`deploy/nginx/ppc-seal-portal.conf`](../deploy/nginx/ppc-seal-portal.conf) |
| Apache | Apache direkt | [`deploy/apache/seals.ppc.at.conf`](../deploy/apache/seals.ppc.at.conf) |

**Sicherheitsköpfe** für die Seiten (in allen drei Eingängen gleich, ein Test wacht darüber):

| Kopf | Wert |
|---|---|
| `Content-Security-Policy` | `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'` |
| `Strict-Transport-Security` | `max-age=31536000; includeSubDomains` |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` |
| `Cross-Origin-Opener-Policy`, `Cross-Origin-Resource-Policy` | `same-origin` |
| `Cache-Control` | `no-cache` (Browser fragt nach, ob sich etwas geändert hat) |

`script-src 'self'` und `connect-src 'self'` sind schon für Stufe 3 (Passkey) vorbereitet; heute gibt es kein Skript. API und Log behalten ihre strengere CSP `default-src 'none'`.

## Bekannte Grenzen (Stufe 1)

* Seda und sedat zeigen bei unbekannten Pfaden ihre eigene 404-Seite, nicht die des Portals (nginx und Apache zeigen die des Portals).
* Alle Sprachfassungen außer Deutsch sind maschinell übersetzt; verbindlich ist Deutsch (steht in der Fußzeile und bei den Rechtstexten).
* Die Rechtstexte sind Entwürfe nach [portal-plan.md](portal-plan.md), Abschnitt 5; vor dem öffentlichen Start gegenlesen lassen.
* Die Erklärung zur Barrierefreiheit sagt „teilweise vereinbar“, bis eine Prüfung mit Screenreader (z. B. NVDA) gemacht ist (Stufe 7).
* Die CRA-Dokumente tragen noch kein Siegel von PPC-Seal (Stufe 6); bis dahin steht der SHA-256-Wert auf der Seite.
