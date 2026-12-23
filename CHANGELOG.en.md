# Changes

*Deutsch: [CHANGELOG.md](CHANGELOG.md)*

Every change gets a new version number (see [docs/en/versionierung.md](docs/en/versionierung.md)) and an entry here with who, what and when. Dates are day.month.year, times Vienna time; quotations are translated.

## [0.4.2] (23.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (output from kmbhelp 23.12.2026, 20:07: installing 0.4.0). What: fixed an error in the sedat configuration, helper script, documentation.

* **Fixed:** `deploy/sedat/sedat.toml` did not forward the API correctly: sedat removed `/v1`, `/log`, `/seals` and `/keys` from the path, and with a sedat that sends the PROXY protocol for other sites, `seal-api` answered `400`. The API routes now set `strip_prefix = false` and `proxy_protocol_outbound = "off"`; this needs **sedat 0.3.3 or later**.
* **New `deploy/sedat/seal-sedat-block`:** exchanges only the block for `seals.ppc.at` in a `sedat.toml` shared with other sites (check, apply with backup, back).
* **Tests:** tried out with sedat 0.3.3, Seda 0.2.11 and the real `seal-api`, configuration as on kmbhelp with several sites: submission, proof, log, keys, portal; other sites unchanged, way back checked.

## [0.4.1] (23.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (report 23.12.2026, 19:50: errors when installing 0.4.0 on kmbhelp). What: documentation.

* `docs/en/installation.md`, section 12: explicitly as `sealsadmin`, fetch the new source first; if sedat is shared with other sites, never replace `sedat.toml`, only exchange the block for `seals.ppc.at`.
* `docs/en/fehlersuche.md`: `portal-build not found` and missing `seal-portal-veroeffentlichen`.

## [0.4.0] (23.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 23.12.2026, 19:34: "Please rewrite all APIs in English and all folder names used in English"). What: API and folder names in English. **Not backward compatible:** the German names of the API are no longer accepted; old and new names in `docs/en/api.md`, installing on the server in `docs/en/installation.md`, section 12.

* **API, paths:** `/v1/proof/{hash}` (previously `/v1/nachweis/{hash}`), `/v1/health` (`/v1/gesund`), `/seals/` (`/siegel/`), `/keys/` (`/schluessel/`).
* **API, headers:** `PPC-Time` (previously `PPC-Zeit`), `PPC-Signature` (`PPC-Signatur`); `seal-api headers` prints the new headers.
* **API, fields and values:** all JSON fields, status values and error codes (`code`) in English, proof format `ppc-proof/1` (previously `ppc-nachweis/1`). Messages in all 22 languages use the new names.
* **Unchanged:** the way the signature is computed, database, signing keys, tenants, leaves, tiles, checkpoints, settings (`SEAL_…`) and administration commands (German and English).
* **Entry points:** sedat (routes, health check), nginx and Apache changed to the new paths.
* **Folders in the repository:** `crates/portal-build` (previously `portal-bau`; the program has the new name too), `crates/seal-api/texts` (`texte`), `portal/content` (`inhalt`), `portal/texts` (`texte`), `portal/templates` (`vorlagen`), `security` (`sicherheit`), build results `build/sbom`, `build/security-report`, `build/release` (`ziel/…`).
* **Folders of the web pages**, and with them the addresses: `registration/`, `classification/`, `imprint/`, `privacy/`, `terms/`, `accessibility/`, `error/` (previously `anmeldung/`, `einordnung/`, `impressum/`, `datenschutz/`, `nutzungsbedingungen/`, `barrierefreiheit/`, `fehler/`), the same in every language.
* **Other folders:** previous version of the portal `/var/www/seals.old` (previously `seals.alt`), history on the branch `sicherheitsberichte` under `reports/` (`berichte/`), new backups in the project files under `backup/` (`sicherung/`).
* **Tests:** all Rust tests with PostgreSQL 16, trial run of `seal-api` (submission, proof, all paths; old paths return `404`), all 309 pages in the browser, nginx 1.24 (without `http2 on`) and Apache 2.4 with the new paths.
* **Portal plan:** stages 2 to 7 move on by one version (0.5.0 to 0.10.0).

## [0.3.1] (23.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 23.12.2026, 00:34: complete app in English, all user interfaces in all living EU languages with more than 1 million native speakers without Greek and Bulgarian, German and English stay, link and document everything). What: 22 languages, programs and documentation in English.

