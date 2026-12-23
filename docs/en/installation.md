# Installation on Debian 13

*Deutsch: [installation.md](../installation.md)*

As of 0.4.2 (23.12.2026). Goal: a server for `seals.ppc.at`, starting from a freshly installed **Debian 13 "trixie"** (base system and SSH server only, nothing else). Related guides: [neustart.md](neustart.md) (restart), [fehlersuche.md](fehlersuche.md) (troubleshooting).

## Important first: what runs today

Since version 0.2.0 there is the program **`seal-api`** (milestone D1, first part): accepting hashes, public log with tiles, signed checkpoints (Ed25519 + ML-DSA-65), proofs, tenants. Not included yet are the daily seals with a qualified timestamp and the WORM storage (D1, second part). This guide takes the server up to the running service:

| Part | Section | Today |
|---|---|---|
| Base system, users, SSH, firewall, time, updates | 1 to 6 | **complete** |
| Rust, fetching the source code, building, tests | 7 | **complete**, tests must be green |
| PostgreSQL, data directory, configuration | 8 | prepared (database empty) |
| Entry point with TLS certificate for `seals.ppc.at`: nginx, Apache or sedat | 9 | **complete** |
| Service `seal-api` under systemd, signing key, first tenant | 10 | **complete** (since 0.2.0) |
| Portal: web pages in 22 languages (static, stage 1) | 9, 10a | **complete** (since 0.3.0); application, login and support follow from 0.5.0 |

All configuration files are in the repository under [`deploy/`](../../deploy/README.en.md). The settings in `/etc/seal/seal.env` (section 8) are fixed since 0.2.0; `seal-api hilfe` shows them with their default values. Administration commands and journal speak German or English (`SEAL_SPRACHE=en`), see [sprachen.md](sprachen.md). Outputs quoted in this guide are the German ones.

## Notation

* **Commands on the Debian server** are Bash. Up to section 2 as `root`, afterwards as the administration user with `sudo`.
* **Commands on the Windows PC** are PowerShell and marked as such.
* Administration user: **`sealsadmin`** (a fixed rule; you log in with this user via SSH and work with `sudo`). The service itself runs separately under the system user `seal` without login (section 8).
* Port: by default `seal-api` listens only locally on **`127.0.0.1:8092`** (setting `SEAL_ADRESSE` in `/etc/seal/seal.env`); from outside, only 80 and 443 are reachable through the entry point.
* Placeholder: `SERVER-IP` = public IPv4 address of the server.

## Requirements

* Server (VM) with Debian 13, at least 2 vCPU, 4 GB RAM, 40 GB disk; public IPv4 (and preferably IPv6).
* DNS: A record (and AAAA) `seals.ppc.at` points to the server. Without this record the certificate in section 9 fails.
* Chosen during the Debian installation: only "SSH server" and "standard system utilities", no desktop. The root password is known.
* Windows PC with OpenSSH client (included in Windows 10/11; check with `ssh -V` in PowerShell).

## 1. Creating an SSH key on the Windows PC

Needed only once. Skip if `$env:USERPROFILE\.ssh\id_ed25519` already exists.

```powershell
ssh-keygen -t ed25519 -C "sealsadmin@seals.ppc.at"
Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub
```

The second line shows the public key (one line, begins with `ssh-ed25519`). It is needed in section 2.

## 2. Basic packages and administration user (as root)

First login with password (at the console of the VM or via `ssh root@SERVER-IP` if root login with password is allowed):

```bash
apt update
apt full-upgrade -y
apt install -y sudo curl ca-certificates git gnupg locales tzdata
```

Language and time zone (times in logs and seals: Vienna):

```bash
sed -i 's/^# *de_AT.UTF-8/de_AT.UTF-8/' /etc/locale.gen
locale-gen
update-locale LANG=de_AT.UTF-8
timedatectl set-timezone Europe/Vienna
hostnamectl set-hostname seals
```

Create the administration user with `sudo` (asks for a password; it is needed for `sudo`):

```bash
adduser sealsadmin
usermod -aG sudo sealsadmin
install -d -m 700 -o sealsadmin -g sealsadmin /home/sealsadmin/.ssh
```

Transfer the public key from the Windows PC. In **PowerShell** on the PC (asks for the password of `sealsadmin`):

```powershell
Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub | ssh sealsadmin@SERVER-IP "cat >> ~/.ssh/authorized_keys; chmod 600 ~/.ssh/authorized_keys"
ssh sealsadmin@SERVER-IP
```

The second line must log in **without asking for a password** (at most the passphrase of the key). Only then continue.

## 3. Securing SSH

From here on as `sealsadmin`. The content corresponds to [`deploy/ssh/10-ppc.conf`](../../deploy/ssh/10-ppc.conf) (at this point the source code is not on the server yet, hence as text). **Keep the existing session open** until the login has worked in a second window; otherwise a mistake locks you out.

```bash
sudo tee /etc/ssh/sshd_config.d/10-ppc.conf >/dev/null <<'EOF'
PermitRootLogin no
PasswordAuthentication no
KbdInteractiveAuthentication no
PubkeyAuthentication yes
AllowUsers sealsadmin
X11Forwarding no
MaxAuthTries 3
EOF
sudo sshd -t
sudo systemctl reload ssh
```

`sshd -t` must print nothing. Then check in a **second PowerShell window**:

```powershell
ssh sealsadmin@SERVER-IP
```

## 4. Firewall (nftables)

