# Schnittstelle v1

*English: [api.md](en/api.md)*

Stand 0.4.0 (23.12.2026). Umgesetzt in `crates/seal-api`. Basis: `https://seals.ppc.at/`. JSON, UTF-8. Fehler von `seal-api` kommen als `{"error": "<Text>", "code": "<Kennung>"}` mit passendem Status; ausgenommen ist ein zu großer Rumpf (`413` als Text).

| Pfad | Anmeldung | Zweck |
|---|---|---|
| `POST /v1/hashes` | ja | Hashes einreichen |
| `GET /v1/proof/{hash}` | ja | Nachweis zu einem Hash abholen |
| `GET /v1/health` | nein | Gesundheitsprüfung (für Eingang und Überwachung) |
| `GET /log/` | nein | Liste der Logs (je Kalenderjahr eines) |
| `GET /log/checkpoint` | nein | neuester signierter Checkpoint des laufenden Jahres |
| `GET /log/{year}/checkpoint` | nein | neuester signierter Checkpoint des Logs `{year}` |
| `GET /log/{year}/tile/…` | nein | Kacheln nach C2SP tlog-tiles |
| `GET /seals/` | nein | Tagessiegel (noch leer, siehe „Offen“) |
| `GET /keys/` | nein | öffentliche Schlüssel der Checkpoints |
| `GET /` | nein | kurze Textseite, nur bei direktem Aufruf von `seal-api` (von außen liefert ab 0.3.0 das Portal `/` aus, siehe [portal.md](portal.md)) |

## Sprache der Meldungen

`error` und `note` kommen in der Sprache aus dem Kopf `Accept-Language` der Anfrage (22 Sprachen, siehe [sprachen.md](sprachen.md)), ohne Kopf oder bei einer unbekannten Sprache auf Deutsch. Die Antwort nennt die Sprache in `Content-Language`. Programme werten `code` aus, nicht den Text: `code` ist in jeder Sprache gleich (ab 0.3.1).

| `code` | Status | Bedeutung |
|---|---|---|
| `header_missing`, `client_invalid`, `time_not_a_number`, `time_window`, `nonce_invalid`, `nonce_used`, `signature_invalid`, `rejected` | `401` | Anmeldung |
| `json_invalid`, `no_hashes`, `not_a_hash`, `reference_invalid` | `400` | Form der Anfrage |
| `too_many_hashes` | `413` | mehr als 1000 Hashes |
| `rate` | `429` | zu viele Anfragen |
| `hash_unknown`, `no_checkpoint`, `log_unknown`, `tile_unknown`, `path_unknown` | `404` | gibt es nicht |
| `not_yet_in_checkpoint` | `425` | noch in keinem Checkpoint |
| `internal` | `503` | vorübergehend nicht verfügbar |

## Anmeldung

Je Mandant (Kunde) eine Kennung und ein HMAC-Schlüssel (32 Bytes, hex). Angelegt auf dem Server mit `sudo -u seal seal-api mandant anlegen "Name"`; der Schlüssel wird nur dabei einmal angezeigt.

Jede angemeldete Anfrage trägt vier Köpfe:

| Kopf | Inhalt |
|---|---|
| `PPC-Client` | Mandanten-Kennung (UUID) |
| `PPC-Time` | jetzt als Unix-Sekunden; erlaubt sind ±120 s Abweichung |
| `PPC-Nonce` | Zufallswert, 16 bis 64 Zeichen aus `A–Z a–z 0–9 - _`, je Mandant nur einmal verwendbar |
| `PPC-Signature` | HMAC-SHA256 über den Signiertext mit dem Mandanten-Schlüssel, 64 Zeichen hex |

Signiertext (fünf Zeilen, getrennt durch `\n`, ohne Zeilenende am Schluss):

```
METHODE            z. B. POST
PFAD               mit Abfrage, wie in der Anfrage, z. B. /v1/hashes
PPC-Time
PPC-Nonce
hex(SHA-256(Rumpf))  bei GET der Hash des leeren Rumpfs (e3b0c442…b855)
```

Abgelehnt mit `401`: Kopf fehlt, Zeit außerhalb des Fensters, Nonce ungültig oder schon verwendet, Mandant unbekannt oder gesperrt, Signatur falsch.

### Beispiel unter Windows (PowerShell)

