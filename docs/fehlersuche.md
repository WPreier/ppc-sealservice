# Fehlersuche

Stand 0.1.6 (10.12.2026). Gilt für einen Server, der nach [installation.md](installation.md) eingerichtet ist. Neu starten: [neustart.md](neustart.md).

Befehle auf dem Server sind Bash (als `admin`, mit `sudo`); Befehle auf dem Windows-PC sind PowerShell. **Bis D1** gibt es den Dienst `seal-api` noch nicht; Zeilen mit `seal-api` dann weglassen.

## Vorgehen in drei Schritten

1. **Was ist kaputt?** Schnellprüfung (unten) laufen lassen.
2. **Warum?** Das Log des betroffenen Dienstes lesen (Abschnitt „Logs“).
3. **Beheben**, dann die Schnellprüfung wiederholen. Den Fehler, die Ursache und die Lösung kurz notieren (Datum, Uhrzeit); bei Sicherheitsvorfällen gilt [SECURITY.md](../SECURITY.md).

## Schnellprüfung

```bash
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql nginx seal-api
df -h / /var/lib/seal
free -h
uptime
chronyc tracking | grep -E 'Leap status|System time'
curl -fsSI https://seals.ppc.at/ | head -1
curl -fsS http://127.0.0.1:8080/v1/gesund
journalctl -p err --since "1 hour ago" --no-pager
```

Vom Windows-PC (PowerShell):

```powershell
Resolve-DnsName seals.ppc.at
Test-NetConnection seals.ppc.at -Port 22
Test-NetConnection seals.ppc.at -Port 443
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

## Logs

Alle Dienste schreiben ins Journal von systemd.

| Was | Befehl |
|---|---|
| Ein Dienst, letzte 100 Zeilen | `journalctl -u seal-api -n 100 --no-pager` |
| Live mitlesen (Strg+C beendet) | `journalctl -u seal-api -f` |
| Seit einer Uhrzeit | `journalctl -u seal-api --since "2026-12-10 02:00" --no-pager` |
| Nur Fehler seit dem letzten Start | `journalctl -b -p err --no-pager` |
| Voriger Start (nach Absturz) | `journalctl -b -1 -n 200 --no-pager` |
| Zustand und letzte Meldungen eines Dienstes | `systemctl status seal-api --no-pager -l` |

Dienstnamen: `seal-api`, `nginx`, `postgresql@17-main` (die eigentliche Datenbank; `postgresql` ist nur die Hülle), `chrony`, `ssh`, `fail2ban`, `nftables`, `unattended-upgrades`, `certbot`.

Weitere Logdateien:

| Datei | Inhalt |
|---|---|
| `/var/log/nginx/access.log`, `/var/log/nginx/error.log` | Anfragen und Fehler von nginx |
| `/var/log/postgresql/postgresql-17-main.log` | PostgreSQL |
| `/var/log/letsencrypt/letsencrypt.log` | Zertifikat (certbot) |
| `/var/log/unattended-upgrades/unattended-upgrades.log` | automatische Updates |
| `/var/log/apt/history.log` | alle Paketänderungen |
| `/var/log/fail2ban.log` | gesperrte Adressen |

Mehr Ausgaben von `seal-api` (ab D1): in `/etc/seal/seal.env` `RUST_LOG=debug` setzen, `sudo systemctl restart seal-api`, nach der Suche wieder auf `info` zurückstellen.

## Typische Fehler

### SSH: Anmeldung klappt nicht

| Meldung (PowerShell) | Ursache und Lösung |
|---|---|
| `Connection timed out` | Server aus, Firewall des VM-Anbieters oder nftables. `Test-NetConnection seals.ppc.at -Port 22` prüfen; über die Konsole des Anbieters anmelden. |
| `Connection refused` | `ssh` läuft nicht. An der Konsole: `sudo systemctl status ssh`, `sudo sshd -t`. |
| `Permission denied (publickey)` | Falscher Schlüssel oder Benutzer. Mit `ssh -v admin@seals.ppc.at` sehen, welcher Schlüssel angeboten wird; an der Konsole `~/.ssh/authorized_keys` und `AllowUsers` in `/etc/ssh/sshd_config.d/10-ppc.conf` prüfen. |
| hängt nach vielen Fehlversuchen | fail2ban hat die eigene Adresse gesperrt. An der Konsole: `sudo fail2ban-client status sshd`, dann `sudo fail2ban-client set sshd unbanip IP-ADRESSE`. |
| `REMOTE HOST IDENTIFICATION HAS CHANGED` | Server neu installiert. Alten Eintrag löschen: `ssh-keygen -R seals.ppc.at` (PowerShell). Nur wenn die Neuinstallation bekannt ist, sonst als möglichen Angriff behandeln. |

### Webseite nicht erreichbar

```bash
sudo nginx -t
systemctl status nginx --no-pager -l
sudo ss -tlnp | grep -E ':80|:443|:8080'
sudo tail -n 50 /var/log/nginx/error.log
sudo nft list ruleset
```

| Befund | Lösung |
|---|---|
| `nginx -t` meldet Fehler | Zeile laut Meldung in `/etc/nginx/sites-available/seals.ppc.at` korrigieren, dann `sudo systemctl reload nginx`. |
| `bind() to 0.0.0.0:80 failed (98: Address already in use)` | Anderes Programm (z. B. `apache2`) belegt den Port: `sudo ss -tlnp` zeigt es; entfernen mit `sudo apt purge apache2`. |
| `502 Bad Gateway` | nginx läuft, `seal-api` nicht. `systemctl status seal-api`, Log lesen (siehe unten). |
| `504 Gateway Time-out` | `seal-api` antwortet zu langsam; meist hängt die Datenbank. PostgreSQL prüfen. |
| Zeitüberschreitung von außen, lokal geht `curl http://127.0.0.1/` | Firewall: Port 80/443 fehlt in `/etc/nftables.conf` oder in der Firewall des VM-Anbieters. |
| `Resolve-DnsName` liefert falsche oder keine Adresse | DNS-Eintrag `seals.ppc.at` beim Domain-Anbieter korrigieren. |

