# Änderungen

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/versionierung.md](docs/versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## 0.1.0 (9.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung O-102, 9.12.2026, 23:31; Repository und Adresse `seals.ppc.at` 23:42). Was: Grundgerüst.

* Rust-Workspace, Lizenz Apache-2.0 / CC0, `deny.toml`, Clippy-Regeln.
* `seal-log`: Merkle-Baum nach RFC 9162 (geprüft mit den Testvektoren von Certificate Transparency), Einschluss- und Konsistenzbeweise mit Prüfung (alle Beweise bis Größe 40 getestet, Fälschungen fallen auf), Kachelpfade und -inhalte nach C2SP tlog-tiles, Checkpoint-Text nach C2SP tlog-checkpoint.
* Dokumentation: Architektur, API v1 (Entwurf), Log-Format, Versionierung, Sicherheitsaudit.
* Sicherheitsbericht nach CRA (`ci/sicherheitsbericht.sh`), wöchentlich und nach jedem Merge, online auf dem Zweig `sicherheitsberichte`; CI für Format, Clippy, Tests, cargo deny.
