# Mitwirken

*English: [CONTRIBUTING.en.md](CONTRIBUTING.en.md)*

Danke fürs Interesse an PPC-Seal. Kurz die Regeln; Einzelheiten in [docs/versionierung.md](docs/versionierung.md).

* **Sprache:** Code-Bezeichner und Kommentare auf Deutsch, Doku auf Deutsch und Englisch, Texte für Benutzer in allen Sprachen ([docs/sprachen.md](docs/sprachen.md)). Übersetzungen prüfen ist besonders willkommen.
* **Qualität:** `cargo fmt`, Clippy ohne Warnungen (`-D warnings`), kein `unsafe`, kein `unwrap`/`expect`/`panic` außerhalb der Tests, Doku für alles Öffentliche. Neue Funktionen kommen mit Tests; Formate mit Testvektoren.
* **Version und CHANGELOG:** Jede Änderung erhöht die Version und bekommt einen CHANGELOG-Eintrag (Wer, Was, Wann). `ci/version.sh` prüft, dass die Nummer überall gleich ist.
* **Lieferkette:** Neue Abhängigkeiten nur mit Lizenz aus `deny.toml` und ohne bekannte Schwachstellen (`cargo deny check`). Meldungen bekommen eine Bewertung in `sicherheit/bewertungen.toml`.
* **Sicherheitslücken** nie als öffentliches Issue, sondern nach [SECURITY.md](SECURITY.md).
* **Lizenz:** Beiträge zu Code und Dokumentation stehen unter Apache-2.0 (Abschnitt 5 der Lizenz).

Die Hauptentwicklung committet direkt in `main` (Vorgabe des Herstellers). Externe Beiträge bitte als Pull Request; sie werden nach Durchsicht übernommen.
