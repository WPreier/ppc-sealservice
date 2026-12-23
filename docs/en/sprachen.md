# Languages

*Deutsch: [sprachen.md](../sprachen.md)*

As of 0.4.0 (23.12.2026). PPC-Seal talks to users in 22 languages. German is the original and binding in legal matters, English is translated completely (web pages, programs, documentation), all other languages are in place for the user interfaces.

## Which languages

Rule by Wolfgang Preier (23.12.2026): all living languages in the EU with more than 1 million native speakers, without Greek and Bulgarian; German and English stay.

| Code | Language | Native speakers in Europe (millions, rounded) |
|---|---|---|
| `de` | German | 85 |
| `en` | English | 67 |
| `fr` | French | 67 |
| `it` | Italian | 58 |
| `es` | Spanish | 40 |
| `pl` | Polish | 38 |
| `ro` | Romanian | 24 |
| `nl` | Dutch | 22 |
| `pt` | Portuguese | 11 |
| `hu` | Hungarian | 11 |
| `cs` | Czech | 10.6 |
| `sv` | Swedish | 10 |
| `ca` | Catalan | 10 (regional language; the source probably also counts second-language speakers) |
| `hr` | Croatian | 5.6 |
| `da` | Danish | 5.5 |
| `fi` | Finnish | 5.4 |
| `sk` | Slovak | 5.2 |
| `lt` | Lithuanian | 3 |
| `gl` | Galician | 2.4 (regional language, **borderline case**, see below) |
| `sl` | Slovenian | 2.1 |
| `lv` | Latvian | 1.5 to 1.75 |
| `et` | Estonian | 1.1 to 1.2 (**borderline case**, see below) |

Source of the figures: [Wikipedia, List of languages by number of speakers in Europe](https://en.wikipedia.org/wiki/List_of_languages_by_number_of_speakers_in_Europe), individual articles on [Latvian](https://en.wikipedia.org/wiki/Latvian_language), [Estonian](https://en.wikipedia.org/wiki/Estonian_language) and [Galician](https://en.wikipedia.org/wiki/Galician_language), retrieved on 23.12.2026.

**Borderline cases, included:**

* **Estonian:** around 1.1 to 1.2 million native speakers worldwide, of whom around 922,000 in Estonia.
* **Galician:** The sources contradict each other. 2.4 million people have a command of the language; as a native language, a more recent figure (2024) gives only around 700,000. Included in case of doubt.

**Not included:**

* Greek and Bulgarian (rule).
* Official languages below 1 million native speakers: Maltese (around 0.5 million) and Irish (around 1.9 million can speak it according to the census, only a small part as a native language). Regional languages below 1 million, e.g. Basque (around 0.75 million).
* Regional varieties that some counts list as separate languages with more than 1 million speakers, e.g. Neapolitan, Sicilian, Venetian, Lombard, Piedmontese, Sardinian, Bavarian, Low German, Limburgish: their speakers also read the standard language of their country, and there is mostly no uniform written language for software.
* Languages spoken in the EU mainly through immigration (e.g. Turkish, Russian, Arabic, Ukrainian), and Romani (no uniform written language).

## What exists in which language

| Part | German | English | 20 further languages |
|---|---|---|---|
| Portal: home page, apply for an account, login, support, CRA documents, error pages | yes | yes | yes |
| Portal: legal texts (classification, legal notice, privacy, terms of use, accessibility) | yes, binding | yes | title and notice translated, below them the English text with a link to German |
| Messages of the API, start page of `seal-api` | yes | yes | yes |
| Administration commands and journal of `seal-api`, `portal-build`, `seal-portal-veroeffentlichen` | yes | yes | no (operators only) |
| Documentation in the repository | yes | yes (`docs/en/`, `*.en.md`) | no |

The following remain in German only: identifiers and comments in the code and in the configuration files, the scripts under `ci/` and the automatic security report. Paths (`/de/registration/`, `/v1/proof/`), headers (`PPC-Time`) and JSON fields are part of the interface, English since 0.4.0 and the same in every language. All folders in the repository have English names since 0.4.0 as well.

**All versions except German are machine-translated** and have not yet been reviewed by native speakers. This is stated in the footer of every page, with a link to the German version.

## How the language is chosen

* **Portal:** `/` shows the language selection; every page has the fold-out language selection at the top (without JavaScript) with the same page in all languages, plus `hreflang` links for search engines. There is no automatic redirect.
* **Error pages:** nginx and Apache take the language from the requested address (`/fr/…` shows `/fr/error/404.html`), otherwise German. Seda and sedat show their own error pages.
* **API:** by the header `Accept-Language`, without it German (see [api.md](api.md)).
* **Administration commands and journal:** `SEAL_SPRACHE=de` or `en`, otherwise by `LC_ALL`, `LC_MESSAGES`, `LANG`; default German. For the service, `SEAL_SPRACHE` is in `/etc/seal/seal.env`. The commands also have English names: `seal-api key generate`, `key show`, `tenant add`, `tenant list`, `tenant block`, `tenant unblock`, `headers`, `help`; the German names stay valid, in both languages.

## Improving or releasing a translation

1. Change texts in `portal/texts/<kürzel>.toml` and `crates/seal-api/texts/<kürzel>.json` (`<kürzel>` is the language code).
2. Once a native speaker has reviewed the whole file, set `maschinell = false` in `portal/texts/<kürzel>.toml`; the notice in the footer disappears, and the test `ersatztext_und_kennzeichnung` has to be adjusted.
3. Translate legal texts (optional): create `portal/content/<kürzel>/<seite>.md`, the template is `portal/content/de/`. As soon as the file exists, it replaces the English text. Have it checked by a lawyer first.
4. `cargo test --workspace`, then build and publish (see [portal.md](portal.md)).

## Adding a language

1. Copy `portal/texts/en.toml` to `portal/texts/<kürzel>.toml` and translate it.
2. Copy `crates/seal-api/texts/en.json` to `crates/seal-api/texts/<kürzel>.json`, translate it and enter the code in `crates/seal-api/src/texte.rs`.
3. Enter the code in the language list of `deploy/nginx/seals.ppc.at` and `deploy/apache/seals.ppc.at.conf` (error pages) and in `crates/portal-build/tests/bauen.rs`.
4. Add to the table above. The tests report every place that was forgotten.
