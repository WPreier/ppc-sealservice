# API v1

*Deutsch: [api.md](../api.md)*

As of 0.3.1 (23.12.2026). Implemented in `crates/seal-api`. Base: `https://seals.ppc.at/`. JSON, UTF-8. Errors from `seal-api` arrive as `{"fehler": "<text>", "code": "<identifier>"}` with a matching status (`fehler` is German for "error"); the exception is a body that is too large (`413` as text). Path, header and field names are German and the same in every language.

| Path | Authentication | Purpose |
|---|---|---|
| `POST /v1/hashes` | yes | submit hashes |
| `GET /v1/nachweis/{hash}` | yes | fetch the proof for a hash |
| `GET /v1/gesund` | no | health check (for entry point and monitoring) |
| `GET /log/` | no | list of logs (one per calendar year) |
| `GET /log/checkpoint` | no | latest signed checkpoint of the current year |
| `GET /log/{jahr}/checkpoint` | no | latest signed checkpoint of the log `{jahr}` (year) |
| `GET /log/{jahr}/tile/…` | no | tiles according to C2SP tlog-tiles |
| `GET /siegel/` | no | daily seals (still empty, see "Open") |
| `GET /schluessel/` | no | public keys of the checkpoints |
| `GET /` | no | short text page, only when calling `seal-api` directly (from outside, the portal has served `/` since 0.3.0, see [portal.md](portal.md)) |

## Language of messages

`fehler` and `hinweis` come in the language given by the request header `Accept-Language` (22 languages, see [sprachen.md](sprachen.md)); without the header, or with an unknown language, in German. The response names the language in `Content-Language`. Programs evaluate `code`, not the text: `code` is the same in every language (since 0.3.1).

| `code` | Status | Meaning |
|---|---|---|
| `kopf_fehlt`, `client_ungueltig`, `zeit_keine_zahl`, `zeit_fenster`, `nonce_ungueltig`, `nonce_verwendet`, `signatur_ungueltig`, `abgelehnt` | `401` | authentication (header missing, client invalid, time not a number, time outside the window, nonce invalid, nonce already used, signature invalid, rejected) |
| `json_ungueltig`, `keine_hashes`, `kein_hash`, `bezug_ungueltig` | `400` | form of the request (JSON invalid, no hashes, not a hash, reference invalid) |
| `zu_viele_hashes` | `413` | more than 1000 hashes |
| `rate` | `429` | too many requests |
| `hash_unbekannt`, `kein_checkpoint`, `log_unbekannt`, `kachel_unbekannt`, `pfad_unbekannt` | `404` | does not exist (hash, checkpoint, log, tile, path) |
| `noch_kein_checkpoint` | `425` | not yet in any checkpoint |
| `intern` | `503` | temporarily unavailable |

## Authentication

Each tenant (customer) has an identifier and an HMAC key (32 bytes, hex). It is created on the server with `sudo -u seal seal-api mandant anlegen "Name"`; the key is shown only this once.

Every authenticated request carries four headers:

| Header | Content |
|---|---|
| `PPC-Client` | tenant identifier (UUID) |
| `PPC-Zeit` | now as Unix seconds; a deviation of ±120 s is allowed |
| `PPC-Nonce` | random value, 16 to 64 characters from `A–Z a–z 0–9 - _`, usable only once per tenant |
| `PPC-Signatur` | HMAC-SHA256 over the text to sign with the tenant key, 64 hex characters |

Text to sign (five lines, separated by `\n`, no line ending at the end):

```
METHOD             e.g. POST
PATH               with query, as in the request, e.g. /v1/hashes
PPC-Zeit
PPC-Nonce
hex(SHA-256(body))   for GET the hash of the empty body (e3b0c442…b855)
```

Rejected with `401`: header missing, time outside the window, nonce invalid or already used, tenant unknown or blocked, signature wrong.

### Example on Windows (PowerShell)

```powershell
$client = "TENANT-IDENTIFIER"
$schluessel = "TENANT-KEY-HEX"
$hash = (Get-FileHash -Algorithm SHA256 .\rechnung.pdf).Hash.ToLower()
$rumpf = '{"hashes":["' + $hash + '"],"bezug":"Test"}'
$zeit = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds().ToString()
$nonce = [guid]::NewGuid().ToString("N")
$sha = [System.Security.Cryptography.SHA256]::Create()
$rumpfHash = -join ($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($rumpf)) | ForEach-Object { $_.ToString("x2") })
$text = "POST`n/v1/hashes`n$zeit`n$nonce`n$rumpfHash"
$hmac = [System.Security.Cryptography.HMACSHA256]::new([Convert]::FromHexString($schluessel))
$signatur = -join ($hmac.ComputeHash([Text.Encoding]::UTF8.GetBytes($text)) | ForEach-Object { $_.ToString("x2") })
$koepfe = @{ "PPC-Client" = $client; "PPC-Zeit" = $zeit; "PPC-Nonce" = $nonce; "PPC-Signatur" = $signatur }
Invoke-RestMethod -Method Post -Uri https://seals.ppc.at/v1/hashes -Headers $koepfe -ContentType "application/json" -Body $rumpf
```

