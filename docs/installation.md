# Installation ab Debian 13

Stand 0.1.6 (10.12.2026). Ziel: ein Server für `seals.ppc.at`, ausgehend von einem frisch installierten **Debian 13 „trixie“** (nur Grundsystem und SSH-Server, sonst nichts). Verwandte Anleitungen: [neustart.md](neustart.md), [fehlersuche.md](fehlersuche.md).

## Wichtig vorab: Was heute lauffähig ist

Im Repository gibt es derzeit nur die Bibliothek `seal-log` (Teil D1 Kern, begonnen). Das ausführbare Programm `seal-api` und der Speicher `seal-store` sind **noch nicht geschrieben**. Diese Anleitung bringt den Server deshalb so weit, wie es heute geht:

| Teil | Abschnitt | Heute |
|---|---|---|
| Grundsystem, Benutzer, SSH, Firewall, Zeit, Updates | 1 bis 6 | **vollständig** |
| Rust, Quellcode holen, bauen, Tests | 7 | **vollständig**, Tests müssen grün sein |
| PostgreSQL, Datenverzeichnis, Konfiguration | 8 | vorbereitet (Datenbank leer) |
| nginx mit TLS-Zertifikat für `seals.ppc.at` | 9 | **vollständig**, liefert bis D1 eine Platzhalterseite |
| Dienst `seal-api` unter systemd | 10 | **ab D1**: Einheit liegt bereit, wird erst aktiviert, wenn es das Programm gibt |

Die Namen der Einstellungen in `/etc/seal/seal.env` (Abschnitt 8) sind ein **Entwurf** und werden mit `seal-api` endgültig festgelegt; diese Datei wird dann mit angepasst.

## Schreibweise

* **Befehle auf dem Debian-Server** sind Bash. Bis Abschnitt 2 als `root`, danach als Verwaltungsbenutzer mit `sudo`.
* **Befehle auf dem Windows-PC** sind PowerShell und als solche gekennzeichnet.
* Platzhalter: `admin` = Name des Verwaltungsbenutzers (frei wählbar, z. B. `wolfgang`), `SERVER-IP` = öffentliche IPv4-Adresse des Servers.

## Voraussetzungen

* Server (VM) mit Debian 13, mindestens 2 vCPU, 4 GB RAM, 40 GB Platte; öffentliche IPv4 (und gern IPv6).
* DNS: A-Eintrag (und AAAA) `seals.ppc.at` zeigt auf den Server. Ohne diesen Eintrag scheitert das Zertifikat in Abschnitt 9.
* Bei der Debian-Installation gewählt: nur „SSH server“ und „Standard-Systemwerkzeuge“, keine Oberfläche. Root-Passwort ist bekannt.
* Windows-PC mit OpenSSH-Client (bei Windows 10/11 dabei; prüfen mit `ssh -V` in PowerShell).

## 1. SSH-Schlüssel auf dem Windows-PC anlegen

Nur einmal nötig. Falls `$env:USERPROFILE\.ssh\id_ed25519` schon existiert, überspringen.

```powershell
ssh-keygen -t ed25519 -C "admin@seals.ppc.at"
Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub
```

Die zweite Zeile zeigt den öffentlichen Schlüssel (eine Zeile, beginnt mit `ssh-ed25519`). Er wird in Abschnitt 2 gebraucht.

## 2. Grundpakete und Verwaltungsbenutzer (als root)

Erste Anmeldung mit Passwort (an der Konsole der VM oder per `ssh root@SERVER-IP`, falls Root-Login mit Passwort erlaubt ist):

```bash
apt update
apt full-upgrade -y
apt install -y sudo curl ca-certificates git gnupg locales tzdata
```

Sprache und Zeitzone (Zeiten in Logs und Siegeln: Wien):

```bash
sed -i 's/^# *de_AT.UTF-8/de_AT.UTF-8/' /etc/locale.gen
locale-gen
update-locale LANG=de_AT.UTF-8
timedatectl set-timezone Europe/Vienna
hostnamectl set-hostname seals
```

Verwaltungsbenutzer mit `sudo` anlegen (fragt nach einem Passwort; das wird für `sudo` gebraucht):

```bash
adduser admin
usermod -aG sudo admin
install -d -m 700 -o admin -g admin /home/admin/.ssh
```

Öffentlichen Schlüssel vom Windows-PC übertragen. In **PowerShell** auf dem PC (fragt nach dem Passwort von `admin`):

```powershell
Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub | ssh admin@SERVER-IP "cat >> ~/.ssh/authorized_keys; chmod 600 ~/.ssh/authorized_keys"
ssh admin@SERVER-IP
```

Die zweite Zeile muss **ohne Passwortabfrage** anmelden (höchstens die Passphrase des Schlüssels). Erst dann weiter.

## 3. SSH absichern

