# PPC-Siegel (ppc-sealservice)

**Version 0.1.7 · Dienst `seals.ppc.at` · Apache-2.0 (Code und Dokumentation)**

PPC-Siegel macht Aufzeichnungen nachweisbar unverändert, ohne dass die Daten das Haus verlassen. Ein Kunde schickt nur **Hashes** (SHA-256) seiner Kassenjournale, Rechnungen, Verträge oder Protokolle. Der Dienst trägt sie in ein öffentliches **Transparenz-Log** ein, versiegelt es täglich **hybrid und quantensicher** (Ed25519 + ML-DSA-65), holt einen **qualifizierten eIDAS-Zeitstempel**, legt alles **7 Jahre unlöschbar** ab (WORM) und verankert es zusätzlich kostenlos in Sigstore Rekor und OpenTimestamps. Jeder Kunde bekommt je Hash einen **Nachweis**, den er mit dem offenen Prüfprogramm **ohne PPC** prüfen kann.

Hersteller: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Österreich · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) · +43 664 8585826 (siehe [NOTICE](NOTICE)). Plan: ShopPlan Kap. 49 Abschnitt 6 (O-102). Mitautor: Claude (Anthropic).

## Stand

| Teil | Inhalt | Stand |
|---|---|---|
| D1 Kern | Log (`seal-log`), Speicher, API `POST /v1/hashes`, `GET /v1/nachweis/{hash}`, Mandanten | **begonnen:** `seal-log` (Merkle-Baum RFC 9162, Beweise, Kacheln C2SP tlog-tiles, Checkpoint) |
| D2 Prüfen | `seal-verify` und Testvektoren | offen |
| D3 Freie Anker | Sigstore Rekor, OpenTimestamps | offen |
| D4 Betrieb | VM, Überwachung, Statusseite, Zeugen | offen |
| D5 Angebot | Portal, Preise, Abrechnung über PPCShop | offen |

## Aufbau

| Crate | Pfad | Zweck |
|---|---|---|
| `seal-log` | `crates/seal-log` | Merkle-Baum, Einschluss- und Konsistenzbeweise, Kachelpfade und -inhalte, Checkpoint-Text |

Wiederverwendet aus [PPCShop](https://github.com/WPreier/PPCShop) (über Git mit fester Version, sobald gebraucht): `ppc-siegel`, `ppc-signer`, `ppc-zeitstempel`, `ppc-worm`.

## Dokumentation

Betrieb des Servers (Debian 13):

* [docs/installation.md](docs/installation.md): Installation ab frischem Debian 13 bis lauffähig, Eingang wahlweise nginx, Apache oder sedat
* [docs/neustart.md](docs/neustart.md): Dienste und Server neu starten, Prüfung danach
* [docs/fehlersuche.md](docs/fehlersuche.md): Logs, typische Fehler, Prüfbefehle
* [deploy/](deploy/README.md): Konfigurationsdateien für den Server (nginx, Apache, sedat, systemd)

Entwicklung und Aufbau:

* [docs/architektur.md](docs/architektur.md): Aufbau, Datenfluss, Vertrauensmodell
* [docs/api.md](docs/api.md): Schnittstelle v1 (Entwurf)
* [docs/log-format.md](docs/log-format.md): Log, Kacheln, Checkpoints, Siegel, Nachweis
* [docs/versionierung.md](docs/versionierung.md): Versionen, CHANGELOG, Releases
* [docs/sicherheitsaudit.md](docs/sicherheitsaudit.md): Sicherheitsbericht und Audit nach CRA
* [SECURITY.md](SECURITY.md), [CHANGELOG.md](CHANGELOG.md), [CONTRIBUTING.md](CONTRIBUTING.md)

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

PPC-Seals wird selbst finanziert. Wer die Entwicklung unterstützen will: [`funding.json`](funding.json) (Format von [fundingjson.org](https://fundingjson.org), gelesen z. B. von FLOSS/fund).