* **22 languages** for portal and API: German, English, new Danish, Estonian, Finnish, French, Galician, Italian, Catalan, Croatian, Latvian, Lithuanian, Dutch, Polish, Portuguese, Romanian, Swedish, Slovak, Slovenian, Spanish, Czech, Hungarian. Selection with figures, sources and borderline cases in `docs/sprachen.md`.
* **Marking:** All versions except German are machine-translated and not yet reviewed by native speakers; this is stated in the footer with a link to the German version (switch `maschinell` per language file). Legal texts exist only in German (binding) and English; the other languages show the English text with a notice.
* **Portal:** fold-out language selection on every page (without JavaScript), `hreflang` for all languages, CRA documents in German and English (new `SECURITY.en.md`, `CHANGELOG.en.md`). 323 files, of which 309 pages.
* **API:** `fehler` and `hinweis` in the language from `Accept-Language` (German without the header), plus `Content-Language`; new field `code` for programs, the same in every language. Existing fields, paths and status values unchanged.
* **Programs:** `seal-api`, `portal-bau` and `seal-portal-veroeffentlichen` speak German and English (`SEAL_SPRACHE`, otherwise by the environment); additional English command names (`key generate`, `tenant add` …). New in `deploy/seal.env`: `SEAL_SPRACHE=de`.
* **nginx and Apache:** error pages in the language of the requested address.
* **Documentation** completely in English: `docs/en/`, `README.en.md`, `CHANGELOG.en.md`, `CONTRIBUTING.en.md`, `SECURITY.en.md`, `deploy/README.en.md`, `sicherheit/audits/README.en.md`; every document links to the other language. `ci/version.sh` also checks the English files.
* **Still only in German:** identifiers and comments in the code and in the configuration files, scripts under `ci/`, automatic security report.
* **Tests:** the same language lists in portal, API, nginx and Apache, every page linked to all languages, marking, documentation in both languages with valid links; API messages in all languages. All 309 pages HTML-checked and tested in the browser in light and dark with axe-core without a violation; error pages tried out with nginx 1.24 and Apache 2.4.58.
* `crates/seal-api/src/startseite.html` is gone; `seal-api` now generates the short page per language.

## [0.3.0] (18.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (plan approval 18.12.2026, 00:52: "Yes, please continue"; stage 1 from `docs/portal-plan.md`). What: portal stage 1 (static web pages in German and English), new program `portal-bau`, server configuration, tests, documentation.

* **New program `portal-bau`** (`crates/portal-bau`): builds the finished directory `portal/dist/` from `portal/` (page list `seiten.toml`, language files `texte/de.toml` and `en.toml`, long texts in Markdown under `inhalt/<sprache>/`, templates with minijinja). New language = new text file plus Markdown folder. Manufacturer details from `[workspace.metadata.hersteller]` (extended by title, VAT ID, business purpose, chamber, trade authority, service address `sealservice@ppc.at`).
* **Pages** per language: home page, apply for an account, login, support (these three "in preparation" with contact address until stage 2/3/5), CRA documents (SECURITY.md, CHANGELOG, NOTICE, LICENSE with size and SHA-256, links to SBOM and security report), legal classification (CRA, eIDAS, NISG 2026 according to plan 5.3), legal notice (section 5 ECG, section 25 MedienG), privacy notice (including: the public log remains when an account is deleted, only the assignment is removed), terms of use (businesses only, quota cumulative), accessibility statement, error pages 404/429/500/503; plus language selection under `/`, `/.well-known/security.txt` (RFC 9116, expires 180 days after the build), `robots.txt`.
* **Design:** only HTML and CSS, no JavaScript, no third-party servers, no cookies; colours from the logo, light and dark, logo with `<picture>`, favicon (penguin) as SVG.
* **Tests:** 9 Rust tests (same keys in all languages, no inline script/style, no third-party resources, one `h1`, skip link, `alt`, unique `id`, internal links, `security.txt`, checksums of the CRA documents, CSP the same in all entry points). New `portal/tests/pruefen.mjs` (Playwright, axe-core 4.14.1, html-validate 11.29.0): all 29 pages HTML-checked, in light and dark with the real CSP without a violation and without an axe violation of WCAG 2.2 A/AA, no horizontal scrolling at 320 px, keyboard (skip link). New CI job "Portal".
* **Server:** `/` and everything except `/v1`, `/log`, `/siegel`, `/schluessel` is now the portal from `/var/www/seals`. sedat: five routes, portal through **Seda** (new `deploy/seda/ppc-seal.toml`, site `ppcseal` on `127.0.0.1:8094`), own CSP without `unsafe-inline` through `response_headers`, HSTS with `includeSubDomains`, as of sedat 0.3.1. nginx: portal with headers from the new snippet `deploy/nginx/ppc-seal-portal.conf`, only GET/HEAD, own error pages, Markdown as text. Apache: the same, other methods with `405`. New `deploy/portal/seal-portal-veroeffentlichen` (swaps `/var/www/seals` in one step, reloads Seda). Tried out with a test certificate and a dummy for `seal-api`: nginx, Apache and the chain sedat 0.3.1 → Seda 0.2.11 (status, content types, all headers, 404, POST rejected, API with strict CSP unchanged; no CSP violation in the browser).
* `deploy/www/index.html` is gone; the short page for calling `seal-api` directly is now in `crates/seal-api/src/startseite.html`.
* Documentation: new `docs/portal.md`; `docs/installation.md` (building the portal in 7, portal in 9A/9B/9C with Seda, new section 10a, acceptance check, new version), `docs/neustart.md` (portal and Seda), `docs/fehlersuche.md` (five new cases), `docs/api.md`, `docs/architektur.md`, `deploy/README.md`, README, plan (stage 1 finished).

