# Fehlersuche

*English: [fehlersuche.md](en/fehlersuche.md)*

Stand 0.4.2 (23.12.2026). Gilt für einen Server, der nach [installation.md](installation.md) eingerichtet ist. Neu starten: [neustart.md](neustart.md).

Befehle auf dem Server sind Bash (als `sealsadmin`, mit `sudo`); Befehle auf dem Windows-PC sind PowerShell. Den Dienst `seal-api` gibt es ab Version 0.2.0; auf einem Server, auf dem er noch nicht eingerichtet ist (Abschnitt 10 der Installation), Zeilen mit `seal-api` weglassen.

## Vorgehen in drei Schritten

1. **Was ist kaputt?** Schnellprüfung (unten) laufen lassen.
2. **Warum?** Das Log des betroffenen Dienstes lesen (Abschnitt „Logs“).
3. **Beheben**, dann die Schnellprüfung wiederholen. Den Fehler, die Ursache und die Lösung kurz notieren (Datum, Uhrzeit); bei Sicherheitsvorfällen gilt [SECURITY.md](../SECURITY.md).

## Schnellprüfung

```bash
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql seal-api
systemctl is-active nginx apache2 sedat
df -h / /var/lib/seal
free -h
uptime
chronyc tracking | grep -E 'Leap status|System time'
curl -sSI https://seals.ppc.at/ | head -1
curl -fsS http://127.0.0.1:8092/v1/health
journalctl -p err --since "1 hour ago" --no-pager
```

Von `nginx`, `apache2` und `sedat` muss **genau einer** `active` sein (der Eingang, siehe [installation.md](installation.md), Abschnitt 9). Bei sedat zusätzlich:

```bash
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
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
| Nur Warnungen und Fehler | `journalctl -u sedat -p warning -n 100 --no-pager` |
| Nur Fehler seit dem letzten Start | `journalctl -b -p err --no-pager` |
| Voriger Start (nach Absturz) | `journalctl -b -1 -n 200 --no-pager` |
| Zustand und letzte Meldungen eines Dienstes | `systemctl status seal-api --no-pager -l` |

Dienstnamen: `seal-api`, `nginx`, `apache2`, `sedat`, `postgresql@17-main` (die eigentliche Datenbank; `postgresql` ist nur die Hülle), `chrony`, `ssh`, `fail2ban`, `nftables`, `unattended-upgrades`, `certbot`.

Weitere Logdateien:

| Datei | Inhalt |
|---|---|
| `/var/log/nginx/access.log`, `/var/log/nginx/error.log` | Anfragen und Fehler von nginx |
| `/var/log/apache2/seals-access.log`, `/var/log/apache2/seals-error.log` | Anfragen und Fehler von Apache für `seals.ppc.at` |
| `/var/log/apache2/error.log` | Start und Konfiguration von Apache |
| `/var/lib/sedat/audit.jsonl` | sedat: Sicherheitsereignisse als JSON-Zeilen (`startup`, `config_reload`, `ip_ban`, `ip_unban`, `admin_auth_fail` …) |
| `/var/log/postgresql/postgresql-17-main.log` | PostgreSQL |
| `/var/log/letsencrypt/letsencrypt.log` | Zertifikat (certbot) |
| `/var/log/unattended-upgrades/unattended-upgrades.log` | automatische Updates |
| `/var/log/apt/history.log` | alle Paketänderungen |
| `/var/log/fail2ban.log` | gesperrte Adressen |

sedat schreibt jede weitergeleitete Anfrage mit einer `request_id` ins Journal und gibt dieselbe ID im Antwortkopf `x-request-id` zurück. Meldet ein Kunde einen Fehler mit dieser ID, findet man die Zeile mit `journalctl -u sedat --no-pager | grep ID`.

Letzte Sicherheitsereignisse von sedat lesbar:

```bash
sudo tail -n 20 /var/lib/sedat/audit.jsonl
```

Mehr Ausgaben: bei `seal-api` in `/etc/seal/seal.env` `RUST_LOG=debug` setzen und `sudo systemctl restart seal-api`; bei sedat in `/etc/sedat/sedat.toml` unter `[logging]` `level = "debug"` setzen und neu laden (`echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`). Nach der Suche jeweils wieder auf `info` zurückstellen.

Die Meldungen von `seal-api` im Journal sind Deutsch oder Englisch, je nach `SEAL_SPRACHE` in `/etc/seal/seal.env`; unten stehen die deutschen. Bei anderer Sprache `SEAL_SPRACHE=de` setzen und neu starten.

## Typische Fehler

### SSH: Anmeldung klappt nicht

| Meldung (PowerShell) | Ursache und Lösung |
|---|---|
| `Connection timed out` | Server aus, Firewall des VM-Anbieters oder nftables. `Test-NetConnection seals.ppc.at -Port 22` prüfen; über die Konsole des Anbieters anmelden. |
| `Connection refused` | `ssh` läuft nicht. An der Konsole: `sudo systemctl status ssh`, `sudo sshd -t`. |
| `Permission denied (publickey)` | Falscher Schlüssel oder Benutzer. Mit `ssh -v sealsadmin@seals.ppc.at` sehen, welcher Schlüssel angeboten wird; an der Konsole `~/.ssh/authorized_keys` und `AllowUsers` in `/etc/ssh/sshd_config.d/10-ppc.conf` prüfen. |
| hängt nach vielen Fehlversuchen | fail2ban hat die eigene Adresse gesperrt. An der Konsole: `sudo fail2ban-client status sshd`, dann `sudo fail2ban-client set sshd unbanip IP-ADRESSE`. |
| `REMOTE HOST IDENTIFICATION HAS CHANGED` | Server neu installiert. Alten Eintrag löschen: `ssh-keygen -R seals.ppc.at` (PowerShell). Nur wenn die Neuinstallation bekannt ist, sonst als möglichen Angriff behandeln. |

### Webseite nicht erreichbar (alle Eingänge)

```bash
systemctl is-active nginx apache2 sedat
sudo ss -tlnp | grep -E ':80 |:443 |:8092 |:8088 '
sudo nft list ruleset
```

| Befund | Lösung |
|---|---|
| Kein Eingang `active` | Den eingerichteten Eingang starten (`sudo systemctl start nginx`, `apache2` oder `sedat`) und dessen Abschnitt unten lesen. |
| Zwei Eingänge `active`, einer meldet `Address already in use` | Nur einer darf Port 80/443 belegen. Den falschen abschalten: `sudo systemctl disable --now apache2` (bzw. `nginx`, `sedat`). Nach `apt install apache2` startet Debian Apache sofort von selbst, auch wenn nginx schon läuft. |
| `ss` zeigt Port 80/443 von einem unbekannten Programm | Name steht in der Spalte `users:`; das Programm abschalten oder entfernen. |
| Zeitüberschreitung von außen, lokal geht `curl -k https://127.0.0.1/` | Firewall: Port 80/443 fehlt in `/etc/nftables.conf` oder in der Firewall des VM-Anbieters. |
| `Resolve-DnsName` liefert falsche oder keine Adresse | DNS-Eintrag `seals.ppc.at` beim Domain-Anbieter korrigieren. |
| `502 Bad Gateway` (nginx, Apache) oder `503 … all upstreams down` (sedat) | Der Eingang läuft, `seal-api` nicht. Abschnitt „`seal-api` startet nicht“. |
| `504 Gateway Time-out` | `seal-api` antwortet zu langsam; meist hängt die Datenbank. PostgreSQL prüfen. |

### nginx

```bash
sudo nginx -t
systemctl status nginx --no-pager -l
sudo tail -n 50 /var/log/nginx/error.log
```