```powershell
$client = "MANDANTEN-KENNUNG"
$schluessel = "MANDANTEN-SCHLUESSEL-HEX"
$hash = (Get-FileHash -Algorithm SHA256 .\rechnung.pdf).Hash.ToLower()
$rumpf = '{"hashes":["' + $hash + '"],"reference":"Test"}'
$zeit = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds().ToString()
$nonce = [guid]::NewGuid().ToString("N")
$sha = [System.Security.Cryptography.SHA256]::Create()
$rumpfHash = -join ($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($rumpf)) | ForEach-Object { $_.ToString("x2") })
$text = "POST`n/v1/hashes`n$zeit`n$nonce`n$rumpfHash"
$hmac = [System.Security.Cryptography.HMACSHA256]::new([Convert]::FromHexString($schluessel))
$signatur = -join ($hmac.ComputeHash([Text.Encoding]::UTF8.GetBytes($text)) | ForEach-Object { $_.ToString("x2") })
$koepfe = @{ "PPC-Client" = $client; "PPC-Time" = $zeit; "PPC-Nonce" = $nonce; "PPC-Signature" = $signatur }
Invoke-RestMethod -Method Post -Uri https://seals.ppc.at/v1/hashes -Headers $koepfe -ContentType "application/json" -Body $rumpf
```

`[Convert]::FromHexString` gibt es ab PowerShell 7. Für den Nachweis dasselbe mit `GET`, Pfad `/v1/proof/$hash`, leerem Rumpf (`$rumpf = ""`) und `Invoke-RestMethod -Method Get` ohne `-Body`. Für englische Meldungen `"Accept-Language" = "en"` in `$koepfe` ergänzen.

### Beispiel auf dem Server (Bash)

`seal-api kopf` erzeugt die vier Köpfe für eine Testanfrage (Datei mit dem Rumpf als letztes Argument, bei GET weglassen):

```bash
echo '{"hashes":["9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6"]}' > /tmp/rumpf.json
seal-api kopf KENNUNG SCHLUESSEL POST /v1/hashes /tmp/rumpf.json > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt -H 'Content-Type: application/json' --data-binary @/tmp/rumpf.json http://127.0.0.1:8092/v1/hashes
```

## `POST /v1/hashes`

Anfrage: `{"hashes": ["<64 hex>", …], "reference": "<optional, bis 64 Zeichen>"}` mit 1 bis 1000 Hashes (SHA-256, hex, Groß- oder Kleinschreibung). Rumpf höchstens 1 MiB.

Antwort `202`:

```json
{
  "accepted": [
    {"hash": "9dbe…a3a6", "log": "seals.ppc.at/log/2026", "index": 12345}
  ],
  "next_checkpoint": "2026-12-11T00:13:00Z"
}
```

Je eingereichtem Hash ein Eintrag in derselben Reihenfolge. Derselbe Hash desselben Mandanten noch einmal liefert denselben Log und Index (idempotent), auch in einem späteren Jahr. Doppelte Hashes innerhalb einer Anfrage werden nur einmal eingetragen.

Fehler: `400` Form, `401` Anmeldung, `413` mehr als 1000 Hashes oder Rumpf zu groß, `429` mehr als 10 Anfragen je Sekunde und Mandant im Mittel (Spitze 50; Kopf `Retry-After`), `503` Datenbank nicht erreichbar.

## `GET /v1/proof/{hash}`

Antwort `200`, sobald ein Checkpoint den Hash enthält (spätestens nach `SEAL_TAKT` Sekunden, Standard 60):

```json
{
  "format": "ppc-proof/1",
  "log": "seals.ppc.at/log/2026",
  "hash": "9dbe…a3a6",
  "tenant": "2dfbae92-0f83-418a-a604-6c8681ecc161",
  "index": 1,
  "size": 2,
  "leaf": "<64 hex: SHA-256(0x00 ‖ tenant (16 Bytes) ‖ hash (32 Bytes))>",
  "inclusion": ["<64 hex>", "…"],
  "checkpoint": "<signierte Notiz: Checkpoint-Text, Leerzeile, Signaturzeilen Ed25519 und ML-DSA-65>",
  "seal": null,
  "timestamp": null,
  "anchor": null
}
```

Prüfen: Blatt aus Mandant und Hash nachrechnen, mit `inclusion` (RFC 9162 Abschnitt 2.1.3.2) für `index` in einem Baum der Größe `size` die Wurzel berechnen, mit der Wurzel im Checkpoint vergleichen und beide Signaturen mit den Schlüsseln aus `/keys/` prüfen (Format in [log-format.md](log-format.md)). `seal`, `timestamp` und `anchor` sind `null`, bis die Tagessiegel (D1, zweiter Teil) und die freien Anker (D3) umgesetzt sind.