### Zertifikat abgelaufen oder Erneuerung scheitert

```bash
sudo certbot certificates
systemctl list-timers certbot.timer --no-pager
sudo certbot renew --dry-run
sudo tail -n 50 /var/log/letsencrypt/letsencrypt.log
```

Häufige Ursachen: Port 80 von außen gesperrt (Let's Encrypt prüft über HTTP), DNS zeigt nicht auf den Server, nginx-Datei von Hand so geändert, dass `/.well-known/acme-challenge/` nicht mehr ausgeliefert wird. Nach der Korrektur: `sudo certbot renew`, dann `sudo systemctl reload nginx`.

### `seal-api` startet nicht (ab D1)

```bash
systemctl status seal-api --no-pager -l
journalctl -u seal-api -n 100 --no-pager
ls -l /usr/local/bin/seal-api /etc/seal/seal.env
sudo -u seal test -w /var/lib/seal && echo schreibbar
```

| Befund | Lösung |
|---|---|
| `status=203/EXEC` | Programm fehlt oder ist nicht ausführbar: neu bauen und `sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api`. |
| `Failed to load environment files` | `/etc/seal/seal.env` fehlt oder hat falsche Rechte: `sudo chown root:seal /etc/seal/seal.env`, `sudo chmod 640 /etc/seal/seal.env`. |
| `Permission denied` beim Schreiben | Rechte am Datenverzeichnis: `sudo chown -R seal:seal /var/lib/seal`. |
| `Address already in use` | Port 8080 belegt: `sudo ss -tlnp \| grep 8080`. |
| Fehler zur Datenbank (`connection refused`, `role "seal" does not exist`) | Siehe PostgreSQL. |
| `start request repeated too quickly` | Dienst ist mehrmals abgestürzt. Ursache im Log suchen, dann `sudo systemctl reset-failed seal-api` und `sudo systemctl start seal-api`. |
| Startet, stürzt aber mit `SIGSYS` ab | Ein Systemaufruf wird von `SystemCallFilter` in der Einheit blockiert. Zur Probe die Zeile auskommentieren, `sudo systemctl daemon-reload`, neu starten und den Fall melden. |

### PostgreSQL

```bash
systemctl status postgresql@17-main --no-pager -l
pg_lsclusters
sudo tail -n 50 /var/log/postgresql/postgresql-17-main.log
sudo -u seal psql -d seal -c 'select 1;'
sudo -u postgres psql -c "select datname, numbackends from pg_stat_database where datname='seal';"
```

| Befund | Lösung |
|---|---|
| Cluster `down` in `pg_lsclusters` | `sudo systemctl start postgresql@17-main`, Log lesen. |
| `No space left on device` | Platte voll, siehe unten. |
| `role "seal" does not exist` / `database "seal" does not exist` | Abschnitt 8 von [installation.md](installation.md) wiederholen (`createuser`, `createdb`). |
| `Peer authentication failed` | Befehl nicht als Systembenutzer `seal` ausgeführt (`sudo -u seal …`). |

### Platte voll

```bash
df -h
sudo du -xh --max-depth=1 / 2>/dev/null | sort -h | tail -n 15
sudo journalctl --disk-usage
sudo journalctl --vacuum-size=500M
sudo apt clean
du -sh ~/ppc-sealservice/target
```

Das Bauverzeichnis `~/ppc-sealservice/target` kann mehrere GB groß werden; löschen mit `cargo clean` im Projektordner ist gefahrlos. **Nie** etwas unter `/var/lib/seal` oder `/var/lib/postgresql` von Hand löschen: Dort liegen das Log und die Kacheln, die unveränderlich und 7 Jahre aufzubewahren sind.

### Uhr geht falsch

```bash
chronyc tracking
chronyc sources -v
timedatectl
```

| Befund | Lösung |
|---|---|
| `Leap status: Not synchronised`, alle Quellen mit `?` | Ausgehendes NTP (UDP 123) wird beim VM-Anbieter gesperrt, oder DNS geht nicht. `sudo systemctl restart chrony`; Erreichbarkeit mit `chronyc -N sources` prüfen. |
| große Abweichung nach dem Start | Einmalig sofort stellen: `sudo chronyc makestep`. |
| `NTP service: inactive` in `timedatectl` | chrony läuft nicht: `sudo systemctl enable --now chrony`. |

Ab D1 gilt: Bei mehr als einer Sekunde Abweichung keine Checkpoints oder Siegel erzeugen lassen, bis die Uhr stimmt.

### Updates hängen oder fehlen

```bash
sudo dpkg --configure -a
sudo apt -f install
sudo apt update
sudo tail -n 50 /var/log/unattended-upgrades/unattended-upgrades.log
systemctl list-timers apt-daily-upgrade.timer --no-pager
```

`Could not get lock /var/lib/dpkg/lock-frontend`: Ein anderes `apt` (oft das automatische Update) läuft gerade. Einige Minuten warten, mit `ps aux | grep -E 'apt|dpkg'` nachsehen; die Sperrdatei nicht von Hand löschen.

### Bauen oder Tests scheitern

```bash
cd ~/ppc-sealservice
git status
git log --oneline -3
rustc --version
rustup update stable
cargo clean
cargo test --locked --workspace
```

| Befund | Lösung |
|---|---|
| `requires rustc 1.88` oder neuer | `rustup update stable`. |
| `the lock file needs to be updated but --locked was passed` | Lokale Änderungen an `Cargo.toml`: `git status`, mit `git checkout -- .` verwerfen. |
| `linker cc not found` | `sudo apt install -y build-essential`. |
| `ci/version.sh` meldet `FEHLER` | Versionsnummern in Cargo.toml, Cargo.lock, CHANGELOG und README stimmen nicht überein; siehe [versionierung.md](versionierung.md). Auf dem Server nichts ändern, sondern einen sauberen Stand holen (`git checkout main`, `git pull`). |
| Test schlägt auf `main` fehl | Prüfen, ob die CI auf GitHub für denselben Commit auch rot ist (Actions-Seite des Repositorys); dann ist es ein Fehler im Code, nicht im Server. |

### Server startet nicht

Über die Konsole des VM-Anbieters anmelden.

* Bleibt beim Start in der „emergency mode“-Shell stehen: `journalctl -xb` zeigt die Ursache, oft ein falscher Eintrag in `/etc/fstab`. Korrigieren, dann `systemctl reboot`.
* Nach einem Kernel-Update: im GRUB-Menü „Advanced options for Debian“ den vorigen Kernel wählen.
* Bleibt SSH nach dem Start gesperrt: `sudo nft flush ruleset` öffnet die Firewall bis zum nächsten Start; dann `/etc/nftables.conf` korrigieren und `sudo nft -c -f /etc/nftables.conf` prüfen.

## Hilfe holen

Vor einer Meldung diese Angaben sammeln (die Ausgabe enthält keine Geheimnisse, aber vor dem Weitergeben durchlesen):

```bash
{ date; uname -a; cat /etc/debian_version; uptime; systemctl --failed --no-pager; df -h; free -h; journalctl -b -p err -n 50 --no-pager; journalctl -u seal-api -n 100 --no-pager; } > ~/diagnose.txt 2>&1
```

Datei auf den Windows-PC holen (PowerShell):

```powershell
scp admin@seals.ppc.at:diagnose.txt $env:USERPROFILE\Desktop\diagnose.txt
```

Sicherheitslücken bitte nicht öffentlich melden, sondern wie in [SECURITY.md](../SECURITY.md) beschrieben.