Ab hier als `admin`. **Die bestehende Sitzung offen lassen**, bis die Anmeldung in einem zweiten Fenster geklappt hat; sonst sperrt man sich bei einem Fehler aus.

```bash
sudo tee /etc/ssh/sshd_config.d/10-ppc.conf >/dev/null <<'EOF'
PermitRootLogin no
PasswordAuthentication no
KbdInteractiveAuthentication no
PubkeyAuthentication yes
AllowUsers admin
X11Forwarding no
MaxAuthTries 3
EOF
sudo sshd -t
sudo systemctl reload ssh
```

`sshd -t` darf nichts ausgeben. Dann in einem **zweiten PowerShell-Fenster** prüfen:

```powershell
ssh admin@SERVER-IP
```

## 4. Firewall (nftables)

Offen bleiben nur SSH (22), HTTP (80, für das Zertifikat und die Umleitung) und HTTPS (443).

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

Danach im zweiten PowerShell-Fenster noch einmal `ssh admin@SERVER-IP` testen.

Schutz gegen wiederholte Anmeldeversuche:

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

## 5. Uhrzeit (chrony)

Checkpoints, Tagessiegel und Zeitstempel brauchen eine genaue Uhr. chrony ersetzt `systemd-timesyncd`.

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

In `chronyc tracking` soll „Leap status: Normal“ stehen und „System time“ unter einigen Millisekunden liegen.

## 6. Automatische Sicherheitsupdates

```bash
sudo apt install -y unattended-upgrades apt-listchanges needrestart
echo 'unattended-upgrades unattended-upgrades/enable_auto_updates boolean true' | sudo debconf-set-selections
sudo dpkg-reconfigure -f noninteractive unattended-upgrades
sudo systemctl status unattended-upgrades --no-pager
```

Es werden nur Sicherheitsupdates von Debian eingespielt, ohne automatischen Neustart. Wann ein Neustart fällig ist, steht in [neustart.md](neustart.md).

## 7. Rust, Quellcode, Bauen und Testen

Debian 13 liefert ein älteres Rust als die verlangte Version 1.88; deshalb kommt Rust über `rustup` (nur für den Benutzer `admin`, nicht systemweit).

```bash
sudo apt install -y build-essential pkg-config
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --component clippy,rustfmt
source "$HOME/.cargo/env"
rustc --version
```

`rustc --version` muss 1.88 oder neuer zeigen.

Quellcode holen (das Repository ist öffentlich, keine Anmeldung nötig) und auf die gewünschte Version stellen:

```bash
git clone https://github.com/WPreier/ppc-sealservice.git ~/ppc-sealservice
cd ~/ppc-sealservice
git tag --list 'v*'
git checkout main
```

Für einen festen Stand statt `main` den Tag auschecken, z. B. `git checkout v0.1.6`.

Prüfen und bauen:

```bash
bash ci/version.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release --workspace
```

Alle fünf Befehle müssen ohne Fehler durchlaufen; `cargo test` meldet am Ende `test result: ok`. Heute entsteht dabei nur die Bibliothek `seal-log`, noch kein Programm.

## 8. Dienstbenutzer, Verzeichnisse, PostgreSQL, Konfiguration

Der Dienst läuft später unter einem eigenen Systembenutzer `seal` ohne Anmeldung.

```bash
sudo adduser --system --group --home /var/lib/seal --shell /usr/sbin/nologin seal
sudo install -d -m 750 -o seal -g seal /var/lib/seal /var/lib/seal/kacheln
sudo install -d -m 750 -o root -g seal /etc/seal
sudo install -d -m 755 /var/www/seals
```

PostgreSQL (Debian 13: Version 17) mit Datenbank `seal`. Anmeldung über den lokalen Socket mit dem gleichnamigen Systembenutzer (`peer`), daher kein Passwort:

```bash
sudo apt install -y postgresql
sudo systemctl enable --now postgresql
sudo -u postgres createuser seal
sudo -u postgres createdb -O seal seal
sudo -u seal psql -d seal -c 'select version();'
```

Die letzte Zeile muss die PostgreSQL-Version ausgeben. Die Tabellen legt `seal-store` später selbst an.

Konfiguration (**Entwurf**, siehe oben):

```bash
sudo tee /etc/seal/seal.env >/dev/null <<'EOF'
# PPC-Siegel – Einstellungen für seal-api (Entwurf, wird mit D1 festgelegt)
SEAL_ADRESSE=127.0.0.1:8080
SEAL_DATENBANK=postgresql:///seal?host=/run/postgresql
SEAL_DATEN=/var/lib/seal
SEAL_LOG_NAME=seals.ppc.at/log
RUST_LOG=info
EOF
sudo chown root:seal /etc/seal/seal.env
sudo chmod 640 /etc/seal/seal.env
```

