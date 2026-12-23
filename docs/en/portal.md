# Portal: structure and operation

*Deutsch: [portal.md](../portal.md)*

As of 0.3.1 (23.12.2026), stage 1 of the [plan](portal-plan.md). The portal is the set of web pages under `https://seals.ppc.at/`: anonymous entry page, legal pages and CRA documents in 22 languages ([sprachen.md](sprachen.md)). Application, login and support exist as pages; the functions follow from stage 2 (0.4.0).

## Structure

```
portal/
├── seiten.toml            pages (path, template), error pages, CRA documents from the repository
├── texte/<sprache>.toml   all short texts, one file per language (22 languages)
├── inhalt/de/, inhalt/en/ long texts in Markdown (legal classification, legal notice, privacy,
│                          terms of use, accessibility)
├── vorlagen/              HTML templates (minijinja), security.txt, robots.txt
├── assets/                portal.css, logo (SVG light/dark, PNG), favicon.svg
├── tests/                 browser checks (Node.js, Playwright, axe-core, html-validate)
└── dist/                  result of portal-bau (not in the repository)
```

The program [`portal-bau`](../../crates/portal-bau) (Rust) builds `portal/dist/` from it:

| Path | Content |
|---|---|
| `/` | language selection (22 languages) |
| `/de/`, `/en/`, `/fr/` … | home page |
| `/<sprache>/anmeldung/`, `login/`, `support/` | pages "in preparation" with contact address (function from 0.4.0); `<sprache>` is the language code |
| `/<sprache>/cra/` | CRA documents with size and SHA-256; the files themselves under `/cra/` |
| `/<sprache>/einordnung/`, `impressum/`, `datenschutz/`, `nutzungsbedingungen/`, `barrierefreiheit/` | legal pages (classification, legal notice, privacy, terms of use, accessibility); text in German and English, in the other languages the English text with a notice |
| `/<sprache>/fehler/404.html` etc. | error pages for nginx and Apache |
| `/.well-known/security.txt` | contact for security reports according to RFC 9116, expires 180 days after the build |
| `/assets/` | CSS, logo, favicon |

The manufacturer details in the legal notice and in the footer come from `[workspace.metadata.hersteller]` in [Cargo.toml](../../Cargo.toml), the only source for them (since 0.3.0 with title, VAT ID, business purpose, chamber, authority and the service address `sealservice@ppc.at`).

## Principles

* **Only HTML and CSS**, no JavaScript in stage 1. No inline script, no inline style, no third-party servers (no fonts, no CDNs, no tracking), no cookies.
* **Accessible** according to WCAG 2.2 AA: skip link, landmarks, one `h1` per page, visible focus, contrast in light and dark, keyboard operation, no horizontal scrolling at a width of 320 px.
* **Multilingual:** Every page exists in every language under the same path, with `hreflang` links and a fold-out language selection (`<details>`, without JavaScript). Machine-translated versions are marked in the footer.
* Raw HTML in the Markdown texts is output as text so that nothing gets into the pages past the CSP.

## Building and checking (Windows, PowerShell)

In the root directory of the repository:

```powershell
cargo run -p portal-bau
cargo test -p portal-bau
```

`portal-bau` reports `323 Dateien nach portal/dist geschrieben.` (323 files written). The pages can be viewed without a server, but the links begin with `/`; a small local server works better, for example with Python: `python -m http.server 8000 --directory portal/dist`, then `http://localhost:8000/de/`.

The Rust tests check: the same keys in all language files, all Markdown texts in German and English, every page linked to all languages, marking of machine translations, language list in nginx and Apache, every document in German and English with valid links, no `<script>`, no inline style, no event attribute, no third-party resources, exactly one `h1`, `lang`, skip link and its target, `alt` and size of images, unique `id`, all internal links reachable, `security.txt` according to RFC 9116, SHA-256 of the CRA documents on the page, and that the CSP is word for word the same in sedat, nginx and Apache.

Browser checks (Node.js 22; run `npm ci` and fetch the browser once):

```powershell
cd portal\tests
npm ci
npx playwright install chromium
node pruefen.mjs ..\dist
```

All pages are checked: HTML with html-validate (rules `recommended` and `a11y`), in the browser with the same CSP as with sedat (no violation, no console errors), axe-core against WCAG 2.0, 2.1 and 2.2 A/AA and best practices in light and dark mode, horizontal scrolling at 320 px (also with the language selection open), first Tab step to "Skip to content" and the jump to `#inhalt`. Both run in CI on every push (job "Portal").

## Changing texts, new language

* **Change a text:** in `portal/texte/<sprache>.toml` (always in all languages) or `portal/inhalt/<sprache>/<seite>.md` (German and English). Then `cargo test -p portal-bau`.
* **New page:** entry in `portal/seiten.toml`, texts under `[seiten.<id>]` in every language file, with `inhalt = true` a Markdown file in German and English.
* **New language, reviewing and releasing a translation:** see [sprachen.md](sprachen.md).

## Delivery

The portal is built on the server as `sealsadmin` in `/opt/ppc-sealservice` and published with [`seal-portal-veroeffentlichen`](../../deploy/portal/seal-portal-veroeffentlichen) to `/var/www/seals` (see [installation.md](installation.md), section 10a). The script swaps the directory in one step, keeps the previous version as `/var/www/seals.alt` and reloads Seda.

| Entry point | Who serves `/var/www/seals` | Configuration |
|---|---|---|
| sedat (kmbhelp) | Seda, site `ppcseal` on `127.0.0.1:8094`, everything in RAM | [`deploy/seda/ppc-seal.toml`](../../deploy/seda/ppc-seal.toml), routes in [`deploy/sedat/sedat.toml`](../../deploy/sedat/sedat.toml) |
| nginx | nginx directly | [`deploy/nginx/seals.ppc.at`](../../deploy/nginx/seals.ppc.at), headers in [`deploy/nginx/ppc-seal-portal.conf`](../../deploy/nginx/ppc-seal-portal.conf) |
| Apache | Apache directly | [`deploy/apache/seals.ppc.at.conf`](../../deploy/apache/seals.ppc.at.conf) |

**Security headers** for the pages (the same in all three entry points; a test watches over this):

| Header | Value |
|---|---|
| `Content-Security-Policy` | `default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; form-action 'self'; manifest-src 'self'; frame-ancestors 'none'; base-uri 'none'` |
| `Strict-Transport-Security` | `max-age=31536000; includeSubDomains` |
| `X-Content-Type-Options` | `nosniff` |
| `Referrer-Policy` | `no-referrer` |
| `Cross-Origin-Opener-Policy`, `Cross-Origin-Resource-Policy` | `same-origin` |
| `Cache-Control` | `no-cache` (the browser asks whether anything has changed) |

`script-src 'self'` and `connect-src 'self'` are already prepared for stage 3 (passkey); today there is no script. API and log keep their stricter CSP `default-src 'none'`.

## Known limits (stage 1)

* For unknown paths, Seda and sedat show their own 404 page, not the portal's (nginx and Apache show the portal's).
* All language versions except German are machine-translated; German is binding (stated in the footer and on the legal texts).
* The legal texts are drafts according to [portal-plan.md](portal-plan.md), section 5; have them proofread before the public launch.
* The accessibility statement says "partially compliant" until a check with a screen reader (e.g. NVDA) has been done (stage 7).
* The CRA documents do not yet carry a seal by PPC-Seal (stage 6); until then the SHA-256 value is on the page.