Only SSH (22), HTTP (80, for the certificate and the redirect) and HTTPS (443) stay open.

```bash
sudo apt install -y nftables
sudo tee /etc/nftables.conf >/dev/null <<'EOF'
#!/usr/sbin/nft -f
flush ruleset

table inet filter {
  chain input {
    type filter hook input priority 0; policy drop;
    ct state established,related accept
    ct state invalid drop
    iif "lo" accept
    meta l4proto { icmp, ipv6-icmp } accept
    tcp dport 22 ct state new limit rate 10/minute accept
    tcp dport { 80, 443 } accept
  }
  chain forward {
    type filter hook forward priority 0; policy drop;
  }
  chain output {
    type filter hook output priority 0; policy accept;
  }
}
EOF
sudo nft -c -f /etc/nftables.conf
sudo systemctl enable --now nftables
sudo nft list ruleset
```

Then test `ssh sealsadmin@SERVER-IP` once more in the second PowerShell window.

Protection against repeated login attempts:

```bash
sudo apt install -y fail2ban python3-systemd
sudo tee /etc/fail2ban/jail.local >/dev/null <<'EOF'
[DEFAULT]
backend = systemd
banaction = nftables-multiport
bantime = 1h
findtime = 10m
maxretry = 5

[sshd]
enabled = true
EOF
sudo systemctl enable --now fail2ban
sudo systemctl restart fail2ban
```

## 5. Time (chrony)

Checkpoints, daily seals and timestamps need an accurate clock. chrony replaces `systemd-timesyncd`.

```bash
sudo apt install -y chrony
sudo tee /etc/chrony/sources.d/ppc.sources >/dev/null <<'EOF'
server ts1.univie.ac.at iburst
server ts2.univie.ac.at iburst
pool 2.at.pool.ntp.org iburst
EOF
sudo systemctl enable --now chrony
sudo systemctl restart chrony
chronyc sources
chronyc tracking
```

`chronyc tracking` should show "Leap status: Normal", and "System time" should be below a few milliseconds.

## 6. Automatic security updates

```bash
sudo apt install -y unattended-upgrades apt-listchanges needrestart
echo 'unattended-upgrades unattended-upgrades/enable_auto_updates boolean true' | sudo debconf-set-selections
sudo dpkg-reconfigure -f noninteractive unattended-upgrades
sudo systemctl status unattended-upgrades --no-pager
```

Only security updates from Debian are installed, without an automatic restart. When a restart is due is described in [neustart.md](neustart.md).

## 7. Rust, source code, building and testing

Debian 13 ships an older Rust than the required version 1.88; therefore Rust comes through `rustup`. `rustup` installs **only for the logged-in user** (to `~/.cargo` and `~/.rustup`), not system-wide. So run everything in this section **as `sealsadmin`**, not as root and not with `sudo`. If you installed Rust under another user, `sealsadmin` does not have it.

```bash
whoami
sudo apt install -y build-essential pkg-config curl
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy,rustfmt
source "$HOME/.cargo/env"
grep -q '.cargo/env' ~/.bashrc || echo '. "$HOME/.cargo/env"' >> ~/.bashrc
command -v cargo
rustc --version
cargo clippy --version
```

* `whoami` must show `sealsadmin`.
* `source "$HOME/.cargo/env"` makes `cargo` known in **this** session; the line in `~/.bashrc` makes sure that it is known in every new session.
* `command -v cargo` must show `/home/sealsadmin/.cargo/bin/cargo`, `rustc --version` 1.88 or newer.

If a later command reports `cargo: Kommando nicht gefunden` (command not found), see [fehlersuche.md](fehlersuche.md), "Building or tests fail".

