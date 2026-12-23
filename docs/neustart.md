# Neustart

*English: [neustart.md](en/neustart.md)*

Stand 0.4.0 (23.12.2026). Gilt für einen Server, der nach [installation.md](installation.md) eingerichtet ist. Bei Problemen: [fehlersuche.md](fehlersuche.md).

Befehle auf dem Server sind Bash (als `sealsadmin`, mit `sudo`); Befehle auf dem Windows-PC sind PowerShell. `sealsadmin` ist der Verwaltungsbenutzer aus [installation.md](installation.md).

**Dienst `seal-api`:** ab Version 0.2.0 (siehe [installation.md](installation.md), Abschnitt 10). Auf einem Server, auf dem er noch nicht eingerichtet ist, die Zeilen mit `seal-api` weglassen.

**Eingang:** Auf dem Server läuft genau einer von `nginx`, `apache2` oder `sedat` (siehe [installation.md](installation.md), Abschnitt 9). Welcher es ist, zeigt:

```bash
systemctl is-active nginx apache2 sedat
```

Nur der Dienst mit `active` ist gemeint; die Befehle für die anderen beiden weglassen.

## Anmelden

PowerShell auf dem Windows-PC:

```powershell
ssh sealsadmin@seals.ppc.at
```

## Wann neu starten?

| Anlass | Was neu starten |
|---|---|
| Neue Version von `seal-api` eingespielt, `/etc/seal/seal.env` geändert | nur `seal-api` (Abschnitt 1) |
| Konfiguration des Eingangs geändert (nginx, Apache, sedat) | Eingang neu laden (Abschnitt 1) |
| Neues Zertifikat | nichts: certbot lädt nginx bzw. Apache selbst neu (`reload`, ohne Unterbrechung); bei sedat kurzer Stopp und Start |
| Neue sedat-Version | sedat neu starten (Abschnitt 1, „sedat aktualisieren“) |
| Neue Version des Portals (Webseiten) | nichts: `seal-portal-veroeffentlichen` lädt Seda selbst neu; nginx und Apache lesen die Dateien direkt (Abschnitt 1, „Portal und Seda“) |
| Seda-Konfiguration geändert (neue Site, Port) | Seda neu starten (Abschnitt 1, „Portal und Seda“) |
| Dienst hängt oder antwortet nicht | den betroffenen Dienst (Abschnitt 1), erst danach den Server |
| Kernel-, systemd- oder glibc-Update, Datei `/run/reboot-required` vorhanden | ganzer Server (Abschnitt 2) |

Ob ein Neustart des Servers fällig ist:

```bash
ls /run/reboot-required 2>/dev/null
cat /run/reboot-required.pkgs 2>/dev/null
sudo needrestart -r l
```

Gibt es `/run/reboot-required` nicht und meldet `needrestart` keine veralteten Kernel, reicht der Neustart einzelner Dienste.

**Zeitpunkt:** Nicht zwischen 02:00 und 03:30 (Wiener Zeit) neu starten; um 02:30 entsteht künftig das Tagessiegel (D1, zweiter Teil). Ein Neustart dauert bei einer VM üblicherweise unter einer Minute; Kunden sehen in dieser Zeit Fehler und wiederholen ihre Anfragen.

## 1. Einzelne Dienste neu starten

### seal-api

```bash
sudo systemctl restart seal-api
systemctl is-active seal-api
curl -fsS http://127.0.0.1:8092/v1/health
journalctl -u seal-api -n 5 --no-pager
```

`active`, `"status":"healthy"`, im Journal `lauscht auf 127.0.0.1:8092` (mit `SEAL_SPRACHE=en`: `listening on 127.0.0.1:8092`). Beim Start lädt `seal-api` alle Einträge aus der Datenbank und prüft sie gegen den letzten Checkpoint; das dauert bei großen Logs einige Sekunden. Eingereichte Hashes gehen bei einem Neustart nicht verloren (sie stehen in der Datenbank, bevor `202` zurückgeht).

### Eingang: nginx

Konfiguration erst prüfen, dann neu laden. `reload` übernimmt die Konfiguration, ohne offene Verbindungen zu trennen; `restart` nur, wenn nginx hängt.

```bash
sudo nginx -t
sudo systemctl reload nginx
```

Nur wenn nginx hängt:

```bash
sudo systemctl restart nginx
```

### Eingang: Apache

```bash
sudo apache2ctl configtest
sudo systemctl reload apache2
```

Nur wenn Apache hängt:

```bash
sudo systemctl restart apache2
```

`reload` entspricht bei Apache einem „graceful restart“: laufende Anfragen werden fertig bedient.

### Eingang: sedat

Konfiguration prüfen, dann neu laden. Ein Reload (Signal `SIGHUP` oder Befehl `reload` am Verwaltungs-Socket) übernimmt Routen, Grenzen, Sperrlisten, Audit-Einstellungen und das Zertifikat ohne Unterbrechung; schlägt er fehl, läuft die alte Konfiguration weiter.

```bash
sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --validate
echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

Gleichwertig, falls der Socket nicht antwortet:

```bash
sudo systemctl kill -s HUP sedat
```

**Neu starten statt neu laden** muss man nach Änderungen an `listen`, `listen_tls`, `http_redirect_listen`, `metrics_listen`, `[hardening]` oder wenn `[acme]` neu eingeschaltet wird. sedat zeigt das selbst an: `status` und `reload` melden dann `restart_required=…`, und `selftest` meldet `FAIL restart_required`.

```bash
echo status | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
sudo systemctl restart sedat
echo ready | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

`ready` muss `OK ready` melden. Ein Neustart trennt alle Verbindungen für ein bis zwei Sekunden.

