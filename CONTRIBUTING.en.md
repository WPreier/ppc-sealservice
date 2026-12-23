# Contributing

*Deutsch: [CONTRIBUTING.md](CONTRIBUTING.md)*

Thank you for your interest in PPC-Seal. Here are the rules in brief; details in [docs/en/versionierung.md](docs/en/versionierung.md).

* **Language:** code identifiers and comments in German, documentation in German and English, texts for users in all languages ([docs/en/sprachen.md](docs/en/sprachen.md)). Reviews of translations are especially welcome.
* **Quality:** `cargo fmt`, Clippy without warnings (`-D warnings`), no `unsafe`, no `unwrap`/`expect`/`panic` outside tests, documentation for everything public. New features come with tests; formats with test vectors.
* **Version and CHANGELOG:** Every change raises the version and gets a CHANGELOG entry (who, what, when). `ci/version.sh` checks that the number is the same everywhere.
* **Supply chain:** New dependencies only with a licence from `deny.toml` and without known vulnerabilities (`cargo deny check`). Reports get an assessment in `sicherheit/bewertungen.toml`.
* **Vulnerabilities** never as a public issue, but as described in [SECURITY.en.md](SECURITY.en.md).
* **Licence:** Contributions to code and documentation are under Apache-2.0 (section 5 of the licence).

Main development commits directly to `main` (the manufacturer's rule). External contributions please as a pull request; they are adopted after review.