Fetch the source code (the repository is public, no login needed) and switch to the version you want. **The installation directory is always `/opt/ppc-sealservice`**; it belongs to `sealsadmin` so that building works without `sudo`. Finished programs always go to `/usr/local/bin`.

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/ppc-sealservice
git clone https://github.com/WPreier/ppc-sealservice.git /opt/ppc-sealservice
cd /opt/ppc-sealservice
git tag --list 'v*'
git checkout main
```

For a fixed state instead of `main`, check out the tag, e.g. `git checkout v0.1.6`.

Check and build, **as `sealsadmin` and without `sudo`** (not as root: otherwise files in `target/` belong to root, and later builds as `sealsadmin` fail with `Permission denied`):

```bash
whoami
bash ci/version.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release --workspace
cargo run --locked --release -p portal-build
```

`whoami` must show `sealsadmin`; all further commands must run without errors, `cargo test` reports `test result: ok` at the end, `portal-build` reports `… Dateien nach portal/dist geschrieben.` (files written; the web pages of the portal, since 0.3.0; see [portal.md](portal.md)).

This creates the program `target/release/seal-api` (since 0.2.0); it is copied to `/usr/local/bin` in section 10. `cargo test` needs no database; the flow test with PostgreSQL runs only if `SEAL_TEST_DATENBANK` is set (in CI), otherwise it reports "übersprungen" (skipped) and counts as passed.

## 8. Service user, directories, PostgreSQL, configuration

The service later runs under its own system user `seal` without login.

```bash
sudo adduser --system --group --home /var/lib/seal --shell /usr/sbin/nologin seal
sudo install -d -m 750 -o seal -g seal /var/lib/seal /var/lib/seal/kacheln
sudo install -d -m 750 -o root -g seal /etc/seal
sudo install -d -m 755 /var/www/seals
```

PostgreSQL (Debian 13: version 17) with the database `seal`. Login through the local socket with the system user of the same name (`peer`), so no password:

```bash
sudo apt install -y postgresql
sudo systemctl enable --now postgresql
sudo -u postgres createuser seal
sudo -u postgres createdb -O seal seal
sudo -u seal psql -d seal -c 'select version();'
```

The last line must print the PostgreSQL version. `seal-api` creates the tables itself on its first start.

Configuration [`deploy/seal.env`](../../deploy/seal.env):

```bash
sudo install -m 640 -o root -g seal /opt/ppc-sealservice/deploy/seal.env /etc/seal/seal.env
```

Secrets do **not** go into this file: the HMAC keys of the tenants are in the database (section 10), the signing keys of the checkpoints in `/etc/seal/signatur.key` (root only, handed to the service through systemd `LoadCredential`). This is a transitional solution until the signing VM exists (see [architektur.md](architektur.md)).

## 9. Entry point: nginx, Apache or sedat

From outside (ports 80 and 443) exactly **one** program is reachable, the entry point. It holds the TLS certificate for `seals.ppc.at` and passes requests on to `seal-api` (`127.0.0.1:8092`, section 10). Three variants are described; **set up only one of them**. The configuration files are in the repository under [`deploy/`](../../deploy/README.en.md) and are copied from there (since section 7 the source code is in `/opt/ppc-sealservice`).

| Variant | When | While `seal-api` is not running | Certificate |
|---|---|---|---|
| **9A nginx** | simplest setup, with rate limiting | placeholder page `200`, API `502` | certbot (webroot), automatic, without interruption |
| **9B Apache** | if Apache is preferred (no rate limiting per IP) | placeholder page `200`, API `503` | certbot (webroot), automatic, without interruption |
| **9C sedat** | PPC's own reverse proxy ([WPreier/sedat](https://github.com/WPreier/sedat)) with rate limiting, bans, sandbox (Landlock, seccomp) and audit log; planned as the common entry point of all PPC services (ShopPlan ch. 28) | pure proxy, answers `503` ("all upstreams down") | certbot with a few seconds of interruption per renewal (every 60 days) or sedat's own ACME DNS-01 |

Changing later: switch off the old entry point (`sudo systemctl disable --now nginx`, `apache2` or `sedat`) before the new one starts; otherwise ports 80/443 are occupied. An existing certificate from certbot stays valid and can still be used.

### 9A. nginx

Configuration: [`deploy/nginx/seals.ppc.at`](../../deploy/nginx/seals.ppc.at), complete for the service PPC-Seal:

| Part | Content |
|---|---|
| Port 80 | only `/.well-known/acme-challenge/` (Let's Encrypt) from `/var/www/letsencrypt`, everything else with `308` to HTTPS |
| Port 443 | TLS 1.2/1.3, HTTP/2, certificate from `/etc/letsencrypt/live/seals.ppc.at/` |
| `/v1/` | to `seal-api` (`127.0.0.1:8092`, keepalive), rate limiting 20 requests/s per IP (peak 40), otherwise `429` |
| `/log/`, `/seals/`, `/keys/` | to `seal-api` |
| `/` and everything else | portal (static pages) from `/var/www/seals`, only `GET`/`HEAD`; own error pages; headers from `/etc/nginx/snippets/ppc-seal-portal.conf` (CSP without `unsafe-inline`, `nosniff`, `no-referrer`, COOP/CORP) |
| Limits | 1 MiB per request, 15 s for header and body, 30 s waiting time for `seal-api` |
| Headers | HSTS one year, `nosniff`, `no-referrer`, CSP `default-src 'none'`; `X-Real-IP` and `X-Forwarded-For` are set, not appended (cannot be forged) |
| Logs | `/var/log/nginx/seals-access.log`, `seals-error.log` |

Tested on 10.12.2026 with a test certificate and a dummy for `seal-api`: redirect `308`, ACME path `200`, API and log over HTTP/2 `200`, unknown paths `404`, from the 51st request in a row `429`.

Because the configuration already names the certificate, it is fetched **before** nginx starts (certbot briefly opens port 80 itself for this); afterwards `certbot reconfigure` switches the renewal to `webroot`: without interruption, with a `reload` of nginx afterwards.

```bash
sudo apt install -y nginx certbot
sudo systemctl stop nginx
sudo install -d -m 755 /var/www/letsencrypt
sudo certbot certonly --standalone -d seals.ppc.at --agree-tos -m preier@ppc.at --no-eff-email
sudo install -m 755 /opt/ppc-sealservice/deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
sudo install -D -m 644 /opt/ppc-sealservice/deploy/nginx/ppc-seal-portal.conf /etc/nginx/snippets/ppc-seal-portal.conf
sudo install -m 644 /opt/ppc-sealservice/deploy/nginx/seals.ppc.at /etc/nginx/sites-available/seals.ppc.at
sudo ln -sf /etc/nginx/sites-available/seals.ppc.at /etc/nginx/sites-enabled/seals.ppc.at
sudo rm -f /etc/nginx/sites-enabled/default
sudo nginx -t
sudo systemctl start nginx
sudo certbot reconfigure --cert-name seals.ppc.at --webroot -w /var/www/letsencrypt --deploy-hook "systemctl reload nginx"
sudo certbot renew --dry-run
systemctl list-timers certbot.timer --no-pager
```

`nginx -t` must report "syntax is ok" and "test is successful", `certbot renew --dry-run` "Congratulations, all simulated renewals succeeded". Until `seal-api` runs (section 10), `/v1/` answers with `502`; `/` shows the language selection of the portal, `/de/`, `/en/` and the other languages the home page.

### 9B. Apache

Configuration: [`deploy/apache/seals.ppc.at.conf`](../../deploy/apache/seals.ppc.at.conf), complete for the service PPC-Seal, structured as with nginx (port 80 only ACME and redirect, port 443 with TLS 1.2/1.3 and HTTP/2, `/v1/`, `/log/`, `/seals/`, `/keys/` to `seal-api`, everything else portal from `/var/www/seals` (only `GET`/`HEAD`, own error pages), 1 MiB, 30 s, the same security headers, `X-Real-IP` and `X-Forwarded-For` set instead of appended, logs `/var/log/apache2/seals-access.log` and `seals-error.log`). **Difference:** Apache has no built-in rate limiting per client IP; if you need it, take nginx or sedat.

Tested on 10.12.2026 like nginx (redirect `308`, ACME `200`, API and log over HTTP/2 `200`, unknown paths `404`). Debian 13 ships Apache 2.4 as the package `apache2`.

```bash
sudo apt install -y apache2 certbot
sudo systemctl stop apache2
sudo install -d -m 755 /var/www/letsencrypt
sudo certbot certonly --standalone -d seals.ppc.at --agree-tos -m preier@ppc.at --no-eff-email
sudo a2enmod ssl headers proxy proxy_http rewrite http2
sudo sed -i 's/^ServerTokens .*/ServerTokens Prod/; s/^ServerSignature .*/ServerSignature Off/' /etc/apache2/conf-available/security.conf
echo "ServerName seals.ppc.at" | sudo tee /etc/apache2/conf-available/servername.conf
sudo a2enconf servername
sudo install -m 755 /opt/ppc-sealservice/deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
sudo install -m 644 /opt/ppc-sealservice/deploy/apache/seals.ppc.at.conf /etc/apache2/sites-available/seals.ppc.at.conf
sudo a2dissite 000-default
sudo a2ensite seals.ppc.at
sudo apache2ctl configtest
sudo systemctl start apache2
sudo certbot reconfigure --cert-name seals.ppc.at --webroot -w /var/www/letsencrypt --deploy-hook "systemctl reload apache2"
sudo certbot renew --dry-run
systemctl list-timers certbot.timer --no-pager
```

`apache2ctl configtest` must report `Syntax OK`. Until `seal-api` runs (section 10), `/v1/` answers with `503`.

### 9C. sedat

sedat is a Rust program by PPC and is built from source like ppc-sealservice. Basis: [sedat docs/INSTALL.md](https://github.com/WPreier/sedat/blob/main/docs/INSTALL.md), [docs/CONFIG.md](https://github.com/WPreier/sedat/blob/main/docs/CONFIG.md) and [docs/OPERATIONS.md](https://github.com/WPreier/sedat/blob/main/docs/OPERATIONS.md), as of sedat 0.3.3 (**older versions are not sufficient**, see the table).

**Configuration** [`deploy/sedat/sedat.toml`](../../deploy/sedat/sedat.toml), the most important points:

| Setting | Value | Why |
|---|---|---|
| `listen_tls`, `http_redirect_listen` | `0.0.0.0:443`, `0.0.0.0:80` | HTTPS from outside; HTTP redirects to HTTPS with `308` |
| `listen` | `127.0.0.1:8088` | unencrypted HTTP only locally, for checking with `curl` |
| `user`, `group` | `sedat` | sedat starts as root (for the ports) and gives up the rights afterwards |
| `state_dir`, `admin_socket` | `/var/lib/sedat`, `/var/lib/sedat/admin.sock` | state, audit log and admin socket; socket under `state_dir` so that the Landlock sandbox allows it |
| `metrics_listen` | `127.0.0.1:9090` | Prometheus metrics, only locally |
| `[tls]` | `/etc/sedat/tls/fullchain.pem`, `privkey.pem` | certificate from certbot, reloaded on every renewal |
| Routes `seals.ppc.at` | `/v1`, `/log`, `/seals`, `/keys` → `http://127.0.0.1:8092`; everything else → `http://127.0.0.1:8094` | `seal-api` (health check every 10 s on `/v1/health`) and **Seda** with the portal (health check on `/de/`); retries only for GET/HEAD |
| `strip_prefix` (API routes) | `false` | otherwise sedat would remove `/v1` from the path before forwarding to `seal-api`; since sedat 0.3.3 |
| `proxy_protocol_outbound` (API routes) | `off` | applies to these routes only, even if sedat sends `v2` for other sites; since sedat 0.3.3 |
| `[proxy_protocol] outbound` | `off` | otherwise sedat would send the PROXY protocol v2 to `seal-api`, which `seal-api` does not understand (yet) |
| `[limits]` | 1024 connections, 1 MiB per request, 100 requests/s per IP (route: 20/s), ban of 10 min after 20 violations | fits `MemoryMax=512M` and `LimitNOFILE` in the systemd unit of sedat |
| `[security_headers]` | HSTS one year with subdomains, CSP `default-src 'none'` | for API and log; the portal route sets its own CSP with `response_headers` (without `unsafe-inline`) and `nosniff`, `no-referrer`, COOP, CORP |
| `[embedded_docs]` | off | do not show sedat's built-in documentation under `seals.ppc.at` |
| `[logging] audit_jsonl` | `/var/lib/sedat/audit.jsonl` | bans, reloads, authentication errors as JSON lines |

