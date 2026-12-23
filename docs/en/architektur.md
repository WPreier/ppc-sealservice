# Architecture of PPC-Seal

*Deutsch: [architektur.md](../architektur.md)*

As of 0.3.1 (23.12.2026). Plan: ShopPlan ch. 49 section 6.

## Data flow

```
Customer (tenant)              seals.ppc.at                         signing VM / providers
  │ POST /v1/hashes  ─────────▶ seal-api ──▶ PostgreSQL (entry with a fixed index)
  │   (SHA-256 only)              │
  │                               ▼ immediately
  │                         seal-log: append the leaf to the tree in memory
  │                               │ every SEAL_TAKT seconds (default 60)
  │                               ▼
  │                         Checkpoint (C2SP) ─────── sign ─────────▶ for the time being in seal-api,
  │                                                                   later ppc-signer (purpose "dienst")
  │                               │ daily at 02:30 Vienna time
  │                               ▼
  │                         Daily seal ──── qualified timestamp ────────▶ TSA (V-39)
  │                               ├── WORM storage (S3 Object Lock, 7 years)
  │                               ├── Sigstore Rekor (entry of the seal hash)
  │                               └── OpenTimestamps (Bitcoin anchor)
  │ GET /v1/nachweis/{hash} ◀── proof: inclusion proof + checkpoint + seal + timestamp
  ▼
seal-verify (offline, without PPC)
```

## Components

| Component | Task | Status |
|---|---|---|
| `seal-log` | Merkle tree (RFC 9162), proofs, tiles (C2SP tlog-tiles), checkpoint text; growing tree `baum::Baum` for operation | 0.1.0, tree since 0.2.0 |
| `portal-bau` | Builds the web pages of the portal (static, 22 languages, see [sprachen.md](sprachen.md)) from `portal/`; served by Seda, nginx or Apache, see [portal.md](portal.md) | 0.3.0 |
| `seal-api` | Program `seal-api`: HTTP API v1 behind the entry point (`127.0.0.1:8092`), authentication per tenant with HMAC, rate limiting per tenant, public log, checkpoints with Ed25519 + ML-DSA-65, administration commands; storage in PostgreSQL (module `speicher`, instead of a separate crate `seal-store`) | 0.2.0 |
| `seal-siegel` | Have checkpoints signed by the signing VM, daily seal, timestamp, WORM; uses the crates from PPCShop | D1, second part |
| `seal-verify` | Verification program for proofs, written independently (RustCrypto instead of AWS-LC) | D2 |
| `seal-anker` | Rekor and OpenTimestamps | D3 |

## Trust model

* **The customer does not have to trust PPC:** Every proof can be checked with public keys, public checkpoints and the timestamp of an independent provider.
* **PPC cannot rewrite unnoticed:** Consistency proofs between checkpoints; checkpoints public (and countersigned by witnesses, D4); hash of the seal additionally in Rekor and Bitcoin.
* **No customer data:** Only hashes arrive. Recommendation to customers: compute the hash over data together with a secret random value ("salt") so that nobody can infer short contents from the hash.
* **Keys:** Goal: signing key only on the signing VM (Clevis/Tang), with its own purpose `dienst` (service), separate from the shop's journal key. **Transition since 0.2.0:** Until the signing VM exists, `seal-api` signs itself with a key pair from `/etc/seal/signatur.key` (readable only by root, handed to the service through systemd `LoadCredential`). When moving to the signing VM there will be a new key pair; the old public keys stay published under `/schluessel/` so that old checkpoints remain verifiable.
* **One writer:** Exactly one `seal-api` runs per database; indexes are assigned in the process without gaps. Entries and checkpoints are protected in the database against `UPDATE` and `DELETE` (triggers). On start, `seal-api` checks that every stored checkpoint matches the stored entries, and otherwise does not start.
* **Quantum-safe:** every signature twice, Ed25519 and ML-DSA-65; both must be valid.
