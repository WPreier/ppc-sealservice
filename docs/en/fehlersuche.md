# Troubleshooting

*Deutsch: [fehlersuche.md](../fehlersuche.md)*

As of 0.4.2 (23.12.2026). Applies to a server set up according to [installation.md](installation.md). Restarting: [neustart.md](neustart.md).

Commands on the server are Bash (as `sealsadmin`, with `sudo`); commands on the Windows PC are PowerShell. The service `seal-api` exists since version 0.2.0; on a server where it is not set up yet (section 10 of the installation), leave out lines with `seal-api`.

## Procedure in three steps

1. **What is broken?** Run the quick check (below).
2. **Why?** Read the log of the affected service (section "Logs").
3. **Fix it**, then repeat the quick check. Briefly note the error, the cause and the solution (date, time); for security incidents, [SECURITY.en.md](../../SECURITY.en.md) applies.

## Quick check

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

Of `nginx`, `apache2` and `sedat`, **exactly one** must be `active` (the entry point, see [installation.md](installation.md), section 9). With sedat additionally:

```bash
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

From the Windows PC (PowerShell):

```powershell
Resolve-DnsName seals.ppc.at
Test-NetConnection seals.ppc.at -Port 22
Test-NetConnection seals.ppc.at -Port 443
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

## Logs

All services write to the systemd journal.

| What | Command |
|---|---|
| One service, last 100 lines | `journalctl -u seal-api -n 100 --no-pager` |
| Follow live (Ctrl+C ends it) | `journalctl -u seal-api -f` |
| Since a point in time | `journalctl -u seal-api --since "2026-12-10 02:00" --no-pager` |
| Only warnings and errors | `journalctl -u sedat -p warning -n 100 --no-pager` |
| Only errors since the last start | `journalctl -b -p err --no-pager` |
| Previous start (after a crash) | `journalctl -b -1 -n 200 --no-pager` |
| State and last messages of a service | `systemctl status seal-api --no-pager -l` |

Service names: `seal-api`, `nginx`, `apache2`, `sedat`, `postgresql@17-main` (the actual database; `postgresql` is only the wrapper), `chrony`, `ssh`, `fail2ban`, `nftables`, `unattended-upgrades`, `certbot`.

Further log files:

| File | Content |
|---|---|
| `/var/log/nginx/access.log`, `/var/log/nginx/error.log` | requests and errors of nginx |
| `/var/log/apache2/seals-access.log`, `/var/log/apache2/seals-error.log` | requests and errors of Apache for `seals.ppc.at` |
| `/var/log/apache2/error.log` | start and configuration of Apache |
| `/var/lib/sedat/audit.jsonl` | sedat: security events as JSON lines (`startup`, `config_reload`, `ip_ban`, `ip_unban`, `admin_auth_fail` …) |
| `/var/log/postgresql/postgresql-17-main.log` | PostgreSQL |
| `/var/log/letsencrypt/letsencrypt.log` | certificate (certbot) |
| `/var/log/unattended-upgrades/unattended-upgrades.log` | automatic updates |
| `/var/log/apt/history.log` | all package changes |
| `/var/log/fail2ban.log` | banned addresses |

sedat writes every forwarded request with a `request_id` to the journal and returns the same ID in the response header `x-request-id`. If a customer reports an error with this ID, the line can be found with `journalctl -u sedat --no-pager | grep ID`.

Latest security events of sedat in readable form:

```bash
sudo tail -n 20 /var/lib/sedat/audit.jsonl
```

More output: for `seal-api` set `RUST_LOG=debug` in `/etc/seal/seal.env` and run `sudo systemctl restart seal-api`; for sedat set `level = "debug"` under `[logging]` in `/etc/sedat/sedat.toml` and reload (`echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`). After the search, set both back to `info`.

The messages of `seal-api` in the journal are German or English, depending on `SEAL_SPRACHE` in `/etc/seal/seal.env`; the German ones are quoted below, with their meaning in brackets. If the language differs, set `SEAL_SPRACHE=de` and restart.

## Typical errors

### SSH: login does not work

