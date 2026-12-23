# Restart

*Deutsch: [neustart.md](../neustart.md)*

As of 0.4.0 (23.12.2026). Applies to a server set up according to [installation.md](installation.md). In case of problems: [fehlersuche.md](fehlersuche.md).

Commands on the server are Bash (as `sealsadmin`, with `sudo`); commands on the Windows PC are PowerShell. `sealsadmin` is the administration user from [installation.md](installation.md).

**Service `seal-api`:** since version 0.2.0 (see [installation.md](installation.md), section 10). On a server where it is not set up yet, leave out the lines with `seal-api`.

**Entry point:** Exactly one of `nginx`, `apache2` or `sedat` runs on the server (see [installation.md](installation.md), section 9). To see which one:

```bash
systemctl is-active nginx apache2 sedat
```

Only the service with `active` is meant; leave out the commands for the other two.

## Logging in

PowerShell on the Windows PC:

```powershell
ssh sealsadmin@seals.ppc.at
```

## When to restart?

| Occasion | What to restart |
|---|---|
| New version of `seal-api` installed, `/etc/seal/seal.env` changed | only `seal-api` (section 1) |
| Configuration of the entry point changed (nginx, Apache, sedat) | reload the entry point (section 1) |
| New certificate | nothing: certbot reloads nginx or Apache itself (`reload`, without interruption); with sedat a short stop and start |
| New sedat version | restart sedat (section 1, "Updating sedat") |
| New version of the portal (web pages) | nothing: `seal-portal-veroeffentlichen` reloads Seda itself; nginx and Apache read the files directly (section 1, "Portal and Seda") |
| Seda configuration changed (new site, port) | restart Seda (section 1, "Portal and Seda") |
| Service hangs or does not answer | the affected service (section 1), only then the server |
| Update of kernel, systemd or glibc, file `/run/reboot-required` exists | whole server (section 2) |

Whether a restart of the server is due:

```bash
ls /run/reboot-required 2>/dev/null
cat /run/reboot-required.pkgs 2>/dev/null
sudo needrestart -r l
```

If `/run/reboot-required` does not exist and `needrestart` reports no outdated kernels, restarting individual services is enough.

**Time:** Do not restart between 02:00 and 03:30 (Vienna time); in future the daily seal is created at 02:30 (D1, second part). Restarting a VM usually takes less than a minute; during this time customers see errors and repeat their requests.

## 1. Restarting individual services

### seal-api

```bash
sudo systemctl restart seal-api
systemctl is-active seal-api
curl -fsS http://127.0.0.1:8092/v1/health
journalctl -u seal-api -n 5 --no-pager
```

`active`, `"status":"healthy"`, in the journal `lauscht auf 127.0.0.1:8092` (with `SEAL_SPRACHE=en`: `listening on 127.0.0.1:8092`). On start, `seal-api` loads all entries from the database and checks them against the last checkpoint; with large logs this takes a few seconds. Submitted hashes are not lost in a restart (they are in the database before `202` is returned).

### Entry point: nginx

Check the configuration first, then reload. `reload` takes over the configuration without cutting open connections; `restart` only if nginx hangs.

```bash
sudo nginx -t
sudo systemctl reload nginx
```

Only if nginx hangs:

```bash
sudo systemctl restart nginx
```

### Entry point: Apache

```bash
sudo apache2ctl configtest
sudo systemctl reload apache2
```

Only if Apache hangs:

```bash
sudo systemctl restart apache2
```

With Apache, `reload` corresponds to a "graceful restart": running requests are completed.

### Entry point: sedat

Check the configuration, then reload. A reload (signal `SIGHUP` or command `reload` at the admin socket) takes over routes, limits, ban lists, audit settings and the certificate without interruption; if it fails, the old configuration keeps running.

```bash
sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --validate
echo reload | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

Equivalent, if the socket does not answer:

```bash
sudo systemctl kill -s HUP sedat
```

**Restarting instead of reloading** is necessary after changes to `listen`, `listen_tls`, `http_redirect_listen`, `metrics_listen`, `[hardening]` or when `[acme]` is newly switched on. sedat shows this itself: `status` and `reload` then report `restart_required=…`, and `selftest` reports `FAIL restart_required`.

```bash
echo status | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
sudo systemctl restart sedat
echo ready | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