## [0.2.3] (18.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (decision 18.12.2026, 00:06: "please remove prices and billing"). What: documentation.

* PPC-Seal stays free of charge and not for profit: "prices, billing through PPCShop" removed from the status D5 in the README, `docs/api.md` (Open) and `docs/portal-plan.md` (5.3) brought in line.

## [0.2.2] (18.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (answers 18.12.2026, 00:00 to the open questions F1–F6 and the notes in plan 0.2.1; wish: logo as SVG). What: documentation (plan), logo.

* `docs/portal-plan.md` according to Wolfgang's decisions: quota cumulative (100 to start with, 10 per month without an upper limit, checked in `seal-api`, whole request or nothing), only developers acting professionally, application worldwide, proof of identity only if verifiable with authorities (EU VAT ID through VIES, commercial/company register, trade register, LEI, other authority with link; list of places to check in `portal/register.toml`), no photo, no copy of an identity document, domain/DNS/repository not evidence; mails through M-Con with sender `sealservice@ppc.at` (own client, HMAC v2, Idempotency-Key); Seda, sedat and M-Con already run on kmbhelp.
* New section 5.3 "Mandatory notices on CRA, eIDAS and NISG" with a draft text and notes where the wording has to be legally more cautious.
* New `portal/assets/ppc-logo.svg` and `ppc-logo-dunkel.svg` (traced from `Logo1.jpg` with potrace, lettering as paths), plus `ppc-logo.png` and `ppc-logo-dunkel.png` (1972 × 1022, transparent).

## [0.2.1] (17.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 17.12.2026, 23:24: anonymous entry page with application form, login only with passkey and MFA by e-mail, support page, account area, quota, CRA documents with seal; "plan and document everything neatly, then in stages"). What: documentation (plan, stage 0).

* New `docs/portal-plan.md`: goal, architecture (sedat outside with TLS, Seda for static pages, new program `seal-portal`, M-Con for mails, internal interfaces with secret keys), processes (application with personal check, login with passkey plus e-mail code, support and MFA reset, account area, quota, CRA documents with seal), languages and accessibility (WCAG 2.2 AA), security, legal obligations, open questions F1–F6, proposals V1–V7, seven stages 0.3.0 to 0.9.0, internal and external test concept.
* README: status D5 and link to the plan.

## [0.2.0] (11.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 11.12.2026, 00:47: "Please continue with the development", next step milestone D1). What: new program `seal-api`, documentation, server configuration, CI.

