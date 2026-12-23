# PPC-Seal (ppc-sealservice)

*Deutsch: [README.md](README.md)*

**Version 0.3.1 · Service `seals.ppc.at` · Apache-2.0 (code and documentation)**

**Setting up a server:** [Installation](docs/en/installation.md) · [Restart](docs/en/neustart.md) · [Troubleshooting](docs/en/fehlersuche.md) · [Configuration files](deploy/README.en.md)

PPC-Seal makes it provable that records have not been changed, without the data ever leaving the house. A customer sends only **hashes** (SHA-256) of their cash journals, invoices, contracts or logs. The service enters them in a public **transparency log**, seals it daily in a **hybrid, quantum-safe** way (Ed25519 + ML-DSA-65), obtains a **qualified eIDAS timestamp**, stores everything **undeletably for 7 years** (WORM) and additionally anchors it free of charge in Sigstore Rekor and OpenTimestamps. For each hash, every customer receives a **proof** that they can check with the open verification program **without PPC**.

Manufacturer: **Wolfgang Preier**, Penguin Power Communication (PPC), Sportplatzgasse 3, 7441 Pilgersdorf, Austria · <https://www.ppc.at> · [preier@ppc.at](mailto:preier@ppc.at) · +43 664 8585826 (see [NOTICE](NOTICE)). Plan: ShopPlan ch. 49 section 6 (O-102). Co-author: Claude (Anthropic).

## Status

| Part | Content | Status |
|---|---|---|
| D1 Core | Log (`seal-log`), storage, API `POST /v1/hashes`, `GET /v1/nachweis/{hash}`, tenants, daily seal | **first part finished (0.2.0):** program `seal-api` with API v1, tenants with HMAC, storage in PostgreSQL, public log (C2SP tlog-tiles), checkpoints with Ed25519 + ML-DSA-65, proofs. **Open:** daily seal with qualified timestamp, WORM, signing VM |
| D2 Verification | `seal-verify` and test vectors | open |
| D3 Free anchors | Sigstore Rekor, OpenTimestamps | open |
| D4 Operation | VM, monitoring, status page, witnesses | open |
| D5 Offering | Portal (application, login with passkey, support, account area, CRA documents); free of charge, not for profit | **stage 1 finished (0.3.0):** web pages in 22 languages ([docs/en/portal.md](docs/en/portal.md), [docs/en/sprachen.md](docs/en/sprachen.md)); plan [docs/en/portal-plan.md](docs/en/portal-plan.md), next is stage 2 (application form) |

## Structure

| Crate | Path | Purpose |
|---|---|---|
| `seal-log` | `crates/seal-log` | Merkle tree, inclusion and consistency proofs, tile paths and contents, checkpoint text, growing tree for operation |
| `portal-bau` | `crates/portal-bau` | Program `portal-bau`: builds the web pages of the portal from `portal/` (templates, language files, Markdown) into `portal/dist/` |
| `seal-api` | `crates/seal-api` | Program `seal-api` (service and administration commands, `seal-api hilfe`): API v1, authentication, PostgreSQL, public log, signed checkpoints |