| Befund | Lösung |
|---|---|
| `nginx -t` meldet Fehler | Zeile laut Meldung in `/etc/nginx/sites-available/seals.ppc.at` korrigieren, dann `sudo systemctl reload nginx`. Zum Vergleich: [`deploy/nginx/seals.ppc.at`](../deploy/nginx/seals.ppc.at). |
| `bind() to 0.0.0.0:80 failed (98: Address already in use)` | Anderer Eingang läuft noch (siehe oben). |
| `403 Forbidden` oder `404` auf `/` | Portal nicht veröffentlicht: `ls /var/www/seals/de/index.html`; fehlt sie, als `sealsadmin` in `/opt/ppc-sealservice` `cargo run --locked --release -p portal-build`, dann `sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist`. |
| Portal ohne Gestaltung (nur schwarzer Text) | CSS blockiert oder fehlt: im Browser (F12, Konsole) nach „Content Security Policy“ suchen; `curl -sSI https://seals.ppc.at/assets/portal.css` muss `200` und `text/css` zeigen. Bei nginx muss `/etc/nginx/snippets/ppc-seal-portal.conf` dem Stand in `deploy/nginx/` entsprechen. |
| sedat: `503` auf `/`, API geht | Seda liefert die Site `ppcseal` nicht: `systemctl status seda`, `curl -sSI http://127.0.0.1:8094/de/`. Fehlt der Block aus `deploy/seda/ppc-seal.toml` in `/etc/seda/seda.toml`, ergänzen und `sudo systemctl restart seda` (neue Site braucht Neustart). `journalctl -u seda -n 50` zeigt Fehler beim Laden, etwa Verknüpfungen (Symlinks) in `/var/www/seals`. |
| `seal-portal-veroeffentlichen`: „Befehl nicht gefunden“ | Skript noch nicht installiert (neu seit 0.3.0): in `/opt/ppc-sealservice` `sudo install -m 755 deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen`. |
| `package(s) portal-build not found in workspace` | Quellstand vor 0.4.0 (dort hieß das Programm `portal-bau`): neue Version holen, [installation.md](installation.md), Abschnitt 12. |
| `seal-portal-veroeffentlichen`: „portal/dist/… fehlt“ | Portal nicht gebaut: `cargo run --locked --release -p portal-build` als `sealsadmin` in `/opt/ppc-sealservice`. Meldet `portal-build` „texts/en.toml passt nicht zu texts/de.toml“, fehlt in einer Sprache ein Text (Ausgabe nennt die Schlüssel). |
| `security.txt` abgelaufen (Prüfwerkzeuge melden „expired“) | Portal neu bauen und veröffentlichen (Abschnitt 10a in [installation.md](installation.md)); `Expires` liegt dann wieder 180 Tage in der Zukunft. |
| `connect() failed (111: Connection refused) while connecting to upstream` | `seal-api` läuft nicht oder lauscht nicht auf `127.0.0.1:8092`: `systemctl status seal-api`, `sudo ss -tlnp \| grep 8092`. |
| `cannot load certificate "/etc/letsencrypt/live/seals.ppc.at/fullchain.pem"` | Zertifikat fehlt; nginx startet erst danach. Zertifikat holen wie in [installation.md](installation.md), Abschnitt 9A (nginx vorher stoppen). |
| `unknown directive "http2"` | nginx älter als 1.25.1 (nicht Debian 13). Zeile `http2 on;` löschen und `listen 443 ssl http2;` schreiben. |
| Kunde bekommt `429 Too Many Requests` | Ratenbegrenzung (20/s je IP, Spitze 40). Bei berechtigtem Bedarf `rate=` in `limit_req_zone` erhöhen, `sudo nginx -t`, `sudo systemctl reload nginx`. |

### Apache

```bash
sudo apache2ctl configtest
systemctl status apache2 --no-pager -l
sudo apache2ctl -S
sudo apache2ctl -M | grep -E 'proxy|ssl|headers|rewrite'
sudo tail -n 50 /var/log/apache2/error.log
sudo tail -n 50 /var/log/apache2/seals-error.log
```

`apache2ctl -S` zeigt, welche Datei für welchen Namen und Port zuständig ist; für `seals.ppc.at` muss `seals.ppc.at.conf` bei Port 80 **und** 443 erscheinen. Taucht zusätzlich `seals.ppc.at-le-ssl.conf` auf (Rest einer Einrichtung vor 0.1.12), siehe [installation.md](installation.md), Abschnitt 12, „Umstellung auf die vollständigen Konfigurationen“.