* **New program `seal-api`** (`crates/seal-api`, D1 first part), listens on `127.0.0.1:8092` by default:
  * `POST /v1/hashes` (1 to 1000 SHA-256 hashes, idempotent per tenant), `GET /v1/nachweis/{hash}` (`ppc-nachweis/1` with inclusion proof and signed checkpoint, `425` until the next checkpoint), `GET /v1/gesund`.
  * Authentication per tenant with HMAC-SHA256 (`PPC-Client`, `PPC-Zeit` ±120 s, `PPC-Nonce` single use, `PPC-Signatur`), rate limiting per tenant (10/s, peak 50).
  * Public: `/log/`, `/log/checkpoint`, `/log/{jahr}/checkpoint`, `/log/{jahr}/tile/…` (C2SP tlog-tiles, hash and entry tiles), `/schluessel/`, `/siegel/` (still empty), `/` (home page, also for sedat).
  * One log `seals.ppc.at/log/<jahr>` per calendar year (UTC); leaf = `SHA-256(0x00 ‖ mandant ‖ hash)` (this decides the open question from 0.1.0).
  * Checkpoints every `SEAL_TAKT` seconds (default 60), signed as a note according to C2SP signed-note with **Ed25519 and ML-DSA-65**. Transitional solution until the signing VM: key in `/etc/seal/signatur.key` (root only), to the service through systemd `LoadCredential`.
  * Storage in PostgreSQL (`seal-api` creates the tables itself; entries and checkpoints unchangeable by trigger). On start, all entries are checked against the last checkpoint.
  * Administration commands: `seal-api schluessel erzeugen|zeigen`, `seal-api mandant anlegen|liste|sperren|entsperren`, `seal-api kopf` (authentication headers for tests), `seal-api hilfe`.
* `seal-log`: new module `baum` (growing tree, proofs in `O(log² n)`, tiles as a section; checked bit-identical to `merkle` in `tests/baum.rs`), `kacheln::pfad_lesen`.
* New dependencies including axum, tokio, tokio-postgres, deadpool-postgres, ed25519-dalek 3 (curve25519-dalek 5.1, not affected by RUSTSEC-2026-0620), ml-dsa 0.1; `cargo deny check` green.
* CI: PostgreSQL 17 as a service, flow test from submission to the verified proof (`SEAL_TEST_DATENBANK`).
* `deploy/`: `seal.env` fixed (new `SEAL_TAKT`), `seal-api.service` with `LoadCredential=signatur:/etc/seal/signatur.key`, home page with links, notes "until D1" removed in nginx, Apache and sedat.
* Documentation: `docs/api.md` new (authentication, examples for PowerShell and Bash, all paths), `docs/installation.md` section 10 complete (program, signing key, service, first tenant, trial run) and 11/12 extended, `docs/neustart.md` and `docs/fehlersuche.md` without D1 reservations, new cases for `seal-api` and API errors; `docs/architektur.md`, `docs/log-format.md`, README brought in line.

## [0.1.14] (11.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (feedback 11.12.2026, 00:45: `cargo build` does not produce a `seal-api`, `sudo install target/release/seal-api …` fails; it was built as root). What: documentation.

* `docs/installation.md`: section 10 is called "only from D1, skip now" and begins with a warning; after building in section 7, it says explicitly that until D1 only `libseal_log.rlib` is created and no `seal-api`; building explicitly as `sealsadmin` without `sudo` (with `whoami`), also in sections 10 and 12.
* `docs/neustart.md`: `seal-api` section marked as "only from D1".
* `docs/fehlersuche.md`: missing `seal-api` until D1 explained as normal; new cases `Permission denied` in `target/` after a build as root (solution `chown -R sealsadmin:sealsadmin /opt/ppc-sealservice`) and `cannot stat 'target/release/seal-api'`.

## [0.1.13] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (rule 10.12.2026, 23:03: default port of ppc-sealservice from 8080 to 8092). What: server configuration and documentation.

* `seal-api` listens on **`127.0.0.1:8092`** by default instead of `127.0.0.1:8080`: `deploy/seal.env` (`SEAL_ADRESSE`), `deploy/nginx/seals.ppc.at` (upstream), `deploy/apache/seals.ppc.at.conf` (all `ProxyPass`), `deploy/sedat/sedat.toml` (upstream).
* Documentation adjusted: `docs/installation.md` (new note on the port under "Notation", tables, checking commands), `docs/fehlersuche.md`, `deploy/README.md`. There is no default value in the code yet because `seal-api` is only created with D1; it will then be 8092.

## [0.1.12] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 22:49: a suitable configuration for the service PPC-Seal for each of nginx, Apache and sedat). What: server configuration and documentation.