`404` unbekannt (für diesen Mandanten), `425` noch in keinem Checkpoint (mit `Retry-After` in Sekunden).

## `GET /v1/health`

`200` mit `{"status": "healthy", "version": "0.2.0", "database": "ok", "log": "seals.ppc.at/log/2026", "entries": 2, "checkpoint": 2}`; `503` mit `"status": "unhealthy"`, wenn die Datenbank nicht erreichbar ist. sedat prüft diesen Pfad alle 10 s.

## Öffentliches Log

Je Kalenderjahr (UTC) ein eigenes Log mit Herkunft `seals.ppc.at/log/<year>`; die Herkunft ist zugleich der Pfad (`https://seals.ppc.at/log/2026/checkpoint`, `…/log/2026/tile/0/000`).

* `GET /log/{year}/checkpoint`: signierte Notiz (`text/plain`), nicht zwischenspeichern.
* `GET /log/{year}/tile/<L>/<N>[.p/<W>]`: Hash-Kachel, `GET /log/{year}/tile/entries/<N>[.p/<W>]`: Eintragskachel (je Eintrag 2 Bytes Länge, dann 48 Bytes `tenant ‖ hash`). Volle Kacheln sind unveränderlich (`Cache-Control: immutable`, ein Jahr), unvollständige 60 s. Ausgeliefert wird nur bis zur Größe des neuesten Checkpoints; was darüber hinausgeht, liefert `404`.
* `GET /log/checkpoint`: wie `/log/<laufendes jahr>/checkpoint`.
* `GET /keys/`: Name, Verfahren, Schlüssel-ID, Prüfschlüssel (`vkey`) und öffentlicher Schlüssel für Ed25519 und ML-DSA-65.

## Umstellung von 0.3.1 auf 0.4.0

Bis 0.3.1 waren Pfade, Köpfe, Felder und Fehlercodes deutsch. Seit 0.4.0 sind sie englisch; die deutschen Namen gelten **nicht mehr**. Programme, die die API schon verwenden, müssen angepasst werden:

| bis 0.3.1 | ab 0.4.0 |
|---|---|
| `/v1/nachweis/{hash}`, `/v1/gesund` | `/v1/proof/{hash}`, `/v1/health` |
| `/siegel/`, `/schluessel/` | `/seals/`, `/keys/` |
| `PPC-Zeit`, `PPC-Signatur` | `PPC-Time`, `PPC-Signature` |
| `fehler`, `hinweis`, `bezug` | `error`, `note`, `reference` |
| `angenommen`, `naechster_checkpoint` | `accepted`, `next_checkpoint` |
| `ppc-nachweis/1`: `mandant`, `groesse`, `blatt`, `einschluss`, `siegel`, `zeitstempel`, `anker` | `ppc-proof/1`: `tenant`, `size`, `leaf`, `inclusion`, `seal`, `timestamp`, `anchor` |
| `datenbank`, `eintraege`, `gesund`, `gestört` (`/v1/gesund`) | `database`, `entries`, `healthy`, `unhealthy` (`/v1/health`) |
| `herkunft`, `jahr`, `groesse`, `kacheln`, `aktuell` (`/log/`) | `origin`, `year`, `size`, `tiles`, `current` |
| `schluessel`, `verfahren` (`/schluessel/`) | `keys` / `public_key`, `algorithm` (`/keys/`) |

Auch die Werte von `code` sind neu (Tabelle oben). Unverändert sind `/v1/hashes`, `/log/…`, `PPC-Client`, `PPC-Nonce`, das Rechenverfahren der Signatur, Kennungen und Schlüssel der Mandanten, die Signaturschlüssel, Blätter, Kacheln und Checkpoints. Ein früher abgeholter Nachweis `ppc-nachweis/1` bleibt gültig und wird genauso geprüft, nur mit den alten Feldnamen; ein Abruf unter `/v1/proof/{hash}` liefert denselben Nachweis im neuen Format.

## Offen

* Tagessiegel um 02:30 Wiener Zeit mit qualifiziertem Zeitstempel und WORM-Ablage (D1, zweiter Teil); bis dahin liefert `/seals/` eine leere Liste.
* Signaturschlüssel auf der Signier-VM statt auf dem Server (siehe [architektur.md](architektur.md)).
* Kontingent je Konto (D5, kostenlos: 100 zum Start, 10 je Monat kumulativ; siehe [portal-plan.md](portal-plan.md)).

Entschieden mit 0.2.0: Das Blatt enthält die Mandanten-ID (Trennung der Mandanten, wie in 0.1.0 vorgeschlagen).