Geheimnisse (HMAC-Schlüssel der Mandanten, Zugang zur Signier-VM, S3-Zugang für WORM) kommen **nicht** in diese Datei, sondern werden mit D1 als systemd-Credentials abgelegt; die Signaturschlüssel selbst liegen nie auf diesem Server (siehe [architektur.md](architektur.md)).

## 9. nginx und TLS-Zertifikat

```bash
sudo apt install -y nginx certbot python3-certbot-nginx
sudo tee /var/www/seals/index.html >/dev/null <<'EOF'
<!doctype html><meta charset="utf-8"><title>PPC-Siegel</title><h1>PPC-Siegel</h1><p>Dienst in Vorbereitung.</p>
EOF
sudo tee /etc/nginx/sites-available/seals.ppc.at >/dev/null <<'EOF'
server {
    listen 80;
    listen [::]:80;
    server_name seals.ppc.at;

    root /var/www/seals;
    server_tokens off;
    client_max_body_size 1m;

    # Ab D1: Anfragen an seal-api weiterreichen (die Zeilen mit "#" dann aktivieren)
    # location /v1/     { proxy_pass http://127.0.0.1:8080; proxy_set_header Host $host; proxy_set_header X-Forwarded-For $remote_addr; proxy_set_header X-Forwarded-Proto $scheme; }
    # location /log/    { proxy_pass http://127.0.0.1:8080; }
    # location /siegel/ { proxy_pass http://127.0.0.1:8080; }
    # location /schluessel/ { proxy_pass http://127.0.0.1:8080; }

    location / { try_files $uri $uri/ =404; }
}
EOF
sudo ln -sf /etc/nginx/sites-available/seals.ppc.at /etc/nginx/sites-enabled/seals.ppc.at
sudo rm -f /etc/nginx/sites-enabled/default
sudo nginx -t
sudo systemctl reload nginx
```

Zertifikat von Let's Encrypt holen; certbot trägt HTTPS und die Umleitung von HTTP selbst in die nginx-Datei ein und erneuert das Zertifikat automatisch (systemd-Timer `certbot.timer`):

```bash
sudo certbot --nginx -d seals.ppc.at --redirect --agree-tos -m preier@ppc.at --no-eff-email
sudo certbot renew --dry-run
systemctl list-timers certbot.timer --no-pager
```

Prüfen vom **Windows-PC** (PowerShell):

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Erwartet: `200`.

## 10. Dienst `seal-api` unter systemd (ab D1)

Diese Einheit kann schon jetzt angelegt werden. **Aktivieren erst, wenn es das Programm `seal-api` gibt**; vorher scheitert der Start.

```bash
sudo tee /etc/systemd/system/seal-api.service >/dev/null <<'EOF'
[Unit]
Description=PPC-Siegel API (seals.ppc.at)
Documentation=https://github.com/WPreier/ppc-sealservice
After=network-online.target postgresql.service
Wants=network-online.target
Requires=postgresql.service

[Service]
Type=simple
User=seal
Group=seal
EnvironmentFile=/etc/seal/seal.env
ExecStart=/usr/local/bin/seal-api
Restart=on-failure
RestartSec=5s

# Härtung
NoNewPrivileges=yes
ProtectSystem=strict
ProtectHome=yes
PrivateTmp=yes
PrivateDevices=yes
ProtectKernelTunables=yes
ProtectKernelModules=yes
ProtectControlGroups=yes
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
RestrictNamespaces=yes
LockPersonality=yes
MemoryDenyWriteExecute=yes
SystemCallFilter=@system-service
CapabilityBoundingSet=
ReadWritePaths=/var/lib/seal

[Install]
WantedBy=multi-user.target
EOF
sudo systemctl daemon-reload
```

Sobald `seal-api` existiert (neue Version in `main`):

```bash
cd ~/ppc-sealservice
git pull
cargo build --locked --release --workspace
sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api
sudo systemctl enable --now seal-api
curl -fsS http://127.0.0.1:8080/v1/gesund
```

Danach in der nginx-Datei die `location`-Zeilen für `/v1/`, `/log/`, `/siegel/` und `/schluessel/` aktivieren und `sudo nginx -t` sowie `sudo systemctl reload nginx` ausführen.

## 11. Abnahme

Alles grün, wenn diese Befehle das Erwartete zeigen:

```bash
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql nginx unattended-upgrades
chronyc tracking | grep -E 'Leap status|System time'
sudo -u seal psql -d seal -c 'select 1;'
sudo nginx -t
curl -fsSI https://seals.ppc.at/ | head -1
```

* `systemctl --failed`: „0 loaded units listed“.
* `systemctl is-active`: jede Zeile `active`.
* `curl`: `HTTP/2 200` (oder `HTTP/1.1 200`).
* Ab D1 zusätzlich `systemctl is-active seal-api` = `active` und `curl -fsS https://seals.ppc.at/v1/gesund` ohne Fehler.

Was bei einem Fehler zu tun ist, steht in [fehlersuche.md](fehlersuche.md).