If sedat already runs for other sites (as on kmbhelp), take over only the block `[[routes.hosts]]` for `seals.ppc.at` with its five `[[routes.hosts.paths]]` into the existing `/etc/sedat/sedat.toml` and add the certificate for `seals.ppc.at`; the global sections stay as they are.

Tested with sedat 0.2.17 (10.12.2026): `--validate` without errors; with a test certificate and a dummy for `seal-api`, sedat delivers the response over HTTPS (HTTP/2) with all security headers, HTTP redirects, `health`, `ready` and `selftest` report `OK`, Landlock and seccomp are active, and a new certificate is taken over by a reload without a restart.

**Building and installing:**

```bash
sudo apt install -y socat
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/sedat
git clone https://github.com/WPreier/sedat.git /opt/sedat
cd /opt/sedat
git tag --list 'v*'
cargo test --locked
cargo build --locked --release
sudo install -m 755 target/release/sedat /usr/local/bin/sedat
/usr/local/bin/sedat --version
```

For a fixed state, check out the tag before building, e.g. `git checkout v0.3.3`.

**Users, directories, configuration:**

```bash
sudo adduser --system --group --home /var/lib/sedat --shell /usr/sbin/nologin sedat
sudo install -d -m 750 -o root -g sedat /etc/sedat /etc/sedat/tls
sudo install -d -m 750 -o sedat -g sedat /var/lib/sedat
sudo install -m 640 -o root -g sedat /opt/ppc-sealservice/deploy/sedat/sedat.toml /etc/sedat/sedat.toml
sudo install -m 755 /opt/ppc-sealservice/deploy/sedat/sedat-zertifikat /usr/local/bin/sedat-zertifikat
```

