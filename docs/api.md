# Schnittstelle v1

*English: [api.md](en/api.md)*

Stand 0.3.1 (23.12.2026). Umgesetzt in `crates/seal-api`. Basis: `https://seals.ppc.at/`. JSON, UTF-8. Fehler von `seal-api` kommen als `{"fehler": "<Text>", "code": "<Kennung>"}` mit passendem Status; ausgenommen ist ein zu großer Rumpf (`413` als Text).

| Pfad | Anmeldung | Zweck |
|---|---|---|
| `POST /v1/hashes` | ja | Hashes einreichen |
| `GET /v1/nachweis/{hash}` | ja | Nachweis zu einem Hash abholen |
| `GET /v1/gesund` | nein | Gesundheitsprüfung (für Eingang und Überwachung) |
| `GET /log/` | nein | Liste der Logs (je Kalenderjahr eines) |
| `GET /log/checkpoint` | nein | neuester signierter Checkpoint des laufenden Jahres |
| `GET /log/{jahr}/checkpoint` | nein | neuester signierter Checkpoint des Logs `{jahr}` |
| `GET /log/{jahr}/tile/…` | nein | Kacheln nach C2SP tlog-tiles |
| `GET /siegel/` | nein | Tagessiegel (noch leer, siehe „Offen“) |
| `GET /schluessel/` | nein | öffentliche Schlüssel der Checkpoints |
| `GET /` | nein | kurze Textseite, nur bei direktem Aufruf von `seal-api` (von außen liefert ab 0.3.0 das Portal `/` aus, siehe [portal.md](portal.md)) |

## Sprache der Meldungen

`fehler` und `hinweis` kommen in der Sprache aus dem Kopf `Accept-Language` der Anfrage (22 Sprachen, siehe [sprachen.md](sprachen.md)), ohne Kopf oder bei einer unbekannten Sprache auf Deutsch. Die Antwort nennt die Sprache in `Content-Language`. Programme werten `code` aus, nicht den Text: `code` ist in jeder Sprache gleich (ab 0.3.1).

| `code` | Status | Bedeutung |
|---|---|---|
| `kopf_fehlt`, `client_ungueltig`, `zeit_keine_zahl`, `zeit_fenster`, `nonce_ungueltig`, `nonce_verwendet`, `signatur_ungueltig`, `abgelehnt` | `401` | Anmeldung |
| `json_ungueltig`, `keine_hashes`, `kein_hash`, `bezug_ungueltig` | `400` | Form der Anfrage |
| `zu_viele_hashes` | `413` | mehr als 1000 Hashes |
| `rate` | `429` | zu viele Anfragen |
| `hash_unbekannt`, `kein_checkpoint`, `log_unbekannt`, `kachel_unbekannt`, `pfad_unbekannt` | `404` | gibt es nicht |
| `noch_kein_checkpoint` | `425` | noch in keinem Checkpoint |
| `intern` | `503` | vorübergehend nicht verfügbar |

## Anmeldung

Je Mandant (Kunde) eine Kennung und ein HMAC-Schlüssel (32 Bytes, hex). Angelegt auf dem Server mit `sudo -u seal seal-api mandant anlegen "Name"`; der Schlüssel wird nur dabei einmal angezeigt.

Jede angemeldete Anfrage trägt vier Köpfe:

| Kopf | Inhalt |
|---|---|
| `PPC-Client` | Mandanten-Kennung (UUID) |
| `PPC-Zeit` | jetzt als Unix-Sekunden; erlaubt sind ±120 s Abweichung |
| `PPC-Nonce` | Zufallswert, 16 bis 64 Zeichen aus `A–Z a–z 0–9 - _`, je Mandant nur einmal verwendbar |
| `PPC-Signatur` | HMAC-SHA256 über den Signiertext mit dem Mandanten-Schlüssel, 64 Zeichen hex |

Signiertext (fünf Zeilen, getrennt durch `\n`, ohne Zeilenende am Schluss):

```
METHODE            z. B. POST
PFAD               mit Abfrage, wie in der Anfrage, z. B. /v1/hashes
PPC-Zeit
PPC-Nonce
hex(SHA-256(Rumpf))  bei GET der Hash des leeren Rumpfs (e3b0c442…b855)
```

Abgelehnt mit `401`: Kopf fehlt, Zeit außerhalb des Fensters, Nonce ungültig oder schon verwendet, Mandant unbekannt oder gesperrt, Signatur falsch.

### Beispiel unter Windows (PowerShell)