`[Convert]::FromHexString` is available from PowerShell 7. For the proof, do the same with `GET`, path `/v1/nachweis/$hash`, an empty body (`$rumpf = ""`) and `Invoke-RestMethod -Method Get` without `-Body`. For messages in English add `"Accept-Language" = "en"` to `$koepfe`.

### Example on the server (Bash)

`seal-api kopf` creates the four headers for a test request (file with the body as the last argument, leave it out for GET):

```bash
echo '{"hashes":["9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6"]}' > /tmp/rumpf.json
seal-api kopf IDENTIFIER KEY POST /v1/hashes /tmp/rumpf.json > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt -H 'Content-Type: application/json' --data-binary @/tmp/rumpf.json http://127.0.0.1:8092/v1/hashes
```

## `POST /v1/hashes`

Request: `{"hashes": ["<64 hex>", …], "bezug": "<optional, up to 64 characters>"}` with 1 to 1000 hashes (SHA-256, hex, upper or lower case); `bezug` is your own reference. Body at most 1 MiB.

Response `202`:

```json
{
  "angenommen": [
    {"hash": "9dbe…a3a6", "log": "seals.ppc.at/log/2026", "index": 12345}
  ],
  "naechster_checkpoint": "2026-12-11T00:13:00Z"
}
```

One entry per submitted hash, in the same order (`angenommen` = accepted, `naechster_checkpoint` = next checkpoint). Submitting the same hash for the same tenant again returns the same log and index (idempotent), even in a later year. Duplicate hashes within one request are entered only once.

Errors: `400` form, `401` authentication, `413` more than 1000 hashes or body too large, `429` more than 10 requests per second and tenant on average (peak 50; header `Retry-After`), `503` database not reachable.

## `GET /v1/nachweis/{hash}`

Response `200` as soon as a checkpoint contains the hash (after `SEAL_TAKT` seconds at the latest, default 60):

```json
{
  "format": "ppc-nachweis/1",
  "log": "seals.ppc.at/log/2026",
  "hash": "9dbe…a3a6",
  "mandant": "2dfbae92-0f83-418a-a604-6c8681ecc161",
  "index": 1,
  "groesse": 2,
  "blatt": "<64 hex: SHA-256(0x00 ‖ mandant (16 Bytes) ‖ hash (32 Bytes))>",
  "einschluss": ["<64 hex>", "…"],
  "checkpoint": "<signed note: checkpoint text, blank line, signature lines Ed25519 and ML-DSA-65>",
  "siegel": null,
  "zeitstempel": null,
  "anker": null
}
```

To verify: recompute the leaf (`blatt`) from tenant (`mandant`) and hash, use `einschluss` (inclusion proof, RFC 9162 section 2.1.3.2) for `index` in a tree of size `groesse` to compute the root, compare it with the root in the checkpoint, and check both signatures with the keys from `/schluessel/` (format in [log-format.md](log-format.md)). `siegel` (seal), `zeitstempel` (timestamp) and `anker` (anchor) are `null` until the daily seals (D1, second part) and the free anchors (D3) are implemented.

`404` unknown (for this tenant), `425` not yet in any checkpoint (with `Retry-After` in seconds).

## `GET /v1/gesund`

`200` with `{"status": "gesund", "version": "0.2.0", "datenbank": "ok", "log": "seals.ppc.at/log/2026", "eintraege": 2, "checkpoint": 2}` (`gesund` = healthy); `503` with `"status": "gestört"` (disrupted) if the database is not reachable. sedat checks this path every 10 s.

## Public log

Each calendar year (UTC) has its own log with the origin `seals.ppc.at/log/<jahr>`; the origin is also the path (`https://seals.ppc.at/log/2026/checkpoint`, `…/log/2026/tile/0/000`).

* `GET /log/{jahr}/checkpoint`: signed note (`text/plain`), do not cache.
* `GET /log/{jahr}/tile/<L>/<N>[.p/<W>]`: hash tile, `GET /log/{jahr}/tile/entries/<N>[.p/<W>]`: entry tile (2 bytes of length per entry, then 48 bytes `mandant ‖ hash`). Full tiles never change (`Cache-Control: immutable`, one year), partial ones are cached for 60 s. Data is served only up to the size of the latest checkpoint; anything beyond it returns `404`.
* `GET /log/checkpoint`: same as `/log/<laufendes jahr>/checkpoint` for the current year.
* `GET /schluessel/`: name, algorithm, key ID, verification key (`vkey`) and public key for Ed25519 and ML-DSA-65.

## Open

* Daily seal at 02:30 Vienna time with a qualified timestamp and WORM storage (D1, second part); until then `/siegel/` returns an empty list.
* Signing key on the signing VM instead of the server (see [architektur.md](architektur.md)).
* Quota per account (D5, free of charge: 100 to start with, 10 per month cumulatively; see [portal-plan.md](portal-plan.md)).

Decided with 0.2.0: the leaf contains the tenant ID (separation of tenants, as proposed in 0.1.0).
