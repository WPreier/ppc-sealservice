# Sprachen

*English: [sprachen.md](en/sprachen.md)*

Stand 0.4.0 (23.12.2026). PPC-Seal spricht mit Benutzern in 22 Sprachen. Deutsch ist das Original und in Rechtsfragen verbindlich, Englisch ist vollständig übersetzt (Webseiten, Programme, Dokumentation), alle anderen Sprachen sind für die Benutzeroberflächen angelegt.

## Welche Sprachen

Vorgabe Wolfgang Preier (23.12.2026): alle lebenden Sprachen in der EU mit mehr als 1 Million Muttersprachlern, ohne Griechisch und Bulgarisch; Deutsch und Englisch bleiben.

| Kürzel | Sprache | Muttersprachler in Europa (Millionen, gerundet) |
|---|---|---|
| `de` | Deutsch | 85 |
| `en` | Englisch | 67 |
| `fr` | Französisch | 67 |
| `it` | Italienisch | 58 |
| `es` | Spanisch | 40 |
| `pl` | Polnisch | 38 |
| `ro` | Rumänisch | 24 |
| `nl` | Niederländisch | 22 |
| `pt` | Portugiesisch | 11 |
| `hu` | Ungarisch | 11 |
| `cs` | Tschechisch | 10,6 |
| `sv` | Schwedisch | 10 |
| `ca` | Katalanisch | 10 (Regionalsprache; Quelle zählt vermutlich auch Zweitsprachler) |
| `hr` | Kroatisch | 5,6 |
| `da` | Dänisch | 5,5 |
| `fi` | Finnisch | 5,4 |
| `sk` | Slowakisch | 5,2 |
| `lt` | Litauisch | 3 |
| `gl` | Galicisch | 2,4 (Regionalsprache, **Grenzfall**, siehe unten) |
| `sl` | Slowenisch | 2,1 |
| `lv` | Lettisch | 1,5 bis 1,75 |
| `et` | Estnisch | 1,1 bis 1,2 (**Grenzfall**, siehe unten) |

