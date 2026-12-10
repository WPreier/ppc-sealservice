# Neustart

Stand 0.1.6 (10.12.2026). Gilt für einen Server, der nach [installation.md](installation.md) eingerichtet ist. Bei Problemen: [fehlersuche.md](fehlersuche.md).

Befehle auf dem Server sind Bash (als `admin`, mit `sudo`); Befehle auf dem Windows-PC sind PowerShell. `admin` steht für den Verwaltungsbenutzer.

**Bis D1:** Den Dienst `seal-api` gibt es noch nicht. Alle Zeilen mit `seal-api` gelten erst, wenn er installiert ist; vorher weglassen.

## Anmelden

PowerShell auf dem Windows-PC:

```powershell
ssh admin@seals.ppc.at
```

## Wann neu starten?

| Anlass | Was neu starten |
|---|---|
| Neue Version von `seal-api` eingespielt, `/etc/seal/seal.env` geändert | nur `seal-api` (Abschnitt 1) |
| nginx-Konfiguration geändert, neues Zertifikat | nginx neu laden (Abschnitt 1) |
| Dienst hängt oder antwortet nicht | den betroffenen Dienst (Abschnitt 1), erst danach den Server |
| Kernel-, systemd- oder glibc-Update, Datei `/run/reboot-required` vorhanden | ganzer Server (Abschnitt 2) |

Ob ein Neustart des Servers fällig ist:

```bash
ls /run/reboot-required 2>/dev/null
cat /run/reboot-required.pkgs 2>/dev/null
sudo needrestart -r l
```

Gibt es `/run/reboot-required` nicht und meldet `needrestart` keine veralteten Kernel, reicht der Neustart einzelner Dienste.

**Zeitpunkt:** Nicht zwischen 02:00 und 03:30 (Wiener Zeit) neu starten; um 02:30 entsteht das Tagessiegel (ab D1). Ein Neustart dauert bei einer VM üblicherweise unter einer Minute; Kunden sehen in dieser Zeit Fehler und wiederholen ihre Anfragen.

## 1. Einzelne Dienste neu starten

```bash
sudo systemctl restart seal-api
sudo systemctl reload nginx
```

`reload` lädt bei nginx nur die Konfiguration neu, ohne offene Verbindungen zu trennen. Vorher immer prüfen:

```bash
sudo nginx -t
```

Weitere Dienste, nur bei Bedarf:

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
ssh -t admin@seals.ppc.at "sudo systemctl reboot"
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
systemctl is-active ssh nftables fail2ban chrony postgresql nginx
systemctl is-active seal-api
chronyc tracking | grep -E 'Leap status|System time'
sudo nft list ruleset | head -5
sudo -u seal psql -d seal -c 'select 1;'
curl -fsSI https://seals.ppc.at/ | head -1
curl -fsS https://seals.ppc.at/v1/gesund
df -h / /var/lib/seal
journalctl -b -p err --no-pager
```

Erwartet:

| Prüfung | Gut |
|---|---|
| `uptime` | wenige Minuten (beim Server-Neustart) |
| `systemctl --failed` | „0 loaded units listed“ |
| `systemctl is-active` | jede Zeile `active` |
| `chronyc tracking` | „Leap status: Normal“, „System time“ im Millisekundenbereich |
| `nft list ruleset` | beginnt mit `table inet filter` |
| `psql` | eine Zeile mit `1` |
| `curl … /` | `HTTP/2 200` |
| `curl … /v1/gesund` (ab D1) | Antwort ohne Fehler |
| `df -h` | unter 80 % belegt |
| `journalctl -b -p err` | keine neuen Fehler seit dem Start (einzelne Meldungen von Hardware-Treibern einer VM sind meist harmlos) |

Vom Windows-PC (PowerShell), um zu sehen, was Kunden sehen:

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Erwartet: `200`. Ab D1 zusätzlich `https://seals.ppc.at/v1/gesund`.

Weicht etwas ab: [fehlersuche.md](fehlersuche.md).
