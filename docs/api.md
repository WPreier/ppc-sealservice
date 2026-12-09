# Schnittstelle v1 (Entwurf)

Stand 0.1.0 (9.12.2026). Basis: `https://seals.ppc.at/v1/`. JSON, UTF-8. Anmeldung je Mandant wie beim Signierdienst (PPCShop SD-01): Köpfe `PPC-Client`, `PPC-Zeit`, `PPC-Nonce`, `PPC-Signatur` (HMAC-SHA256, Zeitfenster ±120 s, Nonce einmalig).

## `POST /v1/hashes`

Anfrage: `{"hashes": ["<64 hex>", …], "bezug": "<optional, bis 64 Zeichen>"}` mit 1 bis 1000 Hashes.

Antwort 202: `{"angenommen": [{"hash": "…", "index": 12345}], "naechster_checkpoint": "2027-01-04T13:00:00Z"}`. Derselbe Hash desselben Mandanten noch einmal liefert denselben Index (idempotent).

Fehler: 400 Form, 401 Anmeldung, 413 zu viele Hashes, 429 Ratenbegrenzung (Kopf `Retry-After`).

## `GET /v1/nachweis/{hash}`

Antwort 200 (sobald ein Checkpoint den Hash enthält):

```json
{
  "format": "ppc-nachweis/1",
  "hash": "…", "index": 12345,
  "blatt": "<64 hex: SHA-256(0x00 || mandant-id || hash)>",
  "einschluss": ["<64 hex>", "…"],
  "checkpoint": "<Text mit Signaturzeilen>",
  "siegel": { "…": "Tagessiegel mit Ed25519 und ML-DSA-65, sobald vorhanden" },
  "zeitstempel": "<Base64 RFC-3161-Token, sobald vorhanden>",
  "anker": { "rekor": "<Log-Index>", "opentimestamps": "<Base64 .ots>" }
}
```

404 unbekannt, 425 noch in keinem Checkpoint (mit `Retry-After`).

## Öffentlich, ohne Anmeldung

* `GET /log/checkpoint`, `GET /log/tile/…` nach C2SP tlog-tiles (jede Kachel unveränderlich, lange zwischenspeicherbar)
* `GET /siegel/` Liste der Tagessiegel, `GET /schluessel/` öffentliche Schlüssel
* `GET /v1/gesund`

## Offene Punkte

* Ob das Blatt die Mandanten-ID enthält (Trennung der Mandanten, Vorschlag ja) oder nur den Hash (einfacher für Dritte).
* Preise und Kontingente (D5).