```powershell
$client = "MANDANTEN-KENNUNG"
$schluessel = "MANDANTEN-SCHLUESSEL-HEX"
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

`[Convert]::FromHexString` gibt es ab PowerShell 7. Für den Nachweis dasselbe mit `GET`, Pfad `/v1/nachweis/$hash`, leerem Rumpf (`$rumpf = ""`) und `Invoke-RestMethod -Method Get` ohne `-Body`. Für englische Meldungen `"Accept-Language" = "en"` in `$koepfe` ergänzen.

### Beispiel auf dem Server (Bash)

`seal-api kopf` erzeugt die vier Köpfe für eine Testanfrage (Datei mit dem Rumpf als letztes Argument, bei GET weglassen):

```bash
echo '{"hashes":["9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6"]}' > /tmp/rumpf.json
seal-api kopf KENNUNG SCHLUESSEL POST /v1/hashes /tmp/rumpf.json > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt -H 'Content-Type: application/json' --data-binary @/tmp/rumpf.json http://127.0.0.1:8092/v1/hashes
```

## `POST /v1/hashes`

Anfrage: `{"hashes": ["<64 hex>", …], "bezug": "<optional, bis 64 Zeichen>"}` mit 1 bis 1000 Hashes (SHA-256, hex, Groß- oder Kleinschreibung). Rumpf höchstens 1 MiB.

Antwort `202`:

```json
{
  "angenommen": [
    {"hash": "9dbe…a3a6", "log": "seals.ppc.at/log/2026", "index": 12345}
  ],
  "naechster_checkpoint": "2026-12-11T00:13:00Z"
}
```

Je eingereichtem Hash ein Eintrag in derselben Reihenfolge. Derselbe Hash desselben Mandanten noch einmal liefert denselben Log und Index (idempotent), auch in einem späteren Jahr. Doppelte Hashes innerhalb einer Anfrage werden nur einmal eingetragen.

Fehler: `400` Form, `401` Anmeldung, `413` mehr als 1000 Hashes oder Rumpf zu groß, `429` mehr als 10 Anfragen je Sekunde und Mandant im Mittel (Spitze 50; Kopf `Retry-After`), `503` Datenbank nicht erreichbar.

## `GET /v1/nachweis/{hash}`

Antwort `200`, sobald ein Checkpoint den Hash enthält (spätestens nach `SEAL_TAKT` Sekunden, Standard 60):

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
  "checkpoint": "<signierte Notiz: Checkpoint-Text, Leerzeile, Signaturzeilen Ed25519 und ML-DSA-65>",
  "siegel": null,
  "zeitstempel": null,
  "anker": null
}
```

Prüfen: Blatt aus Mandant und Hash nachrechnen, mit `einschluss` (RFC 9162 Abschnitt 2.1.3.2) für `index` in einem Baum der Größe `groesse` die Wurzel berechnen, mit der Wurzel im Checkpoint vergleichen und beide Signaturen mit den Schlüsseln aus `/schluessel/` prüfen (Format in [log-format.md](log-format.md)). `siegel`, `zeitstempel` und `anker` sind `null`, bis die Tagessiegel (D1, zweiter Teil) und die freien Anker (D3) umgesetzt sind.

`404` unbekannt (für diesen Mandanten), `425` noch in keinem Checkpoint (mit `Retry-After` in Sekunden).

## `GET /v1/gesund`

`200` mit `{"status": "gesund", "version": "0.2.0", "datenbank": "ok", "log": "seals.ppc.at/log/2026", "eintraege": 2, "checkpoint": 2}`; `503` mit `"status": "gestört"`, wenn die Datenbank nicht erreichbar ist. sedat prüft diesen Pfad alle 10 s.

## Öffentliches Log

Je Kalenderjahr (UTC) ein eigenes Log mit Herkunft `seals.ppc.at/log/<jahr>`; die Herkunft ist zugleich der Pfad (`https://seals.ppc.at/log/2026/checkpoint`, `…/log/2026/tile/0/000`).

* `GET /log/{jahr}/checkpoint`: signierte Notiz (`text/plain`), nicht zwischenspeichern.
* `GET /log/{jahr}/tile/<L>/<N>[.p/<W>]`: Hash-Kachel, `GET /log/{jahr}/tile/entries/<N>[.p/<W>]`: Eintragskachel (je Eintrag 2 Bytes Länge, dann 48 Bytes `mandant ‖ hash`). Volle Kacheln sind unveränderlich (`Cache-Control: immutable`, ein Jahr), unvollständige 60 s. Ausgeliefert wird nur bis zur Größe des neuesten Checkpoints; was darüber hinausgeht, liefert `404`.
* `GET /log/checkpoint`: wie `/log/<laufendes jahr>/checkpoint`.
* `GET /schluessel/`: Name, Verfahren, Schlüssel-ID, Prüfschlüssel (`vkey`) und öffentlicher Schlüssel für Ed25519 und ML-DSA-65.

## Offen

* Tagessiegel um 02:30 Wiener Zeit mit qualifiziertem Zeitstempel und WORM-Ablage (D1, zweiter Teil); bis dahin liefert `/siegel/` eine leere Liste.
* Signaturschlüssel auf der Signier-VM statt auf dem Server (siehe [architektur.md](architektur.md)).
* Kontingent je Konto (D5, kostenlos: 100 zum Start, 10 je Monat kumulativ; siehe [portal-plan.md](portal-plan.md)).

Entschieden mit 0.2.0: Das Blatt enthält die Mandanten-ID (Trennung der Mandanten, wie in 0.1.0 vorgeschlagen).