Reused from [PPCShop](https://github.com/WPreier/PPCShop) (via Git with a pinned version, once needed): `ppc-siegel`, `ppc-signer`, `ppc-zeitstempel`, `ppc-worm`.

## Documentation

### Installing and operating the server (Debian 13)

If you are setting up a server for `seals.ppc.at`, read in this order:

| Step | Document | Content |
|---|---|---|
| 1 | [docs/en/installation.md](docs/en/installation.md) | **Installation** from a fresh Debian 13 (base system only) to a running service: users, SSH, firewall, time, updates, Rust, building, PostgreSQL, entry point with nginx, Apache or sedat, service `seal-api` with signing key and first tenant, acceptance check, installing a new version |
| 2 | [deploy/README.md](deploy/README.en.md) | **Configuration files** for the server and where they belong |
| 3 | [docs/en/neustart.md](docs/en/neustart.md) | **Restart** of services and server, updating sedat, checks afterwards |
| 4 | [docs/en/fehlersuche.md](docs/en/fehlersuche.md) | **Troubleshooting**: quick check, logs, typical errors per service, collecting diagnostics |

The configuration files in detail:

* [deploy/ssh/10-ppc.conf](deploy/ssh/10-ppc.conf): SSH hardening, administration user `sealsadmin`
* [deploy/nginx/seals.ppc.at](deploy/nginx/seals.ppc.at): nginx (entry point variant A)
* [deploy/apache/seals.ppc.at.conf](deploy/apache/seals.ppc.at.conf): Apache (entry point variant B)
* [deploy/sedat/sedat.toml](deploy/sedat/sedat.toml), [deploy/sedat/sedat-zertifikat](deploy/sedat/sedat-zertifikat), [deploy/sedat/override.conf](deploy/sedat/override.conf): [sedat](https://github.com/WPreier/sedat) (entry point variant C)
* [deploy/systemd/seal-api.service](deploy/systemd/seal-api.service), [deploy/seal.env](deploy/seal.env): service `seal-api`
* [deploy/seda/ppc-seal.toml](deploy/seda/ppc-seal.toml): Seda site for the portal (entry point sedat)
* [deploy/nginx/ppc-seal-portal.conf](deploy/nginx/ppc-seal-portal.conf): security headers of the portal with nginx
* [deploy/portal/seal-portal-veroeffentlichen](deploy/portal/seal-portal-veroeffentlichen): publish the portal to `/var/www/seals`

### Structure and interfaces

* [docs/en/architektur.md](docs/en/architektur.md): structure, data flow, trust model
* [docs/en/api.md](docs/en/api.md): API v1 with authentication and examples (PowerShell, Bash)
* [docs/en/log-format.md](docs/en/log-format.md): log, tiles, checkpoints, seals, proof
* [docs/en/portal.md](docs/en/portal.md): portal (web pages): structure, building, tests, languages, delivery, security headers
* [docs/en/sprachen.md](docs/en/sprachen.md): languages: which ones exist, how they are chosen, translating and reviewing
* [docs/en/portal-plan.md](docs/en/portal-plan.md): plan for the public portal (application, login, support, account area, CRA documents), legal matters, stages, tests
* [portal/assets/ppc-logo.svg](portal/assets/ppc-logo.svg), [ppc-logo-dunkel.svg](portal/assets/ppc-logo-dunkel.svg): PPC logo as a vector (light, dark), plus PNG with a transparent background

### Development, versions, security

* [docs/en/versionierung.md](docs/en/versionierung.md): versions, CHANGELOG, tags, releases, backup
* [CHANGELOG.en.md](CHANGELOG.en.md): all changes with who, what, when
* [CONTRIBUTING.en.md](CONTRIBUTING.en.md): rules for contributions
* [SECURITY.en.md](SECURITY.en.md): reporting vulnerabilities, manufacturer under the CRA
* [docs/en/sicherheitsaudit.md](docs/en/sicherheitsaudit.md): security report and audit under the CRA
* [sicherheit/audits/README.en.md](sicherheit/audits/README.en.md): where the audits are kept
* [sicherheit/bewertungen.toml](sicherheit/bewertungen.toml): assessment of reported vulnerabilities (basis for VEX)
* [Current security report](https://github.com/WPreier/ppc-sealservice/blob/sicherheitsberichte/aktuell.md) (automatic, in German, branch `sicherheitsberichte`)

### Legal

* [LICENSE](LICENSE): Apache License 2.0
* [NOTICE](NOTICE): copyright, manufacturer, licence notes
* [funding.json](funding.json): funding information

## Checking and building

Requirement: Rust 1.88 or newer (edition 2024). Commands are for PowerShell on Windows; the scripts under `ci/` run with the `bash` from Git for Windows.

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
bash ci/version.sh              # version number the same everywhere (Cargo.toml, Cargo.lock, CHANGELOG, README)
bash ci/sicherheitsbericht.sh   # security report (needs cargo-deny)
bash ci/lieferkette.sh          # SBOM in CycloneDX format (needs cargo-cyclonedx)
```

## Versions, releases, backup

Semantic versions, every change with a CHANGELOG entry, directly in `main`, tag `vX.Y.Z` per version. A tag starts the release (checks, security report GREEN, SBOM, checksums) under [Releases](https://github.com/WPreier/ppc-sealservice/releases). After every change a Git bundle is stored in the Google Drive folder `ppc-sealservice`. Details: [docs/en/versionierung.md](docs/en/versionierung.md).

## Licence

Copyright 2026 Wolfgang Preier, Penguin Power Communication (PPC).

Code and documentation are under the **Apache License 2.0** ([LICENSE](LICENSE), notes in [NOTICE](NOTICE)). Anyone who passes on the project must include the NOTICE file according to Apache-2.0 section 4.

## Funding

PPC-Seal is self-funded. If you want to support development: [`funding.json`](funding.json) (format of [fundingjson.org](https://fundingjson.org), read for example by FLOSS/fund).