**Certificate** with certbot in `standalone` mode: certbot briefly opens port 80 itself for this. That is why certbot stops sedat for a few seconds on every renewal (`--pre-hook`, `--post-hook`), and the hook [`sedat-zertifikat`](../../deploy/sedat/sedat-zertifikat) copies the new certificate to `/etc/sedat/tls/`. It writes into the existing file with `cat` because sedat's Landlock sandbox ties access to exactly this file; sedat could no longer read a replaced file after a reload.

```bash
sudo apt install -y certbot
sudo certbot certonly --standalone -d seals.ppc.at --agree-tos -m preier@ppc.at --no-eff-email --pre-hook "systemctl stop sedat" --post-hook "systemctl start sedat" --deploy-hook /usr/local/bin/sedat-zertifikat
sudo ls -l /etc/sedat/tls
sudo certbot renew --dry-run
```

The first time, the hooks report that `sedat.service` does not exist yet; this is harmless. `ls` must show `fullchain.pem` and `privkey.pem` with `root sedat` and `-rw-r-----`. certbot remembers the hooks for the automatic renewal (`certbot.timer`).

Renewal without interruption is possible with sedat's own ACME DNS-01 (section `[acme]` in the configuration, TXT record `_acme-challenge.seals.ppc.at` at the DNS provider, automatically through Cloudflare or a webhook): [sedat docs/ACME_DNS01.md](https://github.com/WPreier/sedat/blob/main/docs/ACME_DNS01.md). Then set `[tls]` to `enabled = false` and leave out the certbot part.

**Checking the configuration and setting up the service** (the systemd unit comes unchanged from the sedat repository and starts with `Type=notify` and watchdog; the small addition [`override.conf`](../../deploy/sedat/override.conf) prevents systemd from assigning `/var/lib/sedat` to root on every start, because sedat writes there as the user `sedat` after giving up its rights):

```bash
sudo /usr/local/bin/sedat --config /etc/sedat/sedat.toml --validate
sudo install -m 644 /opt/sedat/deploy/sedat.service /etc/systemd/system/sedat.service
sudo install -D -m 644 /opt/ppc-sealservice/deploy/sedat/override.conf /etc/systemd/system/sedat.service.d/override.conf
sudo systemctl daemon-reload
systemd-analyze verify /etc/systemd/system/sedat.service
sudo systemctl enable --now sedat
systemctl status sedat --no-pager
echo health | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock
```

`--validate` reports `Config OK (schema_version=1)`, `health` reports `OK healthy`, `selftest` begins with `OK selftest` and lists every check with `PASS`. Until `seal-api` runs (section 10), the journal reports `upstream health: down` every 10 s and `https://seals.ppc.at/` answers with `503`; this is expected until then.