`ready` must report `OK ready`. A restart cuts all connections for one to two seconds.

### Updating sedat

Short form of [sedat docs/UPDATE.md](https://github.com/WPreier/sedat/blob/main/docs/UPDATE.md); read sedat's CHANGELOG first.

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

Replace `v0.2.18` with the version you want. If the new version does not run, go back to the old one:

```bash
sudo install -m 755 /usr/local/bin/sedat.alt /usr/local/bin/sedat
sudo systemctl restart sedat
```

If the systemd unit in the sedat repository has changed (`git diff v0.2.17 v0.2.18 -- deploy/sedat.service`), copy it again and run `sudo systemctl daemon-reload` before the restart.

### Portal and Seda

Publish new web pages (reloads Seda if Seda is running; the old version stays in `/var/www/seals.old`):

```bash
cd /opt/ppc-sealservice
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
```

Seda itself (only with the entry point sedat): `reload` takes over new content and settings without interruption; new sites or ports need a restart.

```bash
sudo seda --config /etc/seda/seda.toml --validate
sudo systemctl reload seda
sudo systemctl restart seda
curl -sSI http://127.0.0.1:8094/de/ | head -1
```

Back to the previous version of the web pages: `sudo mv /var/www/seals /var/www/seals.broken`, `sudo mv /var/www/seals.old /var/www/seals`, then `sudo systemctl reload seda`.

### Other services, only if needed

```bash
sudo systemctl restart postgresql
sudo systemctl restart chrony
sudo systemctl restart fail2ban
sudo systemctl reload ssh
```

Caution with PostgreSQL: a restart cuts `seal-api` off from the database. Restart `seal-api` afterwards as well:

```bash
sudo systemctl restart postgresql
sudo systemctl restart seal-api
```

Caution with SSH: first run `sudo sshd -t` (must print nothing) and keep the current session open until a new login has worked.

## 2. Restarting the whole server

Install pending updates first so that only one restart is needed:

```bash
sudo apt update
sudo apt full-upgrade -y
sudo systemctl reboot
```

Directly from the Windows PC (PowerShell; `-t` is necessary because `sudo` asks for the password):

```powershell
ssh -t sealsadmin@seals.ppc.at "sudo systemctl reboot"
```

Wait until the server is reachable again (PowerShell, shows `True` as soon as SSH answers):

```powershell
Test-NetConnection seals.ppc.at -Port 22 | Select-Object TcpTestSucceeded
```

If the server does not come back after five minutes: log in through the console of the VM provider and see [fehlersuche.md](fehlersuche.md), section "Server does not start".

Switching off (instead of restarting), for example before a change to the VM:

```bash
sudo systemctl poweroff
```

## 3. Checks after the restart

On the server, one after the other:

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

Expected:

| Check | Good |
|---|---|
| `uptime` | a few minutes (after a server restart) |
| `systemctl --failed` | "0 loaded units listed" |
| `systemctl is-active` (first line) | every line `active` |
| `systemctl is-active nginx apache2 sedat` | exactly one `active`, the others `inactive` |
| `chronyc tracking` | "Leap status: Normal", "System time" in the range of milliseconds |
| `nft list ruleset` | begins with `table inet filter` |
| `psql` | one line with `1` |
| `curl … /` | `HTTP/2 200` (sedat: `503` if `seal-api` is not running) |
| `curl … /v1/health` | `"status":"healthy"` |
| `df -h` | less than 80 % used |
| `journalctl -b -p err` | no new errors since the start (single messages from hardware drivers of a VM are mostly harmless) |

In addition, for the entry point that is running:

```bash
sudo nginx -t
sudo apache2ctl configtest
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

nginx: "test is successful"; Apache: `Syntax OK`; sedat: first line `OK selftest`, all checks `PASS`.

From the Windows PC (PowerShell), to see what customers see:

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Expected: `200`. In addition `Invoke-RestMethod https://seals.ppc.at/v1/health` with `status` = `healthy`.

If something deviates: [fehlersuche.md](fehlersuche.md).