| Befund | Lösung |
|---|---|
| `Invalid command 'ProxyPass'` oder `'Header'` | Modul fehlt: `sudo a2enmod proxy proxy_http headers ssl rewrite http2`, dann `sudo systemctl restart apache2`. |
| `Invalid command 'SSLEngine'` | `sudo a2enmod ssl`, `sudo systemctl restart apache2`. |
| Statt der Platzhalterseite erscheint „Apache2 Debian Default Page“ | Standardseite noch aktiv: `sudo a2dissite 000-default`, `sudo a2ensite seals.ppc.at`, `sudo systemctl reload apache2`. |
| `AH00072: make_sock: could not bind to address [::]:80` | Anderer Eingang läuft noch (siehe oben). |
| `AH00558: Could not reliably determine the server's fully qualified domain name` | Nur ein Hinweis. Abstellen mit `echo "ServerName seals.ppc.at" \| sudo tee /etc/apache2/conf-available/servername.conf`, `sudo a2enconf servername`, `sudo systemctl reload apache2`. |
| `503 Service Unavailable` mit `AH01114: failed to make connection to backend` | `seal-api` läuft nicht: `systemctl status seal-api`. |
| `SSLCertificateFile: file '/etc/letsencrypt/live/seals.ppc.at/fullchain.pem' does not exist` | Zertifikat fehlt; Apache startet erst danach. `sudo systemctl stop apache2`, Zertifikat holen wie in [installation.md](installation.md), Abschnitt 9B, dann `sudo systemctl start apache2`. |
| `Protocols h2` ohne Wirkung, nur HTTP/1.1 | `sudo a2enmod http2`; mit `mpm_prefork` (z. B. nach Installation von PHP) gibt es kein HTTP/2: `sudo a2dismod mpm_prefork`, `sudo a2enmod mpm_event`. |

### sedat

```bash
systemctl status sedat --no-pager -l
journalctl -u sedat -n 100 --no-pager
sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --validate
echo status | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
echo ready | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
echo upstreams | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
echo bans | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
curl -sS -H 'Host: seals.ppc.at' http://127.0.0.1:8088/v1/health
```

Die Befehle am Verwaltungs-Socket: `health` (lebt der Prozess), `ready` (bereit, keine Abweichung seit dem Start), `selftest` (alle Prüfungen mit `PASS`/`FAIL`), `status`, `upstreams` (Zustand von `seal-api`), `bans` und `unban IP` (Sperren), `cert` (Zertifikat), `reload`. Über `127.0.0.1:8088` lässt sich sedat lokal ohne TLS ansprechen.