### sedat aktualisieren

Kurzform von [sedat docs/UPDATE.md](https://github.com/WPreier/sedat/blob/main/docs/UPDATE.md); vorher den CHANGELOG von sedat lesen.

```bash
cd /opt/sedat
git fetch --tags
git checkout v0.2.18
cargo test --locked
cargo build --locked --release
sudo ./target/release/sedat --config /etc/sedat/sedat.toml --validate
sudo cp /usr/local/bin/sedat /usr/local/bin/sedat.alt
sudo install -m 755 target/release/sedat /usr/local/bin/sedat
sudo systemctl restart sedat
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

`v0.2.18` durch die gewünschte Version ersetzen. Läuft die neue Version nicht, zurück zur alten:

```bash
sudo install -m 755 /usr/local/bin/sedat.alt /usr/local/bin/sedat
sudo systemctl restart sedat
```

Hat sich die systemd-Einheit im sedat-Repository geändert (`git diff v0.2.17 v0.2.18 -- deploy/sedat.service`), sie neu kopieren und `sudo systemctl daemon-reload` vor dem Neustart ausführen.

### Portal und Seda

Neue Webseiten veröffentlichen (lädt Seda neu, wenn Seda läuft; die alte Fassung bleibt in `/var/www/seals.old`):

```bash
cd /opt/ppc-sealservice
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
```

Seda selbst (nur beim Eingang sedat): `reload` übernimmt neue Inhalte und Einstellungen ohne Unterbrechung; neue Sites oder Ports brauchen einen Neustart.

```bash
sudo seda --config /etc/seda/seda.toml --validate
sudo systemctl reload seda
sudo systemctl restart seda
curl -sSI http://127.0.0.1:8094/de/ | head -1
```

Zurück zur vorigen Fassung der Webseiten: `sudo mv /var/www/seals /var/www/seals.broken`, `sudo mv /var/www/seals.old /var/www/seals`, dann `sudo systemctl reload seda`.

### Weitere Dienste, nur bei Bedarf

```bash
sudo systemctl restart postgresql
sudo systemctl restart chrony
sudo systemctl restart fail2ban
sudo systemctl reload ssh
```

Achtung bei PostgreSQL: Ein Neustart trennt `seal-api` von der Datenbank. Danach `seal-api` ebenfalls neu starten:

```bash
sudo systemctl restart postgresql
sudo systemctl restart seal-api
```

Achtung bei SSH: Vorher `sudo sshd -t` (darf nichts ausgeben) und die laufende Sitzung offen lassen, bis eine neue Anmeldung geklappt hat.

## 2. Ganzen Server neu starten

Vorher offene Updates einspielen, damit nur einmal neu gestartet werden muss:

```bash
sudo apt update
sudo apt full-upgrade -y
sudo systemctl reboot
```

Direkt vom Windows-PC aus (PowerShell; `-t` ist nötig, weil `sudo` nach dem Passwort fragt):

```powershell
ssh -t sealsadmin@seals.ppc.at "sudo systemctl reboot"
```

Warten, bis der Server wieder erreichbar ist (PowerShell, zeigt `True`, sobald SSH antwortet):

```powershell
Test-NetConnection seals.ppc.at -Port 22 | Select-Object TcpTestSucceeded
```

Kommt der Server nach fünf Minuten nicht zurück: über die Konsole des VM-Anbieters anmelden und [fehlersuche.md](fehlersuche.md), Abschnitt „Server startet nicht“.

Ausschalten (statt neu starten), etwa vor einer Änderung an der VM:

```bash
sudo systemctl poweroff
```

## 3. Prüfung nach dem Neustart

Auf dem Server, der Reihe nach:

```bash
uptime
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql
systemctl is-active nginx apache2 sedat
systemctl is-active seal-api
chronyc tracking | grep -E 'Leap status|System time'
sudo nft list ruleset | head -5
sudo -u seal psql -d seal -c 'select 1;'
curl -sSI https://seals.ppc.at/ | head -1
curl -fsS https://seals.ppc.at/v1/health
df -h / /var/lib/seal
journalctl -b -p err --no-pager
```

Erwartet:

| Prüfung | Gut |
|---|---|
| `uptime` | wenige Minuten (beim Server-Neustart) |
| `systemctl --failed` | „0 loaded units listed“ |
| `systemctl is-active` (erste Zeile) | jede Zeile `active` |
| `systemctl is-active nginx apache2 sedat` | genau einer `active`, die anderen `inactive` |
| `chronyc tracking` | „Leap status: Normal“, „System time“ im Millisekundenbereich |
| `nft list ruleset` | beginnt mit `table inet filter` |
| `psql` | eine Zeile mit `1` |
| `curl … /` | `HTTP/2 200` (sedat: `503`, wenn `seal-api` nicht läuft) |
| `curl … /v1/health` | `"status":"healthy"` |
| `df -h` | unter 80 % belegt |
| `journalctl -b -p err` | keine neuen Fehler seit dem Start (einzelne Meldungen von Hardware-Treibern einer VM sind meist harmlos) |

Zusätzlich für den Eingang, der läuft:

```bash
sudo nginx -t
sudo apache2ctl configtest
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

nginx: „test is successful“; Apache: `Syntax OK`; sedat: erste Zeile `OK selftest`, alle Prüfungen `PASS`.

Vom Windows-PC (PowerShell), um zu sehen, was Kunden sehen:

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Erwartet: `200`. Zusätzlich `Invoke-RestMethod https://seals.ppc.at/v1/health` mit `status` = `healthy`.

Weicht etwas ab: [fehlersuche.md](fehlersuche.md).
