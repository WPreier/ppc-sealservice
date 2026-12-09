# Architektur PPC-Siegel

Stand 0.1.0 (9.12.2026). Plan: ShopPlan Kap. 49 Abschnitt 6.

## Datenfluss

```
Kunde (Mandant)                seals.ppc.at                         Signier-VM / Anbieter
  │ POST /v1/hashes  ─────────▶ seal-api ──▶ Warteschlange (PostgreSQL)
  │   (nur SHA-256)               │
  │                               ▼ jede Minute
  │                         seal-log: Blätter anhängen, Kacheln schreiben
  │                               │ stündlich
  │                               ▼
  │                         Checkpoint (C2SP) ───── signieren ──────▶ ppc-signer (Zweck "dienst")
  │                               │ täglich 02:30 Wien
  │                               ▼
  │                         Tagessiegel ─── qualifizierter Zeitstempel ─▶ TSA (V-39)
  │                               ├── WORM-Ablage (S3 Object Lock, 7 Jahre)
  │                               ├── Sigstore Rekor (Eintrag des Siegel-Hashes)
  │                               └── OpenTimestamps (Bitcoin-Anker)
  │ GET /v1/nachweis/{hash} ◀── Nachweis: Einschlussbeweis + Checkpoint + Siegel + Zeitstempel
  ▼
seal-verify (offline, ohne PPC)
```

## Bausteine

| Baustein | Aufgabe | Stand |
|---|---|---|
| `seal-log` | Merkle-Baum (RFC 9162), Beweise, Kacheln (C2SP tlog-tiles), Checkpoint-Text | 0.1.0 |
| `seal-store` | Blätter und Kacheln in PostgreSQL und als Dateien; Kacheln sind unveränderlich | D1 |
| `seal-api` | HTTPS-API v1, Anmeldung je Mandant mit HMAC (wie Signierdienst SD-01), Ratenbegrenzung | D1 |
| `seal-siegel` | Checkpoints signieren lassen, Tagessiegel, Zeitstempel, WORM; nutzt die Crates aus PPCShop | D1 |
| `seal-verify` | Prüfprogramm für Nachweise, unabhängig geschrieben (RustCrypto statt AWS-LC) | D2 |
| `seal-anker` | Rekor und OpenTimestamps | D3 |

## Vertrauensmodell

* **Kunde muss PPC nicht vertrauen:** Jeder Nachweis ist mit öffentlichen Schlüsseln, öffentlichen Checkpoints und dem Zeitstempel eines unabhängigen Anbieters prüfbar.
* **PPC kann nicht unbemerkt umschreiben:** Konsistenzbeweise zwischen Checkpoints; Checkpoints öffentlich (und von Zeugen gegengezeichnet, D4); Siegel-Hash zusätzlich in Rekor und Bitcoin.
* **Keine Kundendaten:** Es kommen nur Hashes an. Empfehlung an Kunden: Hash über Daten mit einem geheimen Zufallswert („Salz“), damit niemand vom Hash auf kurze Inhalte schließen kann.
* **Schlüssel:** Signaturschlüssel nur auf der Signier-VM (Clevis/Tang), eigener Zweck `dienst`, getrennt vom Journal-Schlüssel des Shops.
* **Quantensicher:** jede Signatur doppelt, Ed25519 und ML-DSA-65; beide müssen gültig sein.