**Seda for the portal.** sedat is a pure proxy; the web pages are served from RAM by [Seda](https://github.com/WPreier/seda) (as of Seda 0.2.11). If Seda already runs on the server (as on kmbhelp for PPCWeb), PPC-Seal only gets its own site: append the block from [`deploy/seda/ppc-seal.toml`](../../deploy/seda/ppc-seal.toml) to `/etc/seda/seda.toml`. Otherwise set up Seda first according to [Seda docs/INSTALL.md](https://github.com/WPreier/seda/blob/main/docs/INSTALL.md).

```bash
sudo install -m 755 /opt/ppc-sealservice/deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
sudo cp /etc/seda/seda.toml /etc/seda/seda.toml.vor-ppc-seal
grep -q 'sites.ppcseal' /etc/seda/seda.toml || cat /opt/ppc-sealservice/deploy/seda/ppc-seal.toml | sudo tee -a /etc/seda/seda.toml > /dev/null
sudo seda --config /etc/seda/seda.toml --validate
sudo systemctl restart seda
curl -sSI http://127.0.0.1:8094/de/ | head -1
```

`--validate` reports no errors, `curl` shows `HTTP/1.1 200 OK`. A new site needs a restart of Seda; new content later only needs `seal-portal-veroeffentlichen` (reloads Seda itself).

Installing a new sedat version: [sedat docs/UPDATE.md](https://github.com/WPreier/sedat/blob/main/docs/UPDATE.md); short form in [neustart.md](neustart.md).

### Checking from the Windows PC

PowerShell:

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Expected with nginx and Apache: `200`. With sedat `200` as soon as `seal-api` runs; before that an error message with `503`, in which case the only important thing is that it is **not** a certificate error.

## 10. Service `seal-api` under systemd

Requirement: sections 7 (built, `target/release/seal-api` exists) and 8 (user `seal`, PostgreSQL, `/etc/seal/seal.env`). Building is done **as `sealsadmin` without `sudo`**; only copying and service management need `sudo`.

Copy the program to `/usr/local/bin` and check it:

```bash
whoami
cd /opt/ppc-sealservice
sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api
seal-api version
```

`seal-api version` must show the version from the [CHANGELOG](../../CHANGELOG.en.md) (e.g. `seal-api 0.2.0`).

Create the **signing key** (only once; **never overwrite** an existing file, otherwise new checkpoints no longer match the published keys):

```bash
sudo test -e /etc/seal/signatur.key && echo "Key already exists, do NOT generate it again"
sudo sh -c 'umask 077; test -e /etc/seal/signatur.key || /usr/local/bin/seal-api schluessel erzeugen > /etc/seal/signatur.key'
sudo ls -l /etc/seal/signatur.key
sudo seal-api schluessel zeigen
```

`ls -l` must show `-rw------- 1 root root`. `schluessel zeigen` prints two lines (Ed25519 and ML-DSA-65) with the public verification keys. Additionally keep the file `/etc/seal/signatur.key` in a safe place outside the server (e.g. encrypted in the password manager); without it, nobody can continue signing with the same key after a disk failure.

Set up and start the service:

```bash
sudo install -m 644 /opt/ppc-sealservice/deploy/systemd/seal-api.service /etc/systemd/system/seal-api.service
sudo systemctl daemon-reload
sudo systemctl enable --now seal-api
systemctl status seal-api --no-pager
curl -fsS http://127.0.0.1:8092/v1/health
```

`systemctl status` must show `active (running)`; the journal contains `seal-api 0.2.0 lauscht auf 127.0.0.1:8092` (listening) and (on the first start) `Checkpoint seals.ppc.at/log/2026: Größe 0` (size 0). `curl` answers with `{"checkpoint":0,"database":"ok",…,"status":"healthy",…}`.

Nothing has to be switched on in the entry point: the configurations from `deploy/` forward `/v1/`, `/log/`, `/seals/` and `/keys/` to `seal-api`. nginx and Apache immediately; sedat recognises `seal-api` by itself through the health check within 10 s (after that, `/` with sedat also returns `200`).

Create the **first tenant** (customer); for your own tests e.g. "PPC Test":

```bash
sudo -u seal seal-api mandant anlegen "PPC Test"
sudo -u seal seal-api mandant liste
```

The output contains `PPC-Client` (identifier) and `Schlüssel` (key, 64 hex characters). **The key is shown only this once**; hand it to the customer securely. A lost key cannot be restored: in that case block the tenant (`sudo -u seal seal-api mandant sperren KENNUNG`) and create a new one.

**Trial run** on the server (insert KENNUNG, the identifier, and SCHLUESSEL, the key, from the output above):

```bash
echo '{"hashes":["9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6"],"reference":"Probelauf"}' > /tmp/rumpf.json
seal-api kopf KENNUNG SCHLUESSEL POST /v1/hashes /tmp/rumpf.json > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt -H 'Content-Type: application/json' --data-binary @/tmp/rumpf.json https://seals.ppc.at/v1/hashes
sleep 65
seal-api kopf KENNUNG SCHLUESSEL GET /v1/proof/9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6 > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt https://seals.ppc.at/v1/proof/9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6
curl -sS https://seals.ppc.at/log/checkpoint
```

The first response contains `"accepted":[{…,"index":0,…}]`, the second (after the next checkpoint) `"format":"ppc-proof/1"` with inclusion proof and checkpoint, the third the signed checkpoint with two lines that begin with `—`. Every request needs new headers (call `seal-api kopf` again): a nonce is valid only once, the time only for 2 minutes. How a customer does the same on Windows with PowerShell is described in [api.md](api.md).

## 10a. Portal (web pages)

The portal consists of static pages in 22 languages ([sprachen.md](sprachen.md)), built with `portal-build` from `portal/` (section 7) and published with `seal-portal-veroeffentlichen` to `/var/www/seals` (section 9). Structure, languages and tests: [portal.md](portal.md). After every new version:

```bash
cd /opt/ppc-sealservice
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
curl -sSI https://seals.ppc.at/de/ | grep -iE '^(HTTP|content-security-policy|x-content-type-options)'
curl -sS https://seals.ppc.at/.well-known/security.txt
```

Expected: `HTTP/2 200`, the CSP `default-src 'none'; script-src 'self'; …` and `nosniff`; `security.txt` with `Contact:` and an `Expires:` around 180 days after the build. **Important:** `security.txt` expires; therefore rebuild and publish the portal at least every six months, even without a new version.

## 11. Acceptance check

Everything is fine if these commands show what is expected (replace `EINGANG`, the entry point, with `nginx`, `apache2` or `sedat`):

```bash
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql EINGANG seal-api
chronyc tracking | grep -E 'Leap status|System time'
sudo -u seal psql -d seal -c 'select 1;'
sudo certbot certificates
curl -sSI https://seals.ppc.at/ | head -1
```

* `systemctl --failed`: "0 loaded units listed".
* `systemctl is-active`: every line `active`.
* `certbot certificates`: `seals.ppc.at`, "VALID: … days".
* `curl`: `HTTP/2 200` (with all three entry points; with sedat as soon as Seda serves the site `ppcseal`).
* Portal: `https://seals.ppc.at/de/` and `/en/` in the browser, language selection, legal notice, CRA documents; `curl -sS https://seals.ppc.at/.well-known/security.txt` shows `Contact:` and an `Expires:` in the future.
* Additionally per entry point: nginx `sudo nginx -t`; Apache `sudo apache2ctl configtest`; sedat `echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`.
* `seal-api`: `systemctl is-active seal-api` = `active`, `curl -fsS https://seals.ppc.at/v1/health` shows `"status":"healthy"`, `curl -fsS https://seals.ppc.at/log/checkpoint` shows a checkpoint with two signature lines, `curl -fsS https://seals.ppc.at/keys/` the same verification keys as `sudo seal-api schluessel zeigen`.

What to do in case of an error is described in [fehlersuche.md](fehlersuche.md).

## 12. Installing a new version

For a server that already runs according to this guide. Run everything **as `sealsadmin`**, not as root (when logged in as root: first `su - sealsadmin`). If the source was already fetched or built as root, run `sudo chown -R sealsadmin:sealsadmin /opt/ppc-sealservice` once. To see which version is currently checked out and what has changed:

```bash
cd /opt/ppc-sealservice
git describe --tags
git fetch --tags
git log --oneline HEAD..origin/main
```

What is new is in the [CHANGELOG](../../CHANGELOG.en.md). Then fetch, check, build (replace `v0.1.10` with the version you want; for the latest state `git checkout main` and `git pull --ff-only`). Without this step the old source stays in place, and a program with a new name is missing (e.g. since 0.4.0 `package(s) portal-build not found`):

```bash
git checkout v0.1.10
source "$HOME/.cargo/env"
rustup update stable
bash ci/version.sh
cargo test --locked --workspace
cargo build --locked --release --workspace
```

Compare the configuration files. Since 0.1.12 the nginx and Apache files are complete and no longer changed by certbot; they can be copied like the others. If the server was set up before 0.1.12 with `certbot --nginx` or `certbot --apache`, first follow "Switching to the complete configurations" below.

**Servers before 0.4.0:** The API paths are English since 0.4.0. Therefore install the new `seal-api`, the entry point (nginx, Apache or sedat) and the portal **together**. If the old `sedat.toml` stays in place, sedat keeps asking for `/v1/gesund`, considers `seal-api` down and answers `/v1/` and `/log/` with `503`; with nginx and Apache, `/seals/` and `/keys/` are otherwise not reachable. Database, `/etc/seal/seal.env`, signing keys and tenants stay as they are. Adapt customer programs: table in [api.md](api.md). The previous version of the portal is now called `/var/www/seals.old`; an existing `/var/www/seals.alt` can be deleted.

```bash
sudo diff -u /etc/ssh/sshd_config.d/10-ppc.conf deploy/ssh/10-ppc.conf
sudo diff -u /etc/seal/seal.env deploy/seal.env
sudo diff -u /etc/systemd/system/seal-api.service deploy/systemd/seal-api.service
sudo diff -u /etc/nginx/snippets/ppc-seal-portal.conf deploy/nginx/ppc-seal-portal.conf
sudo diff -u /etc/nginx/sites-available/seals.ppc.at deploy/nginx/seals.ppc.at
sudo diff -u /etc/apache2/sites-available/seals.ppc.at.conf deploy/apache/seals.ppc.at.conf
sudo diff -u /etc/sedat/sedat.toml deploy/sedat/sedat.toml
```

No output means: identical. If `diff` reports "No such file or directory", this part is not set up on the server (e.g. the entry point that was not chosen); then skip it. Take over where there are differences:

```bash
sudo install -m 640 -o root -g seal deploy/seal.env /etc/seal/seal.env
sudo install -m 644 deploy/systemd/seal-api.service /etc/systemd/system/seal-api.service
sudo systemctl daemon-reload
sudo install -m 755 deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
```

With nginx additionally `sudo install -D -m 644 deploy/nginx/ppc-seal-portal.conf /etc/nginx/snippets/ppc-seal-portal.conf` and `sudo install -m 644 deploy/nginx/seals.ppc.at /etc/nginx/sites-available/seals.ppc.at`, then `sudo nginx -t` and `sudo systemctl reload nginx`. With Apache copy the file from `deploy/apache/`, `sudo apache2ctl configtest`, `sudo systemctl reload apache2`. **Servers before 0.3.0:** `/var/www/seals` contains only the old start page; `seal-portal-veroeffentlichen` replaces it with the portal. With sedat, set up Seda once as in section 9C ("Seda for the portal") and take over the routes.

With sedat: if sedat serves **only** `seals.ppc.at`, `sudo install -m 640 -o root -g sedat deploy/sedat/sedat.toml /etc/sedat/sedat.toml`. If it also serves other sites (as on kmbhelp), **never replace** the file, otherwise their routes are lost: exchange only the block `[[routes.hosts]]` for `seals.ppc.at` with its `[[routes.hosts.paths]]`. `sudo bash deploy/sedat/seal-sedat-block` does this: without a further word it only checks and shows the difference, with `uebernehmen` (apply) it backs up the file, exchanges the block and reloads sedat, with `zurueck` (back) it restores the backup. After replacing by hand, reload as in [neustart.md](neustart.md). Then install the new program and restart `seal-api` (the signing key stays as it is):

```bash
sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api
sudo systemctl restart seal-api
seal-api version
curl -fsS http://127.0.0.1:8092/v1/health
```

If no `seal-api` runs on the server yet (server before 0.2.0), carry out the whole of section 10 instead of these four lines. Finally the acceptance check from section 11.

### Moving to the administration user `sealsadmin`

Since version 0.1.9 the administration user is called `sealsadmin`. On a server that still uses another user (called `ALTER-BENUTZER`, "old user", below), logged in as that user:

```bash
sudo adduser sealsadmin
sudo usermod -aG sudo sealsadmin
sudo install -d -m 700 -o sealsadmin -g sealsadmin /home/sealsadmin/.ssh
sudo install -m 600 -o sealsadmin -g sealsadmin ~/.ssh/authorized_keys /home/sealsadmin/.ssh/authorized_keys
sudo sed -i 's/^AllowUsers .*/AllowUsers ALTER-BENUTZER sealsadmin/' /etc/ssh/sshd_config.d/10-ppc.conf
sudo sshd -t
sudo systemctl reload ssh
```

**Keep the session open** and check in a second PowerShell window (login without password, `sudo` with the new password):

```powershell
ssh sealsadmin@SERVER-IP
```

```bash
sudo -v
```

If both work, set up Rust again as `sealsadmin` (section 7, `rustup` with `source` and the entry in `~/.bashrc`; the old user's Rust does not apply to `sealsadmin`), bring the source code to `/opt` (see "Moving to /opt" below) and only then remove the old user from the SSH permission:

```bash
sudo install -m 644 /opt/ppc-sealservice/deploy/ssh/10-ppc.conf /etc/ssh/sshd_config.d/10-ppc.conf
sudo sshd -t
sudo systemctl reload ssh
```

Delete the old user only when nothing in its home directory is needed any more: `sudo deluser --remove-home ALTER-BENUTZER`.

### Moving to `/opt` (servers before version 0.1.10)

Up to 0.1.9 the source code was in the home directory (`~/ppc-sealservice`, `~/sedat`). Since 0.1.10 the installation directory is always `/opt/ppc-sealservice` (with variant 9C additionally `/opt/sedat`). As `sealsadmin`:

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/ppc-sealservice
git clone https://github.com/WPreier/ppc-sealservice.git /opt/ppc-sealservice
cd /opt/ppc-sealservice
git checkout v0.1.10
source "$HOME/.cargo/env"
cargo test --locked --workspace
cargo build --locked --release --workspace
```

The same with sedat:

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/sedat
git clone https://github.com/WPreier/sedat.git /opt/sedat
```

Programs stay in `/usr/local/bin`; nothing changes there. Since 0.1.10 the certbot hook for sedat is also in `/usr/local/bin` instead of `/usr/local/sbin`:

```bash
sudo install -m 755 /opt/ppc-sealservice/deploy/sedat/sedat-zertifikat /usr/local/bin/sedat-zertifikat
sudo sed -i 's#/usr/local/sbin/sedat-zertifikat#/usr/local/bin/sedat-zertifikat#' /etc/letsencrypt/renewal/seals.ppc.at.conf
sudo rm -f /usr/local/sbin/sedat-zertifikat
sudo certbot renew --dry-run
```

Once everything runs from `/opt`, the old folder in the home directory can go: `rm -rf ~/ppc-sealservice ~/sedat`.

### Switching to the complete configurations (servers before 0.1.12)

Up to 0.1.11 certbot (`--nginx`, `--apache`) wrote HTTPS into the files itself. Since 0.1.12 there are complete files from `deploy/`; the existing certificate stays valid (same path).

nginx:

```bash
sudo install -d -m 755 /var/www/letsencrypt
sudo install -m 644 /opt/ppc-sealservice/deploy/nginx/seals.ppc.at /etc/nginx/sites-available/seals.ppc.at
sudo nginx -t
sudo systemctl reload nginx
sudo certbot reconfigure --cert-name seals.ppc.at --webroot -w /var/www/letsencrypt --deploy-hook "systemctl reload nginx"
```

Apache (the file `seals.ppc.at-le-ssl.conf` created by certbot is no longer needed):

```bash
sudo install -d -m 755 /var/www/letsencrypt
sudo a2enmod ssl headers proxy proxy_http rewrite http2
sudo a2dissite seals.ppc.at-le-ssl
sudo rm -f /etc/apache2/sites-available/seals.ppc.at-le-ssl.conf
sudo install -m 644 /opt/ppc-sealservice/deploy/apache/seals.ppc.at.conf /etc/apache2/sites-available/seals.ppc.at.conf
sudo apache2ctl configtest
sudo systemctl reload apache2
sudo certbot reconfigure --cert-name seals.ppc.at --webroot -w /var/www/letsencrypt --deploy-hook "systemctl reload apache2"
```

Then `sudo certbot renew --dry-run` and the acceptance check from section 11.
