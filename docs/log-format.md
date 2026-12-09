# Log-Format

Stand 0.1.0 (9.12.2026).

| Teil | Festlegung | Quelle |
|---|---|---|
| Baum | Merkle-Baum nach RFC 9162: Blatt `SHA-256(0x00 ‖ daten)`, Knoten `SHA-256(0x01 ‖ links ‖ rechts)`, leerer Baum `SHA-256("")` | RFC 9162 Abschnitt 2.1 |
| Blattdaten | `mandant-id (16 Bytes UUID) ‖ hash (32 Bytes)` (Entwurf, siehe api.md) | – |
| Kacheln | Höhe 8, Breite 256; `tile/<L>/<N>[.p/<W>]`, Index in Dreiergruppen (`x001/x234/067`); Eintragskacheln `tile/entries/<N>` | C2SP tlog-tiles |
| Checkpoint | `<herkunft>\n<größe>\n<wurzel base64>\n`, Herkunft `seals.ppc.at/log/<jahr>` (neues Log je Kalenderjahr, damit Logs nicht endlos wachsen) | C2SP tlog-checkpoint |
| Signatur des Checkpoints | Notiz nach C2SP signed-note: Ed25519 (Standard, für Zeugen lesbar) und zusätzlich ML-DSA-65 als zweite Signaturzeile mit eigenem Schlüsselnamen | C2SP signed-note; ML-DSA-Zeile ist PPC-Erweiterung |
| Tagessiegel | Siegelformat v1 aus PPCShop (`ppc-siegel`), Körper mit Checkpoint-Größe und -Wurzel statt Journal-Folge | PPCShop `docs/schnittstellen/` |
| Nachweis | `ppc-nachweis/1` (api.md) | – |

Prüfung im Code: `crates/seal-log/tests/merkle.rs` (Testvektoren von Certificate Transparency, alle Beweise bis 40 Blätter, Kachelpfade, Checkpoint).

Quellen: RFC 9162 https://www.rfc-editor.org/rfc/rfc9162 · C2SP tlog-tiles https://c2sp.org/tlog-tiles · C2SP tlog-checkpoint https://c2sp.org/tlog-checkpoint · C2SP signed-note https://c2sp.org/signed-note
