# Plan: public portal for PPC-Seal

*Deutsch: [portal-plan.md](../portal-plan.md)*

As of 18.12.2026 (version 0.2.3, after Wolfgang's answers of 18.12.2026, 00:00). Request by Wolfgang Preier of 17.12.2026, 23:24 Vienna time. This plan is the basis for all stages; each stage is built only after the plan has been approved. Changes to the plan go into this document with a version and a CHANGELOG entry.

## 1. Goal

Under `https://seals.ppc.at/` a plain, professional portal is created (German and English, further languages since 0.3.1, see [sprachen.md](sprachen.md)) with:

1. **Entry page (anonymous):** what PPC-Seal is, free of charge, application form, login button, link to support, download of the CRA documents with seal.
2. **Application form** for software developers acting professionally (companies and sole traders), **worldwide**. Private individuals are excluded because they have no CRA obligations. Wolfgang Preier checks every request personally; an account is created only after approval.
3. **Login only with passkey plus code by e-mail**, without a password.
4. **Support page** with a request for technical support or MFA reset (passkey lost).
5. **Account area:** list of all sealed documents with all data and proof download, quota, API access, permanently deleting the account.
6. **Quota:** 100 seals to start with, plus 10 seals per month, **cumulative** (if you seal nothing for a long time, you save up). The quota is only meant to prevent nonsense from being stored (section 3.6).
7. **CRA documents of PPC-Seal itself**, downloadable anonymously by everyone, each with its own seal (proof).

Principles: as much static HTML and CSS as possible, JavaScript only where necessary (passkey, hash in the browser, proof of work against bots), accessible according to WCAG 2.2 AA, all security functions, no third-party servers (no CDNs, no external fonts, no tracking).

## 2. Architecture

```
Internet ──HTTPS──▶ sedat (TLS with public certificate, rate limiting, security headers)
                      ├── /                    → Seda 127.0.0.1:9080   (static pages, in RAM)
                      ├── /de/ /en/ /assets/   → Seda
                      ├── /cra/                → Seda (documents + proofs)
                      ├── /portal/api/         → seal-portal 127.0.0.1:8093 (new)
                      └── /v1/ /log/ /schluessel/ /siegel/ → seal-api 127.0.0.1:8092 (exists)

seal-portal ──HMAC v2──▶ M-Con 127.0.0.1:8687 (POST /v1/messages; delivery, SPF/DKIM and queue are up to M-Con)
seal-portal ──SQL (own role)──▶ PostgreSQL (schema portal; reads entries of seal-api read-only)
seal-api    ──SQL──▶ PostgreSQL (checks the quota on submission)
```

* **TLS only outside:** The public certificate is held exclusively by sedat. Internally all services run only on `127.0.0.1`; every internal interface is secured with secret keys: seal-api (HMAC per tenant, exists), M-Con (HMAC v2, `key_id` `seal-portal`), PostgreSQL (own role per service with password from a file, socket instead of TCP). Secrets are under `/etc/seal/` (root, 0600) and reach the services through systemd `LoadCredential`, never through environment variables or the repository.
* **seal-portal** becomes a separate program (new crate `crates/seal-portal`, Rust, axum like seal-api). Reason: the public form is the largest attack surface and must not touch the log writer `seal-api`. Own system user `portal`, own DB role with minimal rights.
* **Seda** serves all pages from RAM; they are generated from templates and language files during the build (section 4). Seda accepts only `GET`/`HEAD`; forms go by `POST` to `/portal/api/…`, the response is a redirect (303) to a static confirmation or error page. This way application and support also work without JavaScript.
* **Home page so far:** `seal-api` serves `/` itself. With stage 1, Seda takes over `/`; seal-api keeps only `/v1/`, `/log/`, `/schluessel/`, `/siegel/`. nginx and Apache get the same split (static directory instead of Seda).

## 3. Processes

### 3.1 Application (new customer)

1. Fill in the form (fields see 3.2), confirm terms of use and privacy notice, proof of work (ALTCHA, self-hosted as with PPCWeb; without JavaScript a waiting time plus rate limiting instead), invisible honeypot field.
2. `seal-portal` stores the request in the state `unbestaetigt` (unconfirmed) and sends a confirmation link through M-Con to the given e-mail address (valid for 24 h, double opt-in). The response page always says the same, no matter whether the address is already known (no spying out of addresses).
3. After the click: state `zu_pruefen` (to be checked), mail to Wolfgang (only brief information and request number, no complete data in the mail).
4. Wolfgang checks on the server with `seal-portal anfrage liste|zeigen|annehmen|ablehnen|rueckfrage` (list, show, accept, reject, query; administration deliberately only via SSH, no admin web interface on the internet). The basis for the check is exclusively the evidence from 3.2 that can be verified with authorities; for each item of evidence `seal-portal` shows the link to the official entry and checks EU VAT numbers automatically through VIES on command.
5. On acceptance: account and tenant (as with `seal-api mandant anlegen`) are created, 100 starting seals, invitation link by mail (single use, 72 h). On rejection: mail with a short reason; data is deleted after the period in section 5.2.

### 3.2 Details in the form and proof of identity

Mandatory is only what is necessary for identification and evidence (data minimisation, Art. 5 and 25 GDPR). Rule by Wolfgang (18.12.2026): **no photo, no copy of an identity document**. Only what can be **publicly verified with an authority or a body supervised by an authority** counts as evidence. Domain, DNS record, website, repository, GitHub or Facebook account are **not** evidence (they may be given as additional information but do not count).

**Master data**

| Field | Mandatory |
|---|---|
| Type: company (legal person, partnership) or sole trader (natural person with registered professional activity) | yes |
| Name of the company as registered, or first and last name as registered | yes |
| Legal form (for companies) | yes |
| Registered office or business address as registered (street, postcode, town, country) | yes |
| Contact person (name, function) | for companies yes |
| E-mail for the account | yes |
| Telephone | yes (for queries and MFA reset) |
| Software/product to be sealed, and purpose (CRA documentation, SBOM, release artefacts) | yes |
| Website, repository (additional information only, not evidence) | no |
| Preferred language (de/en) | yes |
| Confirmation: details true, terms of use and privacy notice read, activity is professional | yes |

**Evidence (at least one item, several possible)**

Each item of evidence consists of: type, country, issuing authority or register (choice from a list with a link, or "other body" with name and link), number, link to the public entry (if the register has direct links). The name in the evidence must exactly match the name in the form.

| Type | Examples of official places to check (the list is maintained in `portal/register.toml`) |
|---|---|
| VAT identification number (EU) | VIES of the European Commission (checks validity and mostly name and address) |
| Entry in the commercial/company register | AT Firmenbuch (through justiz.gv.at), DE Handelsregister, EU-wide BRIS through the European e-Justice Portal, CH Zefix/UID register, UK Companies House, US business entity search of the respective Secretary of State, others per country |
| Entry in the trade register (sole traders) | AT GISA, corresponding registers of other countries as far as they are public |
| Legal Entity Identifier (LEI, ISO 17442) | GLEIF search; worldwide, issued by accredited bodies under the supervision of the Regulatory Oversight Committee, also available to sole traders. Recommended way for countries without a publicly searchable register |
| Other evidence that can be verified with an authority | Name of the authority and link to the official way of checking; Wolfgang decides case by case |

The list of places to check appears in the form as a choice per country with a direct link to the official search so that applicants see what is meant. It grows over time; new countries are an entry in `portal/register.toml`. The application cannot be sent without evidence.

### 3.3 Login (passkey plus e-mail code)

* **First access** through the invitation link: create a passkey (WebAuthn, `userVerification=required`, `residentKey=required`), then confirmation with a 6-digit code by e-mail. Recommendation in the account: register a second passkey (second device or security key) so that a lost device does not need support right away.
* **Every login:** button "Log in" → passkey (without user name, "discoverable credential") → code by e-mail (6 digits, valid for 10 minutes, at most 5 attempts, then blocked for 15 minutes) → session.
* **Session:** cookie `__Host-ppcseal` (`Secure`, `HttpOnly`, `SameSite=Strict`, `Path=/`), only a random identifier, content on the server; 30 minutes idle, at most 12 hours. Additionally a CSRF token in every form and a check of `Origin`. This cookie is technically necessary, hence no cookie banner (section 165(3) TKG 2021).
* **Sensitive actions** (delete account, new API key, remove passkey) require a fresh passkey confirmation.
* WebAuthn needs JavaScript; the page explains this in a `<noscript>` notice.

### 3.4 Support and MFA reset

* Form with a choice of **"Technical support"** or **"MFA reset (passkey lost)"**, account number or e-mail, description. Confirmation of the e-mail as in 3.1; forwarding to Wolfgang through M-Con, acknowledgement to the customer with a case number.
* **MFA reset** only after a personal check by Wolfgang (call back to the registered telephone number, answer from the registered address, renewed comparison with the official evidence from 3.2). Then `seal-portal konto mfa-reset <konto>`: all passkeys blocked, all sessions ended, new invitation link. The customer additionally gets an information mail to the old address (protection against takeover).

### 3.5 Account area

* **Sealed documents:** table with hash (SHA-256), reference (name given by the customer), log year and index, time of inclusion, checkpoint, daily seal (as soon as D1 second part is finished), status, download of the proof (`ppc-nachweis/1`, JSON). Filter by period, export as CSV and JSON. Page by page, usable without JavaScript.
* **Seal a new document** directly in the browser: choose a file, the hash is computed locally with WebCrypto, **the file does not leave the computer**; only the hash goes to the service. (Proposal, see V3.)
* **API access:** tenant ID, generate a new HMAC key (shown only once), link to `docs/api.md`.
* **Quota:** current balance, used so far, next credit.
* **Permanently delete the account:** confirmation with passkey and entering the company name; then account data, passkeys, sessions, requests and support cases are deleted, tenant blocked. **Entries in the transparency log remain** (hashes are unchangeable and verifiable by third parties); only the connection to the deleted account is removed. This is clearly stated beforehand on the page and in the privacy notice. Final mail to the customer.

### 3.6 Quota (decision by Wolfgang, 18.12.2026)

* Every hash newly entered in the log is one **seal**. Hashes that already exist do not count.
* **Balance:** 100 on approval of the account, plus **10 on the first of every month**, saved up without an upper limit (cumulative). Example: if you seal nothing for 5 years, you then have 100 + 5 × 12 × 10 = 700 seals available. The purpose is only to prevent nonsense in the log.
* Implementation without a timer: balance = 100 + 10 × (number of firsts of the month since approval) + special credits − used seals; computed on submission.
* It is checked in `seal-api` on `POST /v1/hashes` in the same database transaction as the entry; if the balance is not enough for all new hashes of the request, **none** is entered and the API answers `429` with the error code `kontingent_erschoepft` (quota exhausted) and the current balance (described in `docs/api.md`). The account area uses the same way.
* Wolfgang sets special credits with `seal-portal konto gutschrift <konto> <anzahl> <grund>` (account, number, reason); they are logged.

### 3.7 CRA documents with seal

* Area `/cra/` on the entry page, anonymous, without login: EU declaration of conformity, information and instructions for users (CRA Annex II), support period, vulnerability disclosure policy (SECURITY.md), SBOM (CycloneDX) per version, security report per version, `SHA256SUMS`, release notes.
* Every document is sealed with PPC-Seal itself (own tenant `ppc-seal-selbst`, without quota); next to every file is the proof `<datei>.nachweis.json`. The page explains in two sentences how to check the proof with `seal-verify` (as soon as D2 is finished; until then with `curl` and the public log).
* The files are produced by the release pipeline (`release.yml`); sealing is done by a command on the server (`seal-portal cra versiegeln <release>`) because CI has no access to the server.
* Additionally `/.well-known/security.txt` (RFC 9116) with contact, expiry date and link to the policy.

## 4. Pages, languages, design

* **Structure:** `/` does not redirect automatically based on `Accept-Language` but shows a slim language selection with English as the fallback (static, no logic needed); pages under `/de/…` and `/en/…`, the same paths in every language, `hreflang` links, language switcher on every page.
* **Pages per language:** home, application, application confirmation, login, account (documents, API, quota, deletion), support, CRA documents, legal notice, privacy, terms of use, accessibility, error pages (404, 429, 500).
* **Multilingualism prepared:** templates in `portal/vorlagen/`, texts per language in `portal/texte/de.toml` and `en.toml`; a small build program (`seal-portal bauen` or its own crate) generates the finished directory `portal/dist/`. A new language is a new text file. A test checks that every language has every key. Texts of the server (e-mails, error messages) are in the same files.
* **Design:** logo as SVG (`portal/assets/ppc-logo.svg`, traced from `Logo1.jpg` in Google Drive `ppc-sealservice/images`), colours from the logo: black, white, yellow `#FFBE00` (for accents, not for text on white because the contrast is not enough). System fonts, no font download. One CSS file, light and dark by `prefers-color-scheme`, mobile first.
* **Accessibility (WCAG 2.2 AA, EN 301 549):** semantic HTML, skip link "Skip to content", visible focus, all fields with `<label>`, error messages at the field and collected at the top with `aria-describedby`, `autocomplete` attributes, contrast at least 4.5:1, operation with the keyboard only, zoom up to 400 %, `prefers-reduced-motion`, alternative text for the logo, no time limits without notice, proof of work without picture puzzles. Accessibility statement as its own page.

## 5. Security and law

### 5.1 Security

* Headers from sedat for all responses: `Content-Security-Policy` without `unsafe-inline` (`default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; form-action 'self'; connect-src 'self'; worker-src 'self' blob:; frame-ancestors 'none'; base-uri 'none'`), `Strict-Transport-Security` with `includeSubDomains; preload`, `X-Content-Type-Options`, `Referrer-Policy: no-referrer`, `Permissions-Policy` (as before), `Cross-Origin-Opener-Policy: same-origin`, `Cross-Origin-Resource-Policy: same-origin`. No inline script, no inline style.
* Double rate limiting: sedat per IP, `seal-portal` per IP and per e-mail address (application, login code, support).
* Inputs: length limits, normalisation (Unicode NFC), rejecting control characters, output only escaped; e-mails from fixed templates, no customer texts in the subject.
* Database: e-mail codes and invitation tokens stored only as a hash, of passkeys only the public key; backups encrypted.
* Log of security-relevant events (login, failed codes, MFA reset, deletion) without contents, 90 days.
* Dependencies through `cargo deny`, security report and SBOM as before; `seal-portal` is added to `ci/sicherheitsbericht.sh` and the SBOM.

### 5.2 Legal obligations (Austria, EU)

Not legal advice; before the public launch, someone qualified to give legal advice should proofread the texts.

| Topic | Basis | Implementation |
|---|---|---|
| Legal notice | section 5 ECG, section 25 MedienG, section 14 UGB (if in the company register) | separate page, data from `[workspace.metadata.hersteller]` |
| Privacy notice | Art. 13 GDPR | purpose, legal basis (Art. 6(1)(b) for the account, (f) for security logs), storage period, rights, complaint to the data protection authority |
| Record of processing activities, TOM | Art. 30, 32 GDPR | `docs/datenschutz-intern.md` (does not have to be public, but in the repo) |
| Storage periods | Art. 5(1)(e) GDPR | unconfirmed requests 7 days, rejected ones 6 months, security logs 90 days, account data until deletion |
| Deletion vs. log | Art. 17 GDPR | the log contains only hashes and a random tenant ID; after deletion it can no longer be assigned to any person. Disclose clearly. |
| Cookies | section 165(3) TKG 2021 | only a technically necessary session cookie, no banner |
| Terms of use | ABGB, KSchG | also for a free service: description of the service, no promise of availability, liability, termination, quota, applicable law |
| Accessibility | BaFG (since 28.6.2025), WCAG 2.2 AA | micro-enterprises are exempt for services; observed and declared nevertheless |
| CRA | Regulation (EU) 2024/2847 | reporting obligations apply since 11.9.2026, everything else from 11.12.2027; documents under `/cra/`, `security.txt` |
| The term "seal" | eIDAS (Reg. 910/2014 as amended by 2024/1183), UWG | mandatory notice on the pages, see 5.3 |
| NIS2 | NISG 2026 | assessment with reasons on the pages, see 5.3 |
| Consumers | KSchG, VGG | only businesses acting professionally (decision 18.12.2026); confirmation in the form, terms of use exclude consumers |

### 5.3 Mandatory notices on CRA, eIDAS and NISG

Rule by Wolfgang (18.12.2026): It must be expressly pointed out that PPC-Seal is made according to the provisions of the CRA but, under eIDAS and UWG, does not constitute a qualified electronic seal, and that PPC-Seal, as a free open-source service not for profit, does not fall under the NISG 2026.

Draft text (home page short, terms of use and a separate page "Legal classification" in detail):

> **What PPC-Seal is:** PPC-Seal is a free service not for profit, operated with open-source software on an open-source platform, for all software developers who have to keep their documents provably unchanged under the Cyber Resilience Act (Regulation (EU) 2024/2847), such as SBOM, technical documentation, declaration of conformity or security reports. The service itself was developed and documented following the requirements of the CRA. Every seal can be verified independently without PPC.
>
> **What PPC-Seal is not:** PPC-Seal is not a trust service provider within the meaning of the eIDAS Regulation (EU) 910/2014. A seal by PPC-Seal is **not a qualified electronic seal** and not a qualified electronic time stamp; it does not have the legal effects under Art. 35(2) and Art. 41(2) eIDAS.
>
> **NISG 2026:** In our assessment, PPC-Seal is not subject to the NISG 2026: the service is not provided for remuneration and is therefore not a trust service within the meaning of Art. 3(16) eIDAS ("normally provided for remuneration"), and as a micro-enterprise the operator does not reach the size thresholds of the other sectors covered.

Notes on the wording (why it deviates from the wording of the rule):

* **"seal service valid under the CRA"** is not in the text in this form: the CRA knows neither seal services nor an approval or "validity" of such services. Such a statement could itself count as misleading under section 2 UWG. Safe and still clear is: "developed and documented following the requirements of the CRA" and "helps with the obligations of the CRA".
* **"is not subject to the NISG"** is a legal conclusion; "free of charge" and "open source" alone do not exempt. What carries it is the reasoning above (no remuneration, hence no trust service under eIDAS; micro-enterprise). Hence "in our assessment" with reasons. The reasoning depends on the service being free of charge: PPC-Seal stays free (decision by Wolfgang 18.12.2026: prices and billing removed). Should this ever change, the assessment has to be made again.
* **CRA for PPC-Seal itself:** Free open-source software that is not made available in the course of a commercial activity does not fall under the CRA (recitals 18 and 19). The CRA documents of PPC-Seal must therefore be described as made **voluntarily following the requirements of the CRA**, not as fulfilling an obligation.
* Not legal advice; before the public launch, someone qualified to give legal advice should proofread the texts.

## 6. Decisions (Wolfgang, 18.12.2026)

* **F1 Quota:** cumulative, 100 to start with and 10 per month (3.6).
* **F2 E-mail:** sender and reply address `sealservice@ppc.at`. M-Con takes care of delivery, SPF, DKIM and DMARC. Integration according to `docs/API.md` of M-Con: `POST /v1/messages` with HMAC v2 (`X-MCon-Key`, `X-MCon-Timestamp`, `X-MCon-Nonce`, `X-MCon-Signature`) and `Idempotency-Key` (= event ID in `seal-portal` so that nothing is sent twice); own client `seal-portal` in M-Con with `allowed_from: [sealservice@ppc.at]` and its own secret (≥ 32 bytes) in `/etc/seal/mcon.secret`; `reply_to` `sealservice@ppc.at`; status through `GET /v1/messages/{id}`.
* **F3 Customers:** only developers acting professionally; not private individuals.
* **F4 Countries:** worldwide; hence evidence that is valid internationally and can be verified with authorities (3.2).
* **F5 Logo:** traced as a vector from `Logo1.jpg`: `portal/assets/ppc-logo.svg` (light), `ppc-logo-dunkel.svg` (dark mode, white lettering, white outline around the penguin), plus PNG with a transparent background (1972 × 1022). Included with `<picture>` and `prefers-color-scheme`, without inline style.
* **F6 Server:** Seda, sedat and M-Con already run on kmbhelp. PPC-Seal gets its own site on its own port in Seda, its own host entry `seals.ppc.at` in sedat and its own client in M-Con.

## 7. Proposals

* **V1** Always say "seal by PPC-Seal" in the text, never "electronic seal" alone; link the mandatory notice from 5.3 in the footer of every page.
* **V2** Have the assessment on NISG and eIDAS from 5.3 proofread once before the launch and check it again whenever the price model changes.
* **V3** "Seal in the browser" (hash locally with WebCrypto) lowers the barrier to entry considerably and stays sparing with data.
* **V4** Recommend two passkeys per account so that MFA resets become rare.
* **V5** Admin only by SSH command, no admin web interface: smallest attack surface.
* **V6** Status page (D4) later under `/status/` as a static page rewritten by a timer.
* **V7** Mails without tracking links, plain text plus simple HTML, texts in both languages from the language files.

## 8. Stages

Each stage is a verifiable step: own version, CHANGELOG, commit directly to `main`, tag (pushed by Wolfgang), backup as a Git bundle in Google Drive `ppc-sealservice` and in `sicherung/`. A stage begins only when the previous one has been accepted.

| Stage | Version | Content | Acceptance |
|---|---|---|---|
| 0 | 0.2.1, 0.2.2 | This plan; 0.2.2 with Wolfgang's decisions and the logo as SVG | Wolfgang approves the plan |
| 1 ✓ | 0.3.0 | **Finished 18.12.2026** ([portal.md](portal.md)). Static pages DE/EN: home, legal notice, privacy, terms of use, legal classification (5.3), accessibility, error pages, CRA area (still without seal); build program for templates and texts; Seda site, sedat routes, security headers; nginx/Apache brought in line | Pages in the browser, all tests green |
| 2 | 0.4.0 | `seal-portal` skeleton, database schema, application form with ALTCHA, double opt-in through M-Con, checking commands for Wolfgang | Trial application up to approval |
| 3 | 0.5.0 | Invitation, create passkey, login with passkey plus e-mail code, sessions | Login with two devices |
| 4 | 0.6.0 | Account area: document list, proof download, export, API key, quota in `seal-api`, sealing in the browser, delete account | Flow from application to deletion |
| 5 | 0.7.0 | Support page, MFA reset process | Reset on a test account |
| 6 | 0.8.0 | Seal CRA documents (tenant `ppc-seal-selbst`), proofs next to the files, `security.txt` | Proof of a document checked from outside |
| 7 | 0.9.0 | Going live on kmbhelp: installation documentation, restart, troubleshooting, external checks (section 9.2), fixing the findings | All external checks passed |

## 9. Tests

### 9.1 Internal (in CI on every push)

* Rust: unit tests, flow tests with PostgreSQL (as before), `cargo fmt`, `cargo clippy -D warnings`, `cargo deny`.
* Build program: every language has every text key; generated HTML valid (HTML checker `vnu`), no dead internal links, no inline script or style (check against the CSP).
* Accessibility automatically with axe-core through Playwright (Chromium) on every page in both languages, plus keyboard test of the forms.
* End to end with Playwright: application including confirmation mail (M-Con in test mode or a dummy), approval by command, passkey with a virtual WebAuthn device, e-mail code, seal a document, load the proof, quota exhausted, support, MFA reset, delete account.
* Security: tests for CSRF, session expiry, rate limiting, wrong codes, reuse of tokens, form fields with control characters and overlong inputs.

### 9.2 External (before the release, results in `docs/pruefberichte/`)

* TLS: SSL Labs (goal A+), `testssl.sh`.
* Headers: Mozilla HTTP Observatory (goal A+), securityheaders.com.
* HTML/CSS: W3C Validator.
* Accessibility: WAVE, manual check with a screen reader (NVDA on Windows) and keyboard only.
* Mail: mail-tester.com (SPF, DKIM, DMARC).
* Attack test with OWASP ZAP (baseline scan) against the portal.
* Manual acceptance by Wolfgang per stage following a checklist in `docs/portal-abnahme.md`.

## 10. Documentation that grows along

`docs/portal-plan.md` (this plan), `docs/portal.md` (structure and operation), `docs/api.md` (quota errors), `docs/installation.md`, `docs/neustart.md`, `docs/fehlersuche.md` (seal-portal, Seda, M-Con), `docs/datenschutz-intern.md`, `docs/portal-abnahme.md`, `deploy/` (Seda site, sedat routes, `seal-portal.service`, M-Con client), README with links to everything new.
