# Architektur PPC-Seal

*English: [architektur.md](en/architektur.md)*

Stand 0.3.1 (23.12.2026). Plan: ShopPlan Kap. 49 Abschnitt 6.

## Datenfluss

```
Kunde (Mandant)                seals.ppc.at                         Signier-VM / Anbieter
  │ POST /v1/hashes  ─────────▶ seal-api ──▶ PostgreSQL (Eintrag mit festem Index)
  │   (nur SHA-256)               │
  │                               ▼ sofort
  │                         seal-log: Blatt an den Baum im Speicher anhängen
  │                               │ alle SEAL_TAKT Sekunden (Standard 60)
  │                               ▼
  │                         Checkpoint (C2SP) ───── signieren ──────▶ bis auf Weiteres in seal-api,
  │                                                                   später ppc-signer (Zweck "dienst")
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
| `seal-log` | Merkle-Baum (RFC 9162), Beweise, Kacheln (C2SP tlog-tiles), Checkpoint-Text; wachsender Baum `baum::Baum` für den Betrieb | 0.1.0, Baum ab 0.2.0 |
| `portal-bau` | Baut die Webseiten des Portals (statisch, 22 Sprachen, siehe [sprachen.md](sprachen.md)) aus `portal/`; ausgeliefert von Seda, nginx oder Apache, siehe [portal.md](portal.md) | 0.3.0 |
| `seal-api` | Programm `seal-api`: HTTP-API v1 hinter dem Eingang (`127.0.0.1:8092`), Anmeldung je Mandant mit HMAC, Ratenbegrenzung je Mandant, öffentliches Log, Checkpoints mit Ed25519 + ML-DSA-65, Verwaltungsbefehle; Speicher in PostgreSQL (Modul `speicher`, statt eines eigenen Crates `seal-store`) | 0.2.0 |
| `seal-siegel` | Checkpoints über die Signier-VM signieren lassen, Tagessiegel, Zeitstempel, WORM; nutzt die Crates aus PPCShop | D1, zweiter Teil |
| `seal-verify` | Prüfprogramm für Nachweise, unabhängig geschrieben (RustCrypto statt AWS-LC) | D2 |
| `seal-anker` | Rekor und OpenTimestamps | D3 |

## Vertrauensmodell

* **Kunde muss PPC nicht vertrauen:** Jeder Nachweis ist mit öffentlichen Schlüsseln, öffentlichen Checkpoints und dem Zeitstempel eines unabhängigen Anbieters prüfbar.
* **PPC kann nicht unbemerkt umschreiben:** Konsistenzbeweise zwischen Checkpoints; Checkpoints öffentlich (und von Zeugen gegengezeichnet, D4); Siegel-Hash zusätzlich in Rekor und Bitcoin.
* **Keine Kundendaten:** Es kommen nur Hashes an. Empfehlung an Kunden: Hash über Daten mit einem geheimen Zufallswert („Salz“), damit niemand vom Hash auf kurze Inhalte schließen kann.
* **Schlüssel:** Ziel: Signaturschlüssel nur auf der Signier-VM (Clevis/Tang), eigener Zweck `dienst`, getrennt vom Journal-Schlüssel des Shops. **Übergang ab 0.2.0:** Bis die Signier-VM steht, signiert `seal-api` selbst mit einem Schlüsselpaar aus `/etc/seal/signatur.key` (nur root lesbar, an den Dienst über systemd `LoadCredential` gereicht). Beim Wechsel zur Signier-VM kommt ein neues Schlüsselpaar; die alten öffentlichen Schlüssel bleiben unter `/schluessel/` veröffentlicht, damit alte Checkpoints prüfbar bleiben.
* **Ein Schreiber:** Es läuft genau ein `seal-api` je Datenbank; Indizes werden im Prozess lückenlos vergeben. Einträge und Checkpoints sind in der Datenbank gegen `UPDATE` und `DELETE` gesperrt (Trigger). Beim Start prüft `seal-api`, dass jeder gespeicherte Checkpoint zu den gespeicherten Einträgen passt, und startet sonst nicht.
* **Quantensicher:** jede Signatur doppelt, Ed25519 und ML-DSA-65; beide müssen gültig sein.