* `deploy/nginx/seals.ppc.at` complete: port 80 only ACME (webroot `/var/www/letsencrypt`) and `308` to HTTPS; port 443 with TLS 1.2/1.3, HTTP/2, Let's Encrypt certificate; `/v1/` to `seal-api` with keepalive and rate limiting (20/s per IP, peak 40, `429`); `/log/`, `/siegel/`, `/schluessel/` to `seal-api`; placeholder on `/`, otherwise `404`; 1 MiB, time limits; HSTS, `nosniff`, `no-referrer`, CSP; `X-Real-IP`/`X-Forwarded-For` set instead of appended; own log files.
* `deploy/apache/seals.ppc.at.conf` complete with the same structure (HTTP/2 through `mod_http2`; without rate limiting per IP, note in file and documentation).
* `deploy/sedat/sedat.toml` checked, unchanged (already complete since 0.1.7).
* nginx and Apache tested (Ubuntu 24.04 with nginx 1.24 and Apache 2.4.58, test certificate, dummy for `seal-api`): redirect, ACME path, API and log over HTTP/2, `404` for unknown paths, `429` with nginx.
* `docs/installation.md` 9A/9B: certificate first with `certbot certonly --standalone`, then the complete configuration, then `certbot reconfigure` to webroot with `reload` (renewal without interruption); `certbot --nginx`/`--apache` and `python3-certbot-*` are gone. Section 10: forwarding no longer has to be switched on. Section 12: switching existing servers.
* `docs/fehlersuche.md`: new cases (certificate missing on start, `http2` directive, `429` with nginx, HTTP/2 with Apache, checking renewal through webroot); `docs/neustart.md`, `deploy/README.md` brought in line.

## [0.1.11] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (error report 10.12.2026, 22:26: as `sealsadmin` in `/opt/ppc-sealservice`, bash reports `cargo: Kommando nicht gefunden`). What: documentation.

* Cause: `rustup` installs only for the logged-in user; the former user's Rust does not apply to `sealsadmin`, and without `source "$HOME/.cargo/env"` the running session does not know `cargo`.
* `docs/installation.md` section 7: explicitly as `sealsadmin` (check with `whoami`), `.cargo/env` permanently in `~/.bashrc`, check with `command -v cargo` and `cargo clippy --version`; section 12 (move to `sealsadmin`): set up Rust again.
* `docs/fehlersuche.md`: new cases `cargo: Kommando nicht gefunden` and "old Rust from Debian", checking commands `whoami` and `command -v cargo`.

## [0.1.10] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (rule 10.12.2026, 20:55: the installation directory always begins with `/opt`, so `/opt/ppc-sealservice`; programs always to `/usr/local/bin`). What: documentation and server configuration.

* Source code and build on the server in **`/opt/ppc-sealservice`** instead of `~/ppc-sealservice`, sedat in **`/opt/sedat`** instead of `~/sedat` (owner `sealsadmin` so that building works without `sudo`); all commands in `docs/installation.md`, `docs/neustart.md`, `docs/fehlersuche.md` adjusted.
* Programs without exception in **`/usr/local/bin`**: also the certbot hook `sedat-zertifikat` (formerly `/usr/local/sbin`); `deploy/README.md` and header of `deploy/sedat/sedat-zertifikat` adjusted.
* `docs/installation.md` section 12: new part "Moving to /opt" for servers set up before 0.1.10 (including the change of the certbot hook).

## [0.1.9] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 20:50: change the administration user in documentation and default configuration to `sealsadmin`). What: documentation and server configuration.

* The administration user is now firmly called **`sealsadmin`** instead of the placeholder `admin` in `docs/installation.md`, `docs/neustart.md` and `docs/fehlersuche.md` (SSH login, `sudo`, `AllowUsers`, Rust and source code in the home directory). The service user `seal` and the sedat user `sedat` stay.
* `deploy/ssh/10-ppc.conf` new: SSH hardening as a file, `AllowUsers sealsadmin`; linked in `deploy/README.md` and README.
* `docs/installation.md` section 12 new: install a new version (fetch, check, build, compare configuration with `diff`, do not overwrite certbot changes) and move an existing server to `sealsadmin` without locking yourself out.

## [0.1.8] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 18:33: change PPC-Siegel to PPC-Seal or ppc-seal everywhere, extend the README by all documents, especially the installation documents). What: name and documentation.