| Message (PowerShell) | Cause and solution |
|---|---|
| `Connection timed out` | Server off, firewall of the VM provider or nftables. Check `Test-NetConnection seals.ppc.at -Port 22`; log in through the provider's console. |
| `Connection refused` | `ssh` is not running. At the console: `sudo systemctl status ssh`, `sudo sshd -t`. |
| `Permission denied (publickey)` | Wrong key or user. See with `ssh -v sealsadmin@seals.ppc.at` which key is offered; at the console check `~/.ssh/authorized_keys` and `AllowUsers` in `/etc/ssh/sshd_config.d/10-ppc.conf`. |
| hangs after many failed attempts | fail2ban has banned your own address. At the console: `sudo fail2ban-client status sshd`, then `sudo fail2ban-client set sshd unbanip IP-ADRESSE` (your IP address). |
| `REMOTE HOST IDENTIFICATION HAS CHANGED` | Server was reinstalled. Delete the old entry: `ssh-keygen -R seals.ppc.at` (PowerShell). Only if the reinstallation is known, otherwise treat it as a possible attack. |

### Website not reachable (all entry points)

```bash
systemctl is-active nginx apache2 sedat
sudo ss -tlnp | grep -E ':80 |:443 |:8092 |:8088 '
sudo nft list ruleset
```

| Finding | Solution |
|---|---|
| No entry point `active` | Start the entry point that is set up (`sudo systemctl start nginx`, `apache2` or `sedat`) and read its section below. |
| Two entry points `active`, one reports `Address already in use` | Only one may use ports 80/443. Switch off the wrong one: `sudo systemctl disable --now apache2` (or `nginx`, `sedat`). After `apt install apache2`, Debian starts Apache immediately by itself, even if nginx is already running. |
| `ss` shows ports 80/443 used by an unknown program | The name is in the column `users:`; switch off or remove the program. |
| Timeout from outside, locally `curl -k https://127.0.0.1/` works | Firewall: port 80/443 is missing in `/etc/nftables.conf` or in the firewall of the VM provider. |
| `Resolve-DnsName` returns a wrong address or none | Correct the DNS record `seals.ppc.at` at the domain provider. |
| `502 Bad Gateway` (nginx, Apache) or `503 … all upstreams down` (sedat) | The entry point is running, `seal-api` is not. Section "`seal-api` does not start". |
| `504 Gateway Time-out` | `seal-api` answers too slowly; mostly the database hangs. Check PostgreSQL. |

### nginx

```bash
sudo nginx -t
systemctl status nginx --no-pager -l
sudo tail -n 50 /var/log/nginx/error.log
```