Quelle der Zahlen: [Wikipedia, List of languages by number of speakers in Europe](https://en.wikipedia.org/wiki/List_of_languages_by_number_of_speakers_in_Europe), Einzelartikel zu [Lettisch](https://en.wikipedia.org/wiki/Latvian_language), [Estnisch](https://en.wikipedia.org/wiki/Estonian_language) und [Galicisch](https://en.wikipedia.org/wiki/Galician_language), abgerufen am 23.12.2026.

**Grenzfälle, aufgenommen:**

* **Estnisch:** weltweit rund 1,1 bis 1,2 Millionen Muttersprachler, davon rund 922.000 in Estland.
* **Galicisch:** Die Quellen widersprechen sich. 2,4 Millionen beherrschen die Sprache; als Muttersprache nennt eine neuere Angabe (2024) nur rund 700.000. Im Zweifel aufgenommen.

**Nicht aufgenommen:**

* Griechisch und Bulgarisch (Vorgabe).
* Amtssprachen unter 1 Million Muttersprachler: Maltesisch (rund 0,5 Millionen) und Irisch (rund 1,9 Millionen können es laut Volkszählung, nur ein kleiner Teil als Muttersprache). Regionalsprachen unter 1 Million, z. B. Baskisch (rund 0,75 Millionen).
* Regionale Sprachformen, die manche Zählungen als eigene Sprachen mit über 1 Million Sprechern führen, z. B. Neapolitanisch, Sizilianisch, Venetisch, Lombardisch, Piemontesisch, Sardisch, Bairisch, Niederdeutsch, Limburgisch: Ihre Sprecher lesen auch die Standardsprache ihres Landes, und es gibt meist keine einheitliche Schriftsprache für Software.
* Sprachen, die vor allem durch Zuwanderung in der EU gesprochen werden (z. B. Türkisch, Russisch, Arabisch, Ukrainisch), und Romani (keine einheitliche Schriftsprache).

## Was ist in welcher Sprache da

| Teil | Deutsch | Englisch | 20 weitere Sprachen |
|---|---|---|---|
| Portal: Startseite, Konto beantragen, Anmelden, Support, CRA-Dokumente, Fehlerseiten | ja | ja | ja |
| Portal: Rechtstexte (Einordnung, Impressum, Datenschutz, Nutzungsbedingungen, Barrierefreiheit) | ja, verbindlich | ja | Titel und Hinweis übersetzt, darunter der englische Text mit Link auf Deutsch |
| Meldungen der API, Startseite von `seal-api` | ja | ja | ja |
| Verwaltungsbefehle und Journal von `seal-api`, `portal-build`, `seal-portal-veroeffentlichen` | ja | ja | nein (nur für Betreiber) |
| Dokumentation im Repository | ja | ja (`docs/en/`, `*.en.md`) | nein |

Nur auf Deutsch bleiben Bezeichner und Kommentare im Code und in den Konfigurationsdateien, die Skripte unter `ci/` und der automatische Sicherheitsbericht. Pfade (`/de/registration/`, `/v1/proof/`), Köpfe (`PPC-Time`) und JSON-Felder sind Teil der Schnittstelle, seit 0.4.0 englisch und in jeder Sprache gleich. Auch alle Ordner im Repository haben seit 0.4.0 englische Namen.

**Alle Fassungen außer Deutsch sind maschinell übersetzt** und noch nicht von Muttersprachlern geprüft. Das steht in der Fußzeile jeder Seite, mit Link auf die deutsche Fassung.

## Wie die Sprache gewählt wird

* **Portal:** `/` zeigt die Sprachwahl; jede Seite hat oben die aufklappbare Sprachauswahl (ohne JavaScript) mit derselben Seite in allen Sprachen, dazu `hreflang`-Verweise für Suchmaschinen. Es gibt keine automatische Umleitung.
* **Fehlerseiten:** nginx und Apache nehmen die Sprache aus der aufgerufenen Adresse (`/fr/…` zeigt `/fr/error/404.html`), sonst Deutsch. Seda und sedat zeigen ihre eigenen Fehlerseiten.
* **API:** nach dem Kopf `Accept-Language`, ohne ihn Deutsch (siehe [api.md](api.md)).
* **Verwaltungsbefehle und Journal:** `SEAL_SPRACHE=de` oder `en`, sonst nach `LC_ALL`, `LC_MESSAGES`, `LANG`; Standard Deutsch. Für den Dienst steht `SEAL_SPRACHE` in `/etc/seal/seal.env`. Die Befehle heißen auch englisch: `seal-api key generate`, `key show`, `tenant add`, `tenant list`, `tenant block`, `tenant unblock`, `headers`, `help`; die deutschen Namen gelten weiter, in beiden Sprachen.

## Eine Übersetzung verbessern oder freigeben

1. Texte in `portal/texts/<kürzel>.toml` und `crates/seal-api/texts/<kürzel>.json` ändern.
2. Hat ein Muttersprachler die ganze Datei geprüft, in `portal/texts/<kürzel>.toml` `maschinell = false` setzen; der Hinweis in der Fußzeile verschwindet, und der Test `ersatztext_und_kennzeichnung` ist anzupassen.
3. Rechtstexte übersetzen (freiwillig): `portal/content/<kürzel>/<seite>.md` anlegen, Vorlage ist `portal/content/de/`. Sobald die Datei da ist, ersetzt sie den englischen Text. Vorher juristisch prüfen lassen.
4. `cargo test --workspace`, dann bauen und veröffentlichen (siehe [portal.md](portal.md)).

## Eine Sprache hinzufügen

1. `portal/texts/en.toml` nach `portal/texts/<kürzel>.toml` kopieren und übersetzen.
2. `crates/seal-api/texts/en.json` nach `crates/seal-api/texts/<kürzel>.json` kopieren, übersetzen und das Kürzel in `crates/seal-api/src/texte.rs` eintragen.
3. Kürzel in die Sprachliste von `deploy/nginx/seals.ppc.at` und `deploy/apache/seals.ppc.at.conf` (Fehlerseiten) und in `crates/portal-build/tests/bauen.rs` eintragen.
4. Tabelle oben ergänzen. Die Tests melden jede vergessene Stelle.