* Product name **PPC-Seal** instead of PPC-Siegel (and instead of the spelling PPC-Seals) in README, NOTICE, CONTRIBUTING, `funding.json`, `docs/architektur.md`, `seal-log` (crate description, module documentation), `deploy/` (placeholder page, `seal.env`, `seal-api.service`).
* Technical identifiers of this service in lower case as **ppc-seal**: format identifier `ppc-seal/1` (`docs/versionierung.md`), checkpoint extension `ppc-seal 1` in the test. None of this is in operation yet, so no transition rule is needed.
* Unchanged: the crate `ppc-siegel` from PPCShop (external name), the German word "Siegel" for the daily seal including the path `/siegel/`, and earlier CHANGELOG entries.
* README: short links "Setting up a server" at the very top; section Documentation restructured (installing and operating the server with an order, every configuration file under `deploy/`, structure, development/security, legal); now every document in the repository is linked, including `sicherheit/`, LICENSE, NOTICE and the current security report.

## [0.1.7] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 12:35: extend the documents by guides for Apache and sedat; 12:37: read the sedat repository, create a suitable config for the server and document it exactly like nginx and Apache). What: server configuration and documentation.

* `deploy/` new: configuration files for the server instead of text blocks in the documentation: `nginx/seals.ppc.at`, `apache/seals.ppc.at.conf`, `sedat/sedat.toml`, `sedat/sedat-zertifikat` (certbot hook), `sedat/override.conf` (systemd addition), `systemd/seal-api.service`, `seal.env`, `www/index.html`, overview in `deploy/README.md`.
* sedat configuration for sedat 0.2.17 (WPreier/sedat): TLS 443 with redirect from 80, giving up rights to `sedat`, admin socket under `/var/lib/sedat`, route `seals.ppc.at` to `seal-api` with health check `/v1/gesund`, PROXY protocol off, limits and bans, security headers, audit log. Checked with `sedat --validate` and a trial run (HTTPS over HTTP/2, redirect, `health`/`ready`/`selftest` OK, Landlock and seccomp active, certificate change by reload).
* `docs/installation.md`: section 9 "Entry point" with three variants (9A nginx, 9B Apache, 9C sedat) and comparison; sections 8, 10 and 11 use the files from `deploy/` and cover all three entry points.
* `docs/neustart.md`: reload and restart for nginx, Apache and sedat (including `restart_required`), updating sedat with a way back, check per entry point.
* `docs/fehlersuche.md`: logs of Apache and sedat (journal, `audit.jsonl`, `x-request-id`), separate sections with typical errors for nginx, Apache and sedat (admin socket, bans, rate limiting, memory limit, seccomp), certificate per entry point.
* README links `deploy/`.

## [0.1.6] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 12:27: complete installation document from Debian 13, one for the restart, one for troubleshooting). What: documentation.

* `docs/installation.md` new: from a fresh Debian 13 (base system only) to a running server: administration user and SSH key (steps on the Windows PC in PowerShell), SSH hardening, nftables, fail2ban, chrony, automatic security updates, Rust through rustup, building and testing, service user `seal`, PostgreSQL 17, configuration (draft), nginx with Let's Encrypt certificate, systemd unit `seal-api` with hardening (active from D1), acceptance check.
* `docs/neustart.md` new: when to restart what, individual services, whole server (also from the Windows PC), checklist afterwards.
* `docs/fehlersuche.md` new: quick check, logs, typical errors for SSH, nginx, certificate, `seal-api`, PostgreSQL, disk, clock, updates, building, server start; collecting diagnostics.
* README: section Documentation links the three guides.

## [0.1.5] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (decision 10.12.2026, 03:40: documentation and source from CC0 to Apache 2.0). What: licence.

* The documentation is now under Apache-2.0 like the code; `LICENSES/CC0-1.0.txt` removed. For the versions of the documentation published up to 0.1.4, CC0 continues to apply (a CC0 dedication cannot be withdrawn).
* Adjusted: `NOTICE`, README, `CONTRIBUTING.md`, `docs/versionierung.md`, `funding.json` (project PPC-Seals only `spdx:Apache-2.0`).
* `deny.toml` still allows CC0 for external dependencies.

## [0.1.4] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (rule 10.12.2026, 03:38: commands in PowerShell syntax for Windows). What: documentation.

* `docs/versionierung.md`: new section "Commands on Windows (PowerShell)" for tag, check and backup, one line per command instead of `&&`.
* README: commands as PowerShell, `ci/` scripts through `bash` from Git for Windows.