| Finding | Solution |
|---|---|
| `nginx -t` reports errors | Correct the line named in the message in `/etc/nginx/sites-available/seals.ppc.at`, then `sudo systemctl reload nginx`. For comparison: [`deploy/nginx/seals.ppc.at`](../../deploy/nginx/seals.ppc.at). |
| `bind() to 0.0.0.0:80 failed (98: Address already in use)` | Another entry point is still running (see above). |
| `403 Forbidden` or `404` on `/` | Portal not published: `ls /var/www/seals/de/index.html`; if it is missing, as `sealsadmin` in `/opt/ppc-sealservice` run `cargo run --locked --release -p portal-build`, then `sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist`. |
| Portal without styling (only black text) | CSS blocked or missing: in the browser (F12, console) look for "Content Security Policy"; `curl -sSI https://seals.ppc.at/assets/portal.css` must show `200` and `text/css`. With nginx, `/etc/nginx/snippets/ppc-seal-portal.conf` must match the version in `deploy/nginx/`. |
| sedat: `503` on `/`, API works | Seda does not serve the site `ppcseal`: `systemctl status seda`, `curl -sSI http://127.0.0.1:8094/de/`. If the block from `deploy/seda/ppc-seal.toml` is missing in `/etc/seda/seda.toml`, add it and run `sudo systemctl restart seda` (a new site needs a restart). `journalctl -u seda -n 50` shows errors while loading, such as symbolic links in `/var/www/seals`. |
| `seal-portal-veroeffentlichen`: "Befehl nicht gefunden" (command not found) | Script not installed yet (new since 0.3.0): in `/opt/ppc-sealservice` `sudo install -m 755 deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen`. |
| `package(s) portal-build not found in workspace` | Source before 0.4.0 (the program was called `portal-bau` there): fetch the new version, [installation.md](installation.md), section 12. |
| `seal-portal-veroeffentlichen`: "portal/dist/… fehlt" (missing) | Portal not built: `cargo run --locked --release -p portal-build` as `sealsadmin` in `/opt/ppc-sealservice`. If `portal-build` reports "texts/en.toml passt nicht zu texts/de.toml" (does not match), a text is missing in one language (the output names the keys). |
| `security.txt` expired (checking tools report "expired") | Rebuild and publish the portal (section 10a in [installation.md](installation.md)); `Expires` is then again 180 days in the future. |
| `connect() failed (111: Connection refused) while connecting to upstream` | `seal-api` is not running or does not listen on `127.0.0.1:8092`: `systemctl status seal-api`, `sudo ss -tlnp \| grep 8092`. |
| `cannot load certificate "/etc/letsencrypt/live/seals.ppc.at/fullchain.pem"` | Certificate missing; nginx starts only once it exists. Fetch the certificate as in [installation.md](installation.md), section 9A (stop nginx first). |
| `unknown directive "http2"` | nginx older than 1.25.1 (not Debian 13). Delete the line `http2 on;` and write `listen 443 ssl http2;`. |
| Customer gets `429 Too Many Requests` | Rate limiting (20/s per IP, peak 40). If the need is legitimate, raise `rate=` in `limit_req_zone`, `sudo nginx -t`, `sudo systemctl reload nginx`. |

### Apache

```bash
sudo apache2ctl configtest
systemctl status apache2 --no-pager -l
sudo apache2ctl -S
sudo apache2ctl -M | grep -E 'proxy|ssl|headers|rewrite'
sudo tail -n 50 /var/log/apache2/error.log
sudo tail -n 50 /var/log/apache2/seals-error.log
```

`apache2ctl -S` shows which file is responsible for which name and port; for `seals.ppc.at`, `seals.ppc.at.conf` must appear for port 80 **and** 443. If `seals.ppc.at-le-ssl.conf` also shows up (left over from a setup before 0.1.12), see [installation.md](installation.md), section 12, "Switching to the complete configurations".

| Finding | Solution |
|---|---|
| `Invalid command 'ProxyPass'` or `'Header'` | Module missing: `sudo a2enmod proxy proxy_http headers ssl rewrite http2`, then `sudo systemctl restart apache2`. |
| `Invalid command 'SSLEngine'` | `sudo a2enmod ssl`, `sudo systemctl restart apache2`. |
| Instead of the portal, "Apache2 Debian Default Page" appears | Default page still active: `sudo a2dissite 000-default`, `sudo a2ensite seals.ppc.at`, `sudo systemctl reload apache2`. |
| `AH00072: make_sock: could not bind to address [::]:80` | Another entry point is still running (see above). |
| `AH00558: Could not reliably determine the server's fully qualified domain name` | Only a notice. Turn it off with `echo "ServerName seals.ppc.at" \| sudo tee /etc/apache2/conf-available/servername.conf`, `sudo a2enconf servername`, `sudo systemctl reload apache2`. |
| `503 Service Unavailable` with `AH01114: failed to make connection to backend` | `seal-api` is not running: `systemctl status seal-api`. |
| `SSLCertificateFile: file '/etc/letsencrypt/live/seals.ppc.at/fullchain.pem' does not exist` | Certificate missing; Apache starts only once it exists. `sudo systemctl stop apache2`, fetch the certificate as in [installation.md](installation.md), section 9B, then `sudo systemctl start apache2`. |
| `Protocols h2` without effect, only HTTP/1.1 | `sudo a2enmod http2`; with `mpm_prefork` (e.g. after installing PHP) there is no HTTP/2: `sudo a2dismod mpm_prefork`, `sudo a2enmod mpm_event`. |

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

