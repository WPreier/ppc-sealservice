# PPC-Seal (ppc-sealservice)

*English: [README.en.md](README.en.md)*

**Version 0.3.1 · Dienst `seals.ppc.at` · Apache-2.0 (Code und Dokumentation)**

**Server einrichten:** [Installation](docs/installation.md) · [Neustart](docs/neustart.md) · [Fehlersuche](docs/fehlersuche.md) · [Konfigurationsdateien](deploy/README.md)

PPC-Seal macht Aufzeichnungen nachweisbar unverändert, ohne dass die Daten das Haus verlassen. Ein Kunde schickt nur **Hashes** (SHA-256) seiner Kassenjournale, Rechnungen, Verträge oder Protokolle. Der Dienst trägt sie in ein öffentliches **Transparenz-Log** ein, versiegelt es täglich **hybrid und quantensicher** (Ed25519 + ML-DSA-65), holt einen **qualifizierten eIDAS-Zeitstempel**, legt alles **7 Jahre unlöschbar** ab (WORM) und verankert es zusätzlich kostenlos in Sigstore Rekor und OpenTimestamps. Jeder Kunde bekommt je Hash einen **Nachweis**, den er mit dem offenen Prüfprogramm **ohne PPC** prüfen kann.

Hersteller: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) · +43 664 8585826 (siehe [NOTICE](NOTICE)). Plan: ShopPlan Kap. 49 Abschnitt 6 (O-102). Mitautor: Claude (Anthropic).

## Stand

| Teil | Inhalt | Stand |
|---|---|---|
| D1 Kern | Log (`seal-log`), Speicher, API `POST /v1/hashes`, `GET /v1/nachweis/{hash}`, Mandanten, Tagessiegel | **erster Teil fertig (0.2.0):** Programm `seal-api` mit API v1, Mandanten mit HMAC, Speicher in PostgreSQL, öffentliches Log (Kacheln C2SP tlog-tiles), Checkpoints mit Ed25519 + ML-DSA-65, Nachweise. **Offen:** Tagessiegel mit qualifiziertem Zeitstempel, WORM, Signier-VM |
| D2 Prüfen | `seal-verify` und Testvektoren | offen |
| D3 Freie Anker | Sigstore Rekor, OpenTimestamps | offen |
| D4 Betrieb | VM, Überwachung, Statusseite, Zeugen | offen |
| D5 Angebot | Portal (Anmeldung, Login mit Passkey, Support, Kontobereich, CRA-Dokumente); kostenlos, ohne Gewinnabsicht | **Stufe 1 fertig (0.3.0):** Webseiten in 22 Sprachen ([docs/portal.md](docs/portal.md), [docs/sprachen.md](docs/sprachen.md)); Plan [docs/portal-plan.md](docs/portal-plan.md), weiter mit Stufe 2 (Anmeldeformular) |

## Aufbau

| Crate | Pfad | Zweck |
|---|---|---|
| `seal-log` | `crates/seal-log` | Merkle-Baum, Einschluss- und Konsistenzbeweise, Kachelpfade und -inhalte, Checkpoint-Text, wachsender Baum für den Betrieb |
| `portal-bau` | `crates/portal-bau` | Programm `portal-bau`: baut die Webseiten des Portals aus `portal/` (Vorlagen, Sprachdateien, Markdown) nach `portal/dist/` |
| `seal-api` | `crates/seal-api` | Programm `seal-api` (Dienst und Verwaltungsbefehle, `seal-api hilfe`): API v1, Anmeldung, PostgreSQL, öffentliches Log, signierte Checkpoints |

