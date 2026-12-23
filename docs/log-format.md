# Log-Format

*English: [log-format.md](en/log-format.md)*

Stand 0.2.0 (11.12.2026).

| Teil | Festlegung | Quelle |
|---|---|---|
| Baum | Merkle-Baum nach RFC 9162: Blatt `SHA-256(0x00 ‖ daten)`, Knoten `SHA-256(0x01 ‖ links ‖ rechts)`, leerer Baum `SHA-256("")` | RFC 9162 Abschnitt 2.1 |
| Blattdaten | `mandant-id (16 Bytes UUID) ‖ hash (32 Bytes)`, also 48 Bytes | – |
| Kacheln | Höhe 8, Breite 256; `tile/<L>/<N>[.p/<W>]`, Index in Dreiergruppen (`x001/x234/067`); Eintragskacheln `tile/entries/<N>` (je Eintrag 2 Bytes Länge big-endian, dann die 48 Bytes Blattdaten); ausgeliefert unter `https://seals.ppc.at/log/<jahr>/tile/…` | C2SP tlog-tiles |
| Checkpoint | `<herkunft>\n<größe>\n<wurzel base64>\n`, Herkunft `seals.ppc.at/log/<jahr>` (neues Log je Kalenderjahr nach UTC, damit Logs nicht endlos wachsen); neuer Checkpoint alle `SEAL_TAKT` Sekunden, wenn das Log gewachsen ist | C2SP tlog-checkpoint |
| Signatur des Checkpoints | Notiz nach C2SP signed-note: erste Zeile Ed25519 (Typ `0x01`, Schlüsselname `seals.ppc.at/log`), zweite Zeile ML-DSA-65 nach FIPS 204 ohne Kontext (Typ `0xff` gefolgt von `ppc-ml-dsa-65`, Schlüsselname `seals.ppc.at/log/ml-dsa-65`). Je Zeile `— <name> <base64(id ‖ signatur)>`, Schlüssel-ID = erste 4 Bytes von `SHA-256(name ‖ 0x0A ‖ typ ‖ öffentlicher schlüssel)`. Beide Signaturen müssen gültig sein. Prüfschlüssel unter `/schluessel/` | C2SP signed-note; ML-DSA-Zeile ist PPC-Erweiterung |
| Tagessiegel | Siegelformat v1 aus PPCShop (`ppc-siegel`), Körper mit Checkpoint-Größe und -Wurzel statt Journal-Folge | PPCShop `docs/schnittstellen/` |
| Nachweis | `ppc-nachweis/1` (api.md) | – |

Prüfung im Code: `crates/seal-log/tests/merkle.rs` (Testvektoren von Certificate Transparency, alle Beweise bis 40 Blätter, Kachelpfade, Checkpoint), `crates/seal-log/tests/baum.rs` (wachsender Baum bitgleich zu `merkle`, Kacheln, Kachelpfade lesen), `crates/seal-api` (Signaturzeilen prüfbar; Ablauf mit PostgreSQL von der Einreichung bis zum geprüften Nachweis).

Quellen: RFC 9162 https://www.rfc-editor.org/rfc/rfc9162 · C2SP tlog-tiles https://c2sp.org/tlog-tiles · C2SP tlog-checkpoint https://c2sp.org/tlog-checkpoint · C2SP signed-note https://c2sp.org/signed-note