The commands at the admin socket: `health` (is the process alive), `ready` (ready, no deviation since the start), `selftest` (all checks with `PASS`/`FAIL`), `status`, `upstreams` (state of `seal-api`), `bans` and `unban IP` (bans), `cert` (certificate), `reload`. Through `127.0.0.1:8088`, sedat can be reached locally without TLS.

| Finding | Solution |
|---|---|
| `--validate` reports an error with a line number | Correct the line in `/etc/sedat/sedat.toml`; for comparison [`deploy/sedat/sedat.toml`](../../deploy/sedat/sedat.toml) and [sedat docs/CONFIG.md](https://github.com/WPreier/sedat/blob/main/docs/CONFIG.md). sedat deliberately does not start with a faulty configuration. |
| `schema_version` does not match | The new sedat version expects a new format: `sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --migrate-config`, then `--validate`. |
| `systemctl start sedat` hangs and aborts after some time | sedat does not report ready to systemd (`Type=notify`), mostly because it aborts beforehand. The cause is in the journal; often certificate or socket (next lines). |
| `Permission denied` for the certificate | Rights: `sudo chown root:sedat /etc/sedat/tls/*.pem`, `sudo chmod 640 /etc/sedat/tls/*.pem`, directory `/etc/sedat/tls` with `750 root:sedat`. |
| Error when creating `admin.sock` or `audit.jsonl` | `/var/lib/sedat` does not belong to `sedat`: `sudo chown -R sedat:sedat /var/lib/sedat`. Check whether the addition `/etc/systemd/system/sedat.service.d/override.conf` exists (otherwise systemd assigns the directory to root on every start), then `sudo systemctl daemon-reload` and `sudo systemctl restart sedat`. |
| `Address already in use` for `:80`/`:443` | Another entry point is still running (see above). |
| `socat: … No such file or directory` | sedat is not running, or `admin_socket` in the configuration points elsewhere. |
| `selftest` reports `FAIL restart_required` | A change needs a restart instead of a reload: `sudo systemctl restart sedat` (see [neustart.md](neustart.md)). |
| `ready` reports `ERR not_ready` | The running configuration differs from the one at the start; restart. |
| `400` on `/v1/…` and `/log/…`, `seal-api` answers correctly when called directly | sedat sends the PROXY protocol or shortens the path: `proxy_protocol_outbound = "off"` and `strip_prefix = false` are missing in the API routes (sedat since 0.3.3, PPC-Seal since 0.4.2): `sudo bash deploy/sedat/seal-sedat-block uebernehmen`. |
| `upstream health: down` in the journal, response `503 all upstreams down` | `seal-api` is not running or `/v1/health` does not answer with 2xx (e.g. `503` because the database is not reachable): `curl -sS http://127.0.0.1:8092/v1/health`. |
| Customer gets `429 Too Many Requests` | Rate limiting applies (100/s per IP, route 20/s). If the need is legitimate, raise `rate_limit_per_ip` in the configuration and reload. |
| Customer gets no response any more, `bans` lists their IP | Banned after repeated violations (10 min, extended by further requests). To lift: `echo "unban IP-ADRESSE" \| sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`. |
| Process is ended by systemd, `status=9/KILL` or `oom-kill` | Memory limit `MemoryMax=512M` of the unit reached. Lower `max_connections` or raise the limit (formula in [sedat docs/OPERATIONS.md](https://github.com/WPreier/sedat/blob/main/docs/OPERATIONS.md)). |
| Process dies with `SIGSYS` | seccomp blocks a system call. As a test set `seccomp = "off"` in `[hardening]`, restart, and report the case in the sedat repository. |

### Certificate expired or renewal fails

```bash
sudo certbot certificates
systemctl list-timers certbot.timer --no-pager
sudo certbot renew --dry-run
sudo tail -n 50 /var/log/letsencrypt/letsencrypt.log
```

Check which certificate the entry point really delivers (expiry date):

```bash
echo | openssl s_client -connect seals.ppc.at:443 -servername seals.ppc.at 2>/dev/null | openssl x509 -noout -subject -enddate
```

Frequent causes and solutions:

* **All:** Port 80 blocked from outside (Let's Encrypt checks over HTTP), or DNS does not point to the server.
* **nginx, Apache:** Renewal uses `webroot`. `/etc/letsencrypt/renewal/seals.ppc.at.conf` must contain `authenticator = webroot`, `webroot_path = /var/www/letsencrypt` and `renew_hook = systemctl reload nginx` (or `apache2`); if they are missing, repeat the `certbot reconfigure` command from [installation.md](installation.md), section 9A/9B. Check whether the ACME path is reachable: `echo test | sudo tee /var/www/letsencrypt/.well-known/acme-challenge/probe`, then open `http://seals.ppc.at/.well-known/acme-challenge/probe` from outside (must show `test`), and delete the file again.
* **sedat:** certbot has to stop sedat for the renewal. `/etc/letsencrypt/renewal/seals.ppc.at.conf` must contain `authenticator = standalone`, `pre_hook = systemctl stop sedat`, `post_hook = systemctl start sedat` and `renew_hook = /usr/local/bin/sedat-zertifikat`. If they are missing, repeat the `certbot certonly` command from [installation.md](installation.md), section 9C.
* **sedat still delivers the old certificate after the renewal:** Run the hook by hand and reload: `sudo /usr/local/bin/sedat-zertifikat`, then `echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`. The response contains `tls=swapped`.
* **sedat no longer starts after a renewal:** certbot stopped sedat, but the start failed. Run `sudo systemctl start sedat` and read the journal.

### `seal-api` does not start

```bash
systemctl status seal-api --no-pager -l
journalctl -u seal-api -n 100 --no-pager
ls -l /usr/local/bin/seal-api /etc/seal/seal.env
sudo ls -l /etc/seal/signatur.key
seal-api version
sudo -u seal test -w /var/lib/seal && echo writable
```

`Unit seal-api.service could not be found` means: section 10 of the [installation](installation.md) has not been carried out yet.

| Finding | Solution |
|---|---|
| `status=203/EXEC` | Program missing or not executable: rebuild and `sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api`. |
| `Failed to load environment files` | `/etc/seal/seal.env` is missing or has wrong rights: `sudo chown root:seal /etc/seal/seal.env`, `sudo chmod 640 /etc/seal/seal.env`. |
| `Permission denied` when writing | Rights of the data directory: `sudo chown -R seal:seal /var/lib/seal`. |
| `Address already in use` or `Adresse 127.0.0.1:8092 nicht verfügbar` (address not available) | Port 8092 in use: `sudo ss -tlnp \| grep 8092`. If `seal-api` already runs by hand (e.g. in another SSH session), end it there. Only **one** `seal-api` may run per database. |
| `Schlüsseldatei … nicht lesbar` (key file not readable) | `/etc/seal/signatur.key` is missing: create it as in [installation.md](installation.md), section 10. Generate a new one **only on the very first setup**; if there was one already, restore the backup (`sudo install -m 600 -o root -g root SICHERUNG /etc/seal/signatur.key`, with your backup file in place of SICHERUNG), otherwise the new checkpoints do not match the published keys. |
| `status=243/CREDENTIALS` | systemd cannot read `/etc/seal/signatur.key` for `LoadCredential` (missing or a directory). As in the line before. |
| `Schlüsseldatei …: unbekannte Zeile` (unknown line) or `nicht 32 Bytes` (not 32 bytes) | File damaged or changed by hand: restore the backup. |
| `Checkpoint …/… passt nicht zu den Einträgen. Nicht starten, Fehlersuche!` (checkpoint does not match the entries) | The database was changed past `seal-api` or restored from a backup that does not fit. Do **not** empty the tables and delete nothing; leave the service stopped, and send `journalctl -u seal-api -n 100` and diagnostics (section "Getting help") to Wolfgang Preier. |
| `Log …: Lücke vor Index …` (gap before index) | As in the line before. |
| `Datenbank: …` (database; `connection refused`, `No such file or directory`, `role "seal" does not exist`, `Peer authentication failed`) | See PostgreSQL. `SEAL_DATENBANK` in `/etc/seal/seal.env` must be `postgresql://seal@/seal?host=/run/postgresql`. |
| `start request repeated too quickly` | The service crashed several times. Look for the cause in the log, then `sudo systemctl reset-failed seal-api` and `sudo systemctl start seal-api`. |
| Starts, but crashes with `SIGSYS` | A system call is blocked by `SystemCallFilter` in the unit. As a test comment out the line, `sudo systemctl daemon-reload`, restart, and report the case. |

### Customers get errors from the API

The response contains `{"error": "…", "code": "…"}` with the reason. `error` is in the customer's language (header `Accept-Language`), `code` is the same in every language; table in [api.md](api.md), "Language of messages". On the server, `journalctl -u seal-api -n 50 --no-pager` shows every accepted submission (`… neue Hashes von NAME`, new hashes from NAME) and every checkpoint.

| Response | Cause and solution |
|---|---|
| `401` `Kopf PPC-… fehlt` (header missing) | Authentication missing; for the headers see [api.md](api.md), "Authentication". |
| `401` `PPC-Time außerhalb des Zeitfensters` (time outside the window) | The clock of the customer or the server is off by more than 120 s (section "Clock is wrong"). |
| `401` `PPC-Nonce schon verwendet` (nonce already used) | The same headers were sent twice; create new headers for every request (call `seal-api kopf` again). |
| `401` `Anmeldung abgelehnt` (authentication rejected) | Identifier unknown, tenant blocked (`sudo -u seal seal-api mandant liste`, column AKTIV) or signature wrong (wrong key, body changed after signing, path written differently). |
| `400` | The body is not valid JSON or a hash does not have exactly 64 hex characters. |
| `413` | More than 1000 hashes in one request; split it. |
| `425` `noch in keinem Checkpoint` (not yet in any checkpoint) | Normal directly after submitting; ask again after `Retry-After` seconds (at most `SEAL_TAKT`, default 60). If it stays that way, look for `Checkpoint:` errors in the journal. |
| `429` | More than 10 requests per second and tenant (peak 50), or with nginx/sedat the limit per IP; bundle several hashes in one request. |
| `503` `vorübergehend nicht verfügbar` (temporarily unavailable) | Database not reachable; the journal shows `Datenbank: …`. See PostgreSQL. |

### PostgreSQL

```bash
systemctl status postgresql@17-main --no-pager -l
pg_lsclusters
sudo tail -n 50 /var/log/postgresql/postgresql-17-main.log
sudo -u seal psql -d seal -c 'select 1;'
sudo -u postgres psql -c "select datname, numbackends from pg_stat_database where datname='seal';"
```

| Finding | Solution |
|---|---|
| Cluster `down` in `pg_lsclusters` | `sudo systemctl start postgresql@17-main`, read the log. |
| `No space left on device` | Disk full, see below. |
| `role "seal" does not exist` / `database "seal" does not exist` | Repeat section 8 of [installation.md](installation.md) (`createuser`, `createdb`). |
| `Peer authentication failed` | Command not run as the system user `seal` (`sudo -u seal …`). |

### Disk full

```bash
df -h
sudo du -xh --max-depth=1 / 2>/dev/null | sort -h | tail -n 15
sudo journalctl --disk-usage
sudo journalctl --vacuum-size=500M
sudo apt clean
du -sh /opt/ppc-sealservice/target
```

The build directory `/opt/ppc-sealservice/target` can grow to several GB; deleting it with `cargo clean` in the project folder is safe. **Never** delete anything under `/var/lib/seal` or `/var/lib/postgresql` by hand: that is where the log and the tiles are, which cannot be changed and must be kept for 7 years.

### Clock is wrong

```bash
chronyc tracking
chronyc sources -v
timedatectl
```

| Finding | Solution |
|---|---|
| `Leap status: Not synchronised`, all sources with `?` | Outgoing NTP (UDP 123) is blocked by the VM provider, or DNS does not work. `sudo systemctl restart chrony`; check reachability with `chronyc -N sources`. |
| large deviation after the start | Set it once immediately: `sudo chronyc makestep`. |
| `NTP service: inactive` in `timedatectl` | chrony is not running: `sudo systemctl enable --now chrony`. |

`seal-api` accepts requests only if the customer's clock deviates by at most 120 s from the server's; otherwise `401` with "PPC-Time außerhalb des Zeitfensters" (time outside the window). If the server is off by more than one second, set the clock right; for the daily seals (D1, second part) this is mandatory.

### Updates hang or are missing

```bash
sudo dpkg --configure -a
sudo apt -f install
sudo apt update
sudo tail -n 50 /var/log/unattended-upgrades/unattended-upgrades.log
systemctl list-timers apt-daily-upgrade.timer --no-pager
```

`Could not get lock /var/lib/dpkg/lock-frontend`: Another `apt` (often the automatic update) is currently running. Wait a few minutes, check with `ps aux | grep -E 'apt|dpkg'`; do not delete the lock file by hand.

### Building or tests fail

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

| Finding | Solution |
|---|---|
| `cargo: Kommando nicht gefunden` (`command not found`) | Rust is not installed for this user or not loaded in this session. First `whoami` (must be `sealsadmin`, not root, no `sudo cargo …`), then `ls ~/.cargo/bin/cargo`. If the file exists: `source "$HOME/.cargo/env"` and permanently `echo '. "$HOME/.cargo/env"' >> ~/.bashrc`. If it does not: install Rust as `sealsadmin` as in [installation.md](installation.md), section 7. Another user's Rust (e.g. from before the move to `sealsadmin`) does not count. |
| `cargo` found, but version below 1.88, path `/usr/bin/cargo` | The older Rust from Debian (`apt install cargo`) is being used. Remove it with `sudo apt purge cargo rustc` or load `~/.cargo/bin` before `/usr/bin` (`source "$HOME/.cargo/env"`). |
| `requires rustc 1.88` or newer | `rustup update stable`. |
| `Permission denied` in `target/` (e.g. `libseal_log.rlib`) | It was once built as root or with `sudo cargo …`; the files now belong to root. Give the ownership back: `sudo chown -R sealsadmin:sealsadmin /opt/ppc-sealservice`, then rebuild as `sealsadmin` without `sudo`. |
| `cannot stat 'target/release/seal-api'` | The state is older than 0.2.0 (`git describe --tags`) or `cargo build --locked --release --workspace` did not complete. Fetch a new state and build. |
| `the lock file needs to be updated but --locked was passed` | Local changes to `Cargo.toml`: `git status`, discard with `git checkout -- .`. |
| `linker cc not found` | `sudo apt install -y build-essential`. |
| `ci/version.sh` reports `FEHLER` (error) | Version numbers in Cargo.toml, Cargo.lock, CHANGELOG and README do not match; see [versionierung.md](versionierung.md). Do not change anything on the server, but fetch a clean state (`git checkout main`, `git pull`). |
| Test fails on `main` | Check whether CI on GitHub is also red for the same commit (Actions page of the repository); then it is an error in the code, not in the server. |

### Server does not start

Log in through the console of the VM provider.

* Stops in the "emergency mode" shell during the start: `journalctl -xb` shows the cause, often a wrong entry in `/etc/fstab`. Correct it, then `systemctl reboot`.
* After a kernel update: choose the previous kernel in the GRUB menu under "Advanced options for Debian".
* If SSH stays blocked after the start: `sudo nft flush ruleset` opens the firewall until the next start; then correct `/etc/nftables.conf` and check with `sudo nft -c -f /etc/nftables.conf`.

## Getting help

Before reporting, collect this information (the output contains no secrets, but read it through before passing it on):

```bash
{ date; uname -a; cat /etc/debian_version; uptime; systemctl --failed --no-pager; df -h; free -h; journalctl -b -p err -n 50 --no-pager; journalctl -u seal-api -n 100 --no-pager; systemctl is-active nginx apache2 sedat; journalctl -u nginx -u apache2 -u sedat -n 100 --no-pager; } > ~/diagnose.txt 2>&1
```

Fetch the file to the Windows PC (PowerShell):

```powershell
scp sealsadmin@seals.ppc.at:diagnose.txt $env:USERPROFILE\Desktop\diagnose.txt
```

Please do not report vulnerabilities publicly, but as described in [SECURITY.en.md](../../SECURITY.en.md).