Wiederverwendet aus [PPCShop](https://github.com/WPreier/PPCShop) (über Git mit fester Version, sobald gebraucht): `ppc-siegel`, `ppc-signer`, `ppc-zeitstempel`, `ppc-worm`.

## Dokumentation

### Server installieren und betreiben (Debian 13)

Wer einen Server für `seals.ppc.at` aufsetzt, liest in dieser Reihenfolge:

| Schritt | Dokument | Inhalt |
|---|---|---|
| 1 | [docs/installation.md](docs/installation.md) | **Installation** ab frischem Debian 13 (nur Grundsystem) bis lauffähig: Benutzer, SSH, Firewall, Zeit, Updates, Rust, Bauen, PostgreSQL, Eingang wahlweise nginx, Apache oder sedat, Dienst `seal-api` mit Signaturschlüssel und erstem Mandanten, Abnahme, neue Version einspielen |
| 2 | [deploy/README.md](deploy/README.md) | **Konfigurationsdateien** für den Server und wohin sie gehören |
| 3 | [docs/neustart.md](docs/neustart.md) | **Neustart** von Diensten und Server, sedat aktualisieren, Prüfung danach |
| 4 | [docs/fehlersuche.md](docs/fehlersuche.md) | **Fehlersuche**: Schnellprüfung, Logs, typische Fehler je Dienst, Diagnose sammeln |

Konfigurationsdateien im Einzelnen:

* [deploy/ssh/10-ppc.conf](deploy/ssh/10-ppc.conf): SSH-Härtung, Verwaltungsbenutzer `sealsadmin`
* [deploy/nginx/seals.ppc.at](deploy/nginx/seals.ppc.at): nginx (Eingang Variante A)
* [deploy/apache/seals.ppc.at.conf](deploy/apache/seals.ppc.at.conf): Apache (Eingang Variante B)
* [deploy/sedat/sedat.toml](deploy/sedat/sedat.toml), [deploy/sedat/sedat-zertifikat](deploy/sedat/sedat-zertifikat), [deploy/sedat/override.conf](deploy/sedat/override.conf): [sedat](https://github.com/WPreier/sedat) (Eingang Variante C)
* [deploy/systemd/seal-api.service](deploy/systemd/seal-api.service), [deploy/seal.env](deploy/seal.env): Dienst `seal-api`
* [deploy/seda/ppc-seal.toml](deploy/seda/ppc-seal.toml): Seda-Site für das Portal (Eingang sedat)
* [deploy/nginx/ppc-seal-portal.conf](deploy/nginx/ppc-seal-portal.conf): Sicherheitsköpfe des Portals bei nginx
* [deploy/portal/seal-portal-veroeffentlichen](deploy/portal/seal-portal-veroeffentlichen): Portal nach `/var/www/seals` veröffentlichen

### Aufbau und Schnittstellen

* [docs/architektur.md](docs/architektur.md): Aufbau, Datenfluss, Vertrauensmodell
* [docs/api.md](docs/api.md): Schnittstelle v1 mit Anmeldung und Beispielen (PowerShell, Bash)
* [docs/log-format.md](docs/log-format.md): Log, Kacheln, Checkpoints, Siegel, Nachweis
* [docs/portal.md](docs/portal.md): Portal (Webseiten): Aufbau, Bauen, Tests, Sprachen, Auslieferung, Sicherheitsköpfe
* [docs/sprachen.md](docs/sprachen.md): Sprachen: welche es gibt, wie sie gewählt werden, übersetzen und prüfen
* [docs/portal-plan.md](docs/portal-plan.md): Plan für das öffentliche Portal (Anmeldung, Login, Support, Kontobereich, CRA-Dokumente), Rechtliches, Stufen, Tests
* [portal/assets/ppc-logo.svg](portal/assets/ppc-logo.svg), [ppc-logo-dunkel.svg](portal/assets/ppc-logo-dunkel.svg): PPC-Logo als Vektor (hell, dunkel), dazu PNG mit transparentem Hintergrund

### Entwicklung, Versionen, Sicherheit

* [docs/versionierung.md](docs/versionierung.md): Versionen, CHANGELOG, Tags, Releases, Sicherung
* [CHANGELOG.md](CHANGELOG.md): alle Änderungen mit Wer, Was, Wann
* [CONTRIBUTING.md](CONTRIBUTING.md): Regeln für Beiträge
* [SECURITY.md](SECURITY.md): Sicherheitslücken melden, Hersteller nach CRA
* [docs/sicherheitsaudit.md](docs/sicherheitsaudit.md): Sicherheitsbericht und Audit nach CRA
* [sicherheit/audits/README.md](sicherheit/audits/README.md): Ablage der Audits
* [sicherheit/bewertungen.toml](sicherheit/bewertungen.toml): Bewertung gemeldeter Schwachstellen (Grundlage für VEX)
* [Sicherheitsbericht aktuell](https://github.com/WPreier/ppc-sealservice/blob/sicherheitsberichte/aktuell.md) (automatisch, Zweig `sicherheitsberichte`)

### Recht

* [LICENSE](LICENSE): Apache License 2.0
* [NOTICE](NOTICE): Copyright, Hersteller, Lizenzhinweise
* [funding.json](funding.json): Förderangaben

## Prüfen und bauen

Voraussetzung: Rust 1.88 oder neuer (Edition 2024). Befehle für PowerShell unter Windows; die Skripte unter `ci/` laufen mit dem `bash` aus Git für Windows.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
bash ci/version.sh              # Versionsnummer überall gleich (Cargo.toml, Cargo.lock, CHANGELOG, README)
bash ci/sicherheitsbericht.sh   # Sicherheitsbericht (braucht cargo-deny)
bash ci/lieferkette.sh          # SBOM nach CycloneDX (braucht cargo-cyclonedx)
```

## Versionen, Releases, Sicherung

Semantische Versionen, jede Änderung mit CHANGELOG-Eintrag, direkt in `main`, Tag `vX.Y.Z` je Version. Ein Tag startet das Release (Prüfung, Sicherheitsbericht GRÜN, SBOM, Prüfsummen) unter [Releases](https://github.com/WPreier/ppc-sealservice/releases). Nach jeder Änderung liegt ein Git-Bundle im Google-Drive-Ordner `ppc-sealservice`. Einzelheiten: [docs/versionierung.md](docs/versionierung.md).

## Lizenz

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC).

Code und Dokumentation unter der **Apache License 2.0** ([LICENSE](LICENSE), Hinweise in [NOTICE](NOTICE)). Wer das Projekt weitergibt, muss nach Apache-2.0 Abschnitt 4 die Datei NOTICE mitgeben.

## Förderung

PPC-Seal wird selbst finanziert. Wer die Entwicklung unterstützen will: [`funding.json`](funding.json) (Format von [fundingjson.org](https://fundingjson.org), gelesen z. B. von FLOSS/fund).
