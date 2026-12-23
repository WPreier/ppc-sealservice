# Versioning and documentation

*Deutsch: [versionierung.md](../versionierung.md)*

Applies to ppc-sealservice as well as to PPCShop and ShopPlan (rule by Wolfgang Preier, 9.12.2026; working directly in `main` and backup added on 10.12.2026).

## Rules

* **Semantic versions** `MAJOR.MINOR.PATCH` in the workspace (`Cargo.toml`, `workspace.package.version`; all crates inherit them). Before 1.0.0: MINOR for new features or changed interfaces, PATCH for fixes, documentation and CI.
* **Every change** that goes into `main` gets a new version and an entry in the [CHANGELOG](../../CHANGELOG.en.md) with who, what, when (and the request it comes from).
* **Consistent:** The same number is in `Cargo.toml`, `Cargo.lock`, the topmost CHANGELOG entry (with date) and the header line of the README, each also in the English version (`CHANGELOG.en.md`, `README.en.md`). `ci/version.sh` checks this in CI on every push.
* **Interfaces** carry their own version in the path (`/v1/…`) and in the format (`ppc-seal/1`, `ppc-proof/1`). An incompatible change needs `/v2/`; `/v1/` stays for at least 24 months. One-time exception: with 0.4.0 the names in `/v1/` were changed to English before the public launch (request by Wolfgang Preier, 23.12.2026; old and new names in [api.md](api.md)).
* **Names:** paths, headers, fields and error codes of the API and all folders have English names (since 0.4.0).
* **Formats for the long term:** Log, tiles, checkpoints, seals and proofs must remain verifiable for 10 years. Old formats are never removed, only added to.
* **Two languages:** Every document exists in German and English (`docs/x.md` and `docs/en/x.md`, otherwise `X.md` and `X.en.md`); German prevails. A test requires both versions and checks all links (see [sprachen.md](sprachen.md)).
* **Documentation** is in the repository (`docs/`), is updated with the same change and is under Apache-2.0 like the code (up to 0.1.4: CC0).

## Steps of a change

1. Make the change, update the documentation in the same commit.
2. Raise the version: `Cargo.toml` (`workspace.package.version`), then `cargo update -w` (brings `Cargo.lock` along), header line in `README.md` and `README.en.md`, new entry at the top of `CHANGELOG.md` and `CHANGELOG.en.md` (`## [X.Y.Z] (TT.MM.JJJJ)` with day, month, year; at the bottom the comparison link `[X.Y.Z]: …/compare/vA.B.C...vX.Y.Z`; below the heading who, what).
3. Check: `bash ci/version.sh`, `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`.
4. **Commit and push directly to `main`** (rule by Wolfgang Preier, 10.12.2026; no branches for pull requests). CI and the security report run on every push to `main`.
5. **Tag** `vX.Y.Z` as an annotated tag on the commit of the version and push it (PowerShell, see below).
6. **Backup** (see below).

## Commands on Windows (PowerShell)

Wolfgang works on Windows; all commands here are written for PowerShell, one line per command. The scripts under `ci/` are Bash scripts and run with the `bash` from Git for Windows (or in CI).

Set and push a tag:

```powershell
git fetch origin
git tag -a vX.Y.Z <commit> -m "ppc-sealservice X.Y.Z"
git push origin vX.Y.Z
```

Checks before the commit:

```powershell
bash ci/version.sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## Release

A pushed tag `vX.Y.Z` starts `.github/workflows/release.yml`:

* `ci/version.sh --tag`: the tag matches the version and is on `main`.
* Format, Clippy, tests.
* Security report with traffic light **GREEN** on the release commit (otherwise the release is aborted; CRA Annex I Part I 2 a).
* SBOM as CycloneDX per crate (`ci/lieferkette.sh`), source archive, security report and `SHA256SUMS` over everything.
* GitHub release with the CHANGELOG entry of the version as its text.

Still open: signed release manifest (checklist B-07) and entry in the update record (CRA) as soon as the service is delivered.

## Backup

After every change in `main`, a Git bundle with all branches and tags:

```powershell
git bundle create ppc-sealservice-X.Y.Z.bundle --all
git bundle verify ppc-sealservice-X.Y.Z.bundle
```

Stored in the Google Drive folder **ppc-sealservice** (file `ppc-sealservice-X.Y.Z.bundle`, older ones are kept) and in the project files (`backup/`). To restore: `git clone .\ppc-sealservice-X.Y.Z.bundle ppc-sealservice`.