## [0.1.3] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (details 10.12.2026, 03:35: licence Apache 2.0, manufacturer with address and contact). What: licence and manufacturer details.

* `NOTICE` new (Apache-2.0 section 4): copyright, manufacturer with address, web, e-mail, telephone, licences.
* `Cargo.toml`: manufacturer as `[workspace.metadata.hersteller]` (one source for everything else), `authors` with e-mail, `homepage` https://www.ppc.at.
* SBOM: `ci/sbom_hersteller.py` enters the manufacturer in every CycloneDX file (`metadata.manufacture`, `supplier`, `component.supplier`/`publisher`).
* README (manufacturer, copyright, licence section), `SECURITY.md` (manufacturer under CRA Art. 13, reports to preier@ppc.at until security@ppc.at starts), `funding.json` (telephone).

## [0.1.2] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (request 10.12.2026, 02:07: check the project, extend documentation and versioning, directly in `main`, backup to Google Drive). What: versioning, release, SBOM, documentation.

* `ci/version.sh`: checks that Cargo.toml, Cargo.lock, topmost CHANGELOG entry (with date) and README carry the same version; with `--tag` also the tag. Runs in CI on every push.
* `ci/lieferkette.sh` and CI job "Lieferkette (SBOM)": SBOM according to CycloneDX 1.5 per crate with checksums. The script was already mentioned in the checklist (B-01) and in the security report but was missing.
* `.github/workflows/release.yml`: tag `vX.Y.Z` → checks, security report must be GREEN, SBOM, source archive, `SHA256SUMS`, GitHub release with CHANGELOG text.
* `docs/versionierung.md`: steps of a change one by one, working directly in `main`, tags per version, release, backup as a Git bundle (Google Drive `ppc-sealservice` and project files).
* `CONTRIBUTING.md` new; README extended by a section on versions/releases/backup and the new scripts; checklist B-01 and B-07 in `docs/sicherheitsaudit.md` brought in line.

## [0.1.1] (10.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (decision 10.12.2026, 01:26: only FLOSS/fund instead of NLnet). What: funding information.

* `funding.json` according to schema fundingjson.org v1.1.0 for FLOSS/fund: entity, projects PPC-Seals, PPCShop PQ-Journal and ShopTest simulators, need 45,000 € (600 h) and free amounts, channel SEPA (bank details only on request).
* `.well-known/funding-manifest-urls`: confirms that this manifest may speak for the repository.

## [0.1.0] (9.12.2026)

Who: Claude (Anthropic) on behalf of Wolfgang Preier (decision O-102, 9.12.2026, 23:31; repository and address `seals.ppc.at` 23:42). What: basic framework.

* Rust workspace, licence Apache-2.0 / CC0, `deny.toml`, Clippy rules.
* `seal-log`: Merkle tree according to RFC 9162 (checked with the test vectors of Certificate Transparency), inclusion and consistency proofs with verification (all proofs up to size 40 tested, forgeries are detected), tile paths and contents according to C2SP tlog-tiles, checkpoint text according to C2SP tlog-checkpoint.
* Documentation: architecture, API v1 (draft), log format, versioning, security audit.
* Security report under the CRA (`ci/sicherheitsbericht.sh`), weekly and after every merge, online on the branch `sicherheitsberichte`; CI for format, Clippy, tests, cargo deny.

[0.4.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.4.1...v0.4.2
[0.4.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.4.0...v0.4.1
[0.4.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.3...v0.3.0
[0.2.3]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.2...v0.2.3
[0.2.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.1...v0.2.2
[0.2.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.14...v0.2.0
[0.1.14]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.13...v0.1.14
[0.1.13]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.12...v0.1.13
[0.1.12]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.11...v0.1.12
[0.1.11]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.10...v0.1.11
[0.1.10]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.9...v0.1.10
[0.1.9]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.8...v0.1.9
[0.1.8]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.7...v0.1.8
[0.1.7]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.6...v0.1.7
[0.1.6]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.5...v0.1.6
[0.1.5]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.4...v0.1.5
[0.1.4]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.3...v0.1.4
[0.1.3]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.2...v0.1.3
[0.1.2]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.1...v0.1.2
[0.1.1]: https://github.com/WPreier/ppc-sealservice/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/WPreier/ppc-sealservice/releases/tag/v0.1.0