| Befund | Lösung |
|---|---|
| `--validate` meldet einen Fehler mit Zeilennummer | Zeile in `/etc/sedat/sedat.toml` korrigieren; zum Vergleich [`deploy/sedat/sedat.toml`](../deploy/sedat/sedat.toml) und [sedat docs/CONFIG.md](https://github.com/WPreier/sedat/blob/main/docs/CONFIG.md). sedat startet mit fehlerhafter Konfiguration absichtlich nicht. |
| `schema_version` passt nicht | Neue sedat-Version erwartet ein neues Format: `sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --migrate-config`, dann `--validate`. |
| `systemctl start sedat` hängt und bricht nach einiger Zeit ab | sedat meldet sich bei systemd nicht bereit (`Type=notify`), meist weil er vorher abbricht. Ursache im Journal; häufig Zertifikat oder Socket (nächste Zeilen). |
| `Permission denied` beim Zertifikat | Rechte: `sudo chown root:sedat /etc/sedat/tls/*.pem`, `sudo chmod 640 /etc/sedat/tls/*.pem`, Verzeichnis `/etc/sedat/tls` mit `750 root:sedat`. |
| Fehler beim Anlegen von `admin.sock` oder `audit.jsonl` | `/var/lib/sedat` gehört nicht `sedat`: `sudo chown -R sedat:sedat /var/lib/sedat`. Prüfen, ob die Ergänzung `/etc/systemd/system/sedat.service.d/override.conf` vorhanden ist (sonst ordnet systemd das Verzeichnis bei jedem Start root zu), dann `sudo systemctl daemon-reload` und `sudo systemctl restart sedat`. |
| `Address already in use` für `:80`/`:443` | Anderer Eingang läuft noch (siehe oben). |
| `socat: … No such file or directory` | sedat läuft nicht, oder `admin_socket` in der Konfiguration zeigt woandershin. |
| `selftest` meldet `FAIL restart_required` | Eine Änderung braucht einen Neustart statt Reload: `sudo systemctl restart sedat` (siehe [neustart.md](neustart.md)). |
| `ready` meldet `ERR not_ready` | Die laufende Konfiguration weicht vom Start ab; Neustart. |
| `400` auf `/v1/…` und `/log/…`, `seal-api` direkt antwortet richtig | sedat sendet das PROXY-Protokoll oder kürzt den Pfad: in den API-Routen fehlen `proxy_protocol_outbound = "off"` und `strip_prefix = false` (sedat ab 0.3.3, PPC-Seal ab 0.4.2): `sudo bash deploy/sedat/seal-sedat-block uebernehmen`. |
| `upstream health: down` im Journal, Antwort `503 all upstreams down` | `seal-api` läuft nicht oder `/v1/health` antwortet nicht mit 2xx (z. B. `503`, weil die Datenbank nicht erreichbar ist): `curl -sS http://127.0.0.1:8092/v1/health`. |
| Kunde bekommt `429 Too Many Requests` | Ratenbegrenzung greift (100/s je IP, Route 20/s). Bei berechtigtem Bedarf `rate_limit_per_ip` in der Konfiguration erhöhen und neu laden. |
| Kunde bekommt keine Antwort mehr, `bans` listet seine IP | Gesperrt nach wiederholten Verstößen (10 min, verlängert sich bei weiteren Anfragen). Aufheben: `echo "unban IP-ADRESSE" \| sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`. |
| Prozess wird von systemd beendet, `status=9/KILL` oder `oom-kill` | Speichergrenze `MemoryMax=512M` der Einheit erreicht. `max_connections` senken oder Grenze anheben (Formel in [sedat docs/OPERATIONS.md](https://github.com/WPreier/sedat/blob/main/docs/OPERATIONS.md)). |
| Prozess stirbt mit `SIGSYS` | seccomp blockiert einen Systemaufruf. Zur Probe in `[hardening]` `seccomp = "off"`, Neustart, und den Fall im sedat-Repository melden. |

### Zertifikat abgelaufen oder Erneuerung scheitert

```bash
sudo certbot certificates
systemctl list-timers certbot.timer --no-pager
sudo certbot renew --dry-run
sudo tail -n 50 /var/log/letsencrypt/letsencrypt.log
```

Prüfen, welches Zertifikat der Eingang wirklich ausliefert (Ablaufdatum):

```bash
echo | openssl s_client -connect seals.ppc.at:443 -servername seals.ppc.at 2>/dev/null | openssl x509 -noout -subject -enddate
```

Häufige Ursachen und Lösungen:

* **Alle:** Port 80 von außen gesperrt (Let's Encrypt prüft über HTTP), oder DNS zeigt nicht auf den Server.
* **nginx, Apache:** Erneuert wird über `webroot`. In `/etc/letsencrypt/renewal/seals.ppc.at.conf` müssen `authenticator = webroot`, `webroot_path = /var/www/letsencrypt` und `renew_hook = systemctl reload nginx` (bzw. `apache2`) stehen; fehlen sie, den `certbot reconfigure`-Befehl aus [installation.md](installation.md), Abschnitt 9A/9B, wiederholen. Prüfen, ob der ACME-Pfad erreichbar ist: `echo test | sudo tee /var/www/letsencrypt/.well-known/acme-challenge/probe`, dann von außen `http://seals.ppc.at/.well-known/acme-challenge/probe` aufrufen (muss `test` zeigen), Datei wieder löschen.
* **sedat:** certbot muss sedat für die Erneuerung stoppen. In `/etc/letsencrypt/renewal/seals.ppc.at.conf` müssen `authenticator = standalone`, `pre_hook = systemctl stop sedat`, `post_hook = systemctl start sedat` und `renew_hook = /usr/local/bin/sedat-zertifikat` stehen. Fehlen sie, den `certbot certonly`-Befehl aus [installation.md](installation.md), Abschnitt 9C, wiederholen.
* **sedat liefert nach der Erneuerung noch das alte Zertifikat:** Hook von Hand ausführen und neu laden: `sudo /usr/local/bin/sedat-zertifikat`, dann `echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`. Die Antwort enthält `tls=swapped`.
* **sedat startet nach einer Erneuerung nicht mehr:** certbot hat sedat gestoppt, aber der Start scheiterte. `sudo systemctl start sedat` und das Journal lesen.

### `seal-api` startet nicht

```bash
systemctl status seal-api --no-pager -l
journalctl -u seal-api -n 100 --no-pager
ls -l /usr/local/bin/seal-api /etc/seal/seal.env
sudo ls -l /etc/seal/signatur.key
seal-api version
sudo -u seal test -w /var/lib/seal && echo schreibbar
```

`Unit seal-api.service could not be found` heißt: Abschnitt 10 der [Installation](installation.md) wurde noch nicht ausgeführt.

| Befund | Lösung |
|---|---|
| `status=203/EXEC` | Programm fehlt oder ist nicht ausführbar: neu bauen und `sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api`. |
| `Failed to load environment files` | `/etc/seal/seal.env` fehlt oder hat falsche Rechte: `sudo chown root:seal /etc/seal/seal.env`, `sudo chmod 640 /etc/seal/seal.env`. |
| `Permission denied` beim Schreiben | Rechte am Datenverzeichnis: `sudo chown -R seal:seal /var/lib/seal`. |
| `Address already in use` oder `Adresse 127.0.0.1:8092 nicht verfügbar` | Port 8092 belegt: `sudo ss -tlnp \| grep 8092`. Läuft `seal-api` schon von Hand (z. B. in einer anderen SSH-Sitzung), dort beenden. Es darf nur **ein** `seal-api` je Datenbank laufen. |
| `Schlüsseldatei … nicht lesbar` | `/etc/seal/signatur.key` fehlt: anlegen wie in [installation.md](installation.md), Abschnitt 10. **Nur beim allerersten Einrichten** neu erzeugen; gab es schon eine, die Sicherung zurückspielen (`sudo install -m 600 -o root -g root SICHERUNG /etc/seal/signatur.key`), sonst passen die neuen Checkpoints nicht zu den veröffentlichten Schlüsseln. |
| `status=243/CREDENTIALS` | systemd kann `/etc/seal/signatur.key` für `LoadCredential` nicht lesen (fehlt oder ist ein Verzeichnis). Wie in der Zeile davor. |
| `Schlüsseldatei …: unbekannte Zeile` oder `nicht 32 Bytes` | Datei beschädigt oder von Hand geändert: Sicherung zurückspielen. |
| `Checkpoint …/… passt nicht zu den Einträgen. Nicht starten, Fehlersuche!` | Die Datenbank wurde an `seal-api` vorbei verändert oder aus einer unpassenden Sicherung zurückgespielt. **Nicht** die Tabellen leeren und nichts löschen; Dienst gestoppt lassen, `journalctl -u seal-api -n 100` und eine Diagnose (Abschnitt „Diagnose sammeln“) an Wolfgang Preier. |
| `Log …: Lücke vor Index …` | Wie in der Zeile davor. |
| `Datenbank: …` (`connection refused`, `No such file or directory`, `role "seal" does not exist`, `Peer authentication failed`) | Siehe PostgreSQL. `SEAL_DATENBANK` in `/etc/seal/seal.env` muss `postgresql://seal@/seal?host=/run/postgresql` sein. |
| `start request repeated too quickly` | Dienst ist mehrmals abgestürzt. Ursache im Log suchen, dann `sudo systemctl reset-failed seal-api` und `sudo systemctl start seal-api`. |
| Startet, stürzt aber mit `SIGSYS` ab | Ein Systemaufruf wird von `SystemCallFilter` in der Einheit blockiert. Zur Probe die Zeile auskommentieren, `sudo systemctl daemon-reload`, neu starten und den Fall melden. |

### Kunden bekommen Fehler von der API

Die Antwort enthält `{"error": "…", "code": "…"}` mit dem Grund. `error` steht in der Sprache des Kunden (Kopf `Accept-Language`), `code` ist in jeder Sprache gleich; Tabelle in [api.md](api.md), „Sprache der Meldungen“. Auf dem Server zeigt `journalctl -u seal-api -n 50 --no-pager` jede angenommene Einreichung (`… neue Hashes von NAME`) und jeden Checkpoint.

| Antwort | Ursache und Lösung |
|---|---|
| `401` `Kopf PPC-… fehlt` | Anmeldung fehlt; Köpfe siehe [api.md](api.md), „Anmeldung“. |
| `401` `PPC-Time außerhalb des Zeitfensters` | Uhr des Kunden oder des Servers weicht mehr als 120 s ab (Abschnitt „Uhr geht falsch“). |
| `401` `PPC-Nonce schon verwendet` | Dieselben Köpfe zweimal gesendet; für jede Anfrage neue Köpfe bilden (mit `seal-api kopf` erneut aufrufen). |
| `401` `Anmeldung abgelehnt` | Kennung unbekannt, Mandant gesperrt (`sudo -u seal seal-api mandant liste`, Spalte AKTIV) oder Signatur falsch (falscher Schlüssel, Rumpf nach dem Signieren verändert, Pfad anders geschrieben). |
| `400` | Rumpf ist kein gültiges JSON oder ein Hash hat nicht genau 64 Hex-Zeichen. |
| `413` | Mehr als 1000 Hashes in einer Anfrage; aufteilen. |
| `425` `noch in keinem Checkpoint` | Normal direkt nach dem Einreichen; nach `Retry-After` Sekunden (höchstens `SEAL_TAKT`, Standard 60) erneut fragen. Bleibt es dabei, im Journal nach `Checkpoint:`-Fehlern suchen. |
| `429` | Mehr als 10 Anfragen je Sekunde und Mandant (Spitze 50), oder bei nginx/sedat die Grenze je IP; mehrere Hashes in einer Anfrage bündeln. |
| `503` `vorübergehend nicht verfügbar` | Datenbank nicht erreichbar; Journal zeigt `Datenbank: …`. Siehe PostgreSQL. |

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
du -sh /opt/ppc-sealservice/target
```

Das Bauverzeichnis `/opt/ppc-sealservice/target` kann mehrere GB groß werden; löschen mit `cargo clean` im Projektordner ist gefahrlos. **Nie** etwas unter `/var/lib/seal` oder `/var/lib/postgresql` von Hand löschen: Dort liegen das Log und die Kacheln, die unveränderlich und 7 Jahre aufzubewahren sind.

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

`seal-api` nimmt Anfragen nur an, wenn die Uhr des Kunden höchstens 120 s von der des Servers abweicht; sonst `401` mit „PPC-Time außerhalb des Zeitfensters“. Bei mehr als einer Sekunde Abweichung des Servers die Uhr richten; für die Tagessiegel (D1, zweiter Teil) ist das Pflicht.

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
whoami
command -v cargo
cd /opt/ppc-sealservice
git status
git log --oneline -3
rustc --version
rustup update stable
cargo clean
cargo test --locked --workspace
```

| Befund | Lösung |
|---|---|
| `cargo: Kommando nicht gefunden` (`command not found`) | Rust ist für diesen Benutzer nicht installiert oder in dieser Sitzung nicht geladen. Erst `whoami` (muss `sealsadmin` sein, nicht root, kein `sudo cargo …`), dann `ls ~/.cargo/bin/cargo`. Gibt es die Datei: `source "$HOME/.cargo/env"` und dauerhaft `echo '. "$HOME/.cargo/env"' >> ~/.bashrc`. Gibt es sie nicht: Rust als `sealsadmin` installieren wie in [installation.md](installation.md), Abschnitt 7. Rust eines anderen Benutzers (z. B. vor dem Umstieg auf `sealsadmin`) gilt nicht. |
| `cargo` gefunden, aber Version unter 1.88, Pfad `/usr/bin/cargo` | Das ältere Rust aus Debian (`apt install cargo`) wird benutzt. Entfernen mit `sudo apt purge cargo rustc` oder `~/.cargo/bin` vor `/usr/bin` laden (`source "$HOME/.cargo/env"`). |
| `requires rustc 1.88` oder neuer | `rustup update stable`. |
| `Permission denied` in `target/` (z. B. `libseal_log.rlib`) | Es wurde einmal als root oder mit `sudo cargo …` gebaut; die Dateien gehören jetzt root. Besitz zurückgeben: `sudo chown -R sealsadmin:sealsadmin /opt/ppc-sealservice`, dann als `sealsadmin` ohne `sudo` neu bauen. |
| `cannot stat 'target/release/seal-api'` | Der Stand ist älter als 0.2.0 (`git describe --tags`) oder `cargo build --locked --release --workspace` ist nicht durchgelaufen. Neuen Stand holen und bauen. |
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
{ date; uname -a; cat /etc/debian_version; uptime; systemctl --failed --no-pager; df -h; free -h; journalctl -b -p err -n 50 --no-pager; journalctl -u seal-api -n 100 --no-pager; systemctl is-active nginx apache2 sedat; journalctl -u nginx -u apache2 -u sedat -n 100 --no-pager; } > ~/diagnose.txt 2>&1
```

Datei auf den Windows-PC holen (PowerShell):

```powershell
scp sealsadmin@seals.ppc.at:diagnose.txt $env:USERPROFILE\Desktop\diagnose.txt
```

Sicherheitslücken bitte nicht öffentlich melden, sondern wie in [SECURITY.md](../SECURITY.md) beschrieben.
