# Log format

*Deutsch: [log-format.md](../log-format.md)*

As of 0.2.0 (11.12.2026).

| Part | Definition | Source |
|---|---|---|
| Tree | Merkle tree according to RFC 9162: leaf `SHA-256(0x00 ‖ daten)` (`daten` = data), node `SHA-256(0x01 ‖ links ‖ rechts)` (left, right), empty tree `SHA-256("")` | RFC 9162 section 2.1 |
| Leaf data | `mandant-id (16 Bytes UUID) ‖ hash (32 Bytes)` (`mandant-id` = tenant ID), so 48 bytes | – |
| Tiles | Height 8, width 256; `tile/<L>/<N>[.p/<W>]`, index in groups of three (`x001/x234/067`); entry tiles `tile/entries/<N>` (2 bytes of length big-endian per entry, then the 48 bytes of leaf data); served under `https://seals.ppc.at/log/<jahr>/tile/…` (`<jahr>` = year) | C2SP tlog-tiles |
| Checkpoint | `<herkunft>\n<größe>\n<wurzel base64>\n` (origin, size, root), origin `seals.ppc.at/log/<jahr>` (a new log per calendar year in UTC so that logs do not grow forever); a new checkpoint every `SEAL_TAKT` seconds if the log has grown | C2SP tlog-checkpoint |
| Signature of the checkpoint | Note according to C2SP signed-note: first line Ed25519 (type `0x01`, key name `seals.ppc.at/log`), second line ML-DSA-65 according to FIPS 204 without context (type `0xff` followed by `ppc-ml-dsa-65`, key name `seals.ppc.at/log/ml-dsa-65`). Per line `— <name> <base64(id ‖ signatur)>`, key ID = first 4 bytes of `SHA-256(name ‖ 0x0A ‖ typ ‖ öffentlicher schlüssel)` (type, public key). Both signatures must be valid. Verification keys under `/schluessel/` | C2SP signed-note; the ML-DSA line is a PPC extension |
| Daily seal | Seal format v1 from PPCShop (`ppc-siegel`), body with checkpoint size and root instead of the journal sequence | PPCShop `docs/schnittstellen/` |
| Proof | `ppc-nachweis/1` ([api.md](api.md)) | – |

Checks in the code: `crates/seal-log/tests/merkle.rs` (test vectors from Certificate Transparency, all proofs up to 40 leaves, tile paths, checkpoint), `crates/seal-log/tests/baum.rs` (growing tree bit-identical to `merkle`, tiles, reading tile paths), `crates/seal-api` (signature lines verifiable; flow with PostgreSQL from submission to the verified proof).

Sources: RFC 9162 https://www.rfc-editor.org/rfc/rfc9162 · C2SP tlog-tiles https://c2sp.org/tlog-tiles · C2SP tlog-checkpoint https://c2sp.org/tlog-checkpoint · C2SP signed-note https://c2sp.org/signed-note
