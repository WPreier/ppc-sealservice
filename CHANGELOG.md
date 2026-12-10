# Änderungen

Jede Änderung bekommt eine neue Versionsnummer (siehe [docs/versionierung.md](docs/versionierung.md)) und hier einen Eintrag mit Wer, Was und Wann.

## 0.1.1 (10.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung 10.12.2026, 01:26: statt NLnet nur FLOSS/fund). Was: Förderangaben.

* `funding.json` nach Schema fundingjson.org v1.1.0 für FLOSS/fund: Träger, Projekte PPC-Seals, PPCShop PQ-Journal und ShopTest-Simulatoren, Bedarf 45.000 € (600 h) und freie Beträge, Kanal SEPA (Bankdaten nur auf Anfrage).
* `.well-known/funding-manifest-urls`: bestätigt, dass dieses Manifest für das Repository sprechen darf.

## 0.1.0 (9.12.2026)

Wer: Claude (Anthropic) im Auftrag von Wolfgang Preier (Entscheidung O-102, 9.12.2026, 23:31; Repository und Adresse `seals.ppc.at` 23:42). Was: Grundgerüst.

* Rust-Workspace, Lizenz Apache-2.0 / CC0, `deny.toml`, Clippy-Regeln.
* `seal-log`: Merkle-Baum nach RFC 9162 (geprüft mit den Testvektoren von Certificate Transparency), Einschluss- und Konsistenzbeweise mit Prüfung (alle Beweise bis Größe 40 getestet, Fälschungen fallen auf), Kachelpfade und -inhalte nach C2SP tlog-tiles, Checkpoint-Text nach C2SP tlog-checkpoint.
* Dokumentation: Architektur, API v1 (Entwurf), Log-Format, Versionierung, Sicherheitsaudit.
* Sicherheitsbericht nach CRA (`ci/sicherheitsbericht.sh`), wöchentlich und nach jedem Merge, online auf dem Zweig `sicherheitsberichte`; CI für Format, Clippy, Tests, cargo deny.
