# Installation ab Debian 13

*English: [installation.md](en/installation.md)*

Stand 0.4.2 (23.12.2026). Ziel: ein Server für `seals.ppc.at`, ausgehend von einem frisch installierten **Debian 13 „trixie“** (nur Grundsystem und SSH-Server, sonst nichts). Verwandte Anleitungen: [neustart.md](neustart.md), [fehlersuche.md](fehlersuche.md).

## Wichtig vorab: Was heute lauffähig ist

Ab Version 0.2.0 gibt es das Programm **`seal-api`** (Meilenstein D1, erster Teil): Hashes annehmen, öffentliches Log mit Kacheln, signierte Checkpoints (Ed25519 + ML-DSA-65), Nachweise, Mandanten. Noch nicht dabei sind die Tagessiegel mit qualifiziertem Zeitstempel und die WORM-Ablage (D1, zweiter Teil). Diese Anleitung bringt den Server bis zum laufenden Dienst:

| Teil | Abschnitt | Heute |
|---|---|---|
| Grundsystem, Benutzer, SSH, Firewall, Zeit, Updates | 1 bis 6 | **vollständig** |
| Rust, Quellcode holen, bauen, Tests | 7 | **vollständig**, Tests müssen grün sein |
| PostgreSQL, Datenverzeichnis, Konfiguration | 8 | vorbereitet (Datenbank leer) |
| Eingang mit TLS-Zertifikat für `seals.ppc.at`: nginx, Apache oder sedat | 9 | **vollständig** |
| Dienst `seal-api` unter systemd, Signaturschlüssel, erster Mandant | 10 | **vollständig** (ab 0.2.0) |
| Portal: Webseiten in 22 Sprachen (statisch, Stufe 1) | 9, 10a | **vollständig** (ab 0.3.0); Anmeldung, Login und Support folgen ab 0.5.0 |

Alle Konfigurationsdateien liegen im Repository unter [`deploy/`](../deploy/README.md). Die Einstellungen in `/etc/seal/seal.env` (Abschnitt 8) sind ab 0.2.0 festgelegt; `seal-api hilfe` zeigt sie mit ihren Standardwerten. Verwaltungsbefehle und Journal sprechen Deutsch oder Englisch (`SEAL_SPRACHE=en`), siehe [sprachen.md](sprachen.md).

## Schreibweise

* **Befehle auf dem Debian-Server** sind Bash. Bis Abschnitt 2 als `root`, danach als Verwaltungsbenutzer mit `sudo`.
* **Befehle auf dem Windows-PC** sind PowerShell und als solche gekennzeichnet.
* Verwaltungsbenutzer: **`sealsadmin`** (Vorgabe; mit diesem Benutzer meldet man sich per SSH an und arbeitet mit `sudo`). Der Dienst selbst läuft getrennt davon unter dem Systembenutzer `seal` ohne Anmeldung (Abschnitt 8).
* Port: `seal-api` lauscht standardmäßig nur lokal auf **`127.0.0.1:8092`** (Einstellung `SEAL_ADRESSE` in `/etc/seal/seal.env`); von außen erreichbar sind nur 80 und 443 über den Eingang.
* Platzhalter: `SERVER-IP` = öffentliche IPv4-Adresse des Servers.

## Voraussetzungen

* Server (VM) mit Debian 13, mindestens 2 vCPU, 4 GB RAM, 40 GB Platte; öffentliche IPv4 (und gern IPv6).
* DNS: A-Eintrag (und AAAA) `seals.ppc.at` zeigt auf den Server. Ohne diesen Eintrag scheitert das Zertifikat in Abschnitt 9.
* Bei der Debian-Installation gewählt: nur „SSH server“ und „Standard-Systemwerkzeuge“, keine Oberfläche. Root-Passwort ist bekannt.
* Windows-PC mit OpenSSH-Client (bei Windows 10/11 dabei; prüfen mit `ssh -V` in PowerShell).

## 1. SSH-Schlüssel auf dem Windows-PC anlegen

Nur einmal nötig. Falls `$env:USERPROFILE\.ssh\id_ed25519` schon existiert, überspringen.

```powershell
ssh-keygen -t ed25519 -C "sealsadmin@seals.ppc.at"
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
adduser sealsadmin
usermod -aG sudo sealsadmin
install -d -m 700 -o sealsadmin -g sealsadmin /home/sealsadmin/.ssh
```

Öffentlichen Schlüssel vom Windows-PC übertragen. In **PowerShell** auf dem PC (fragt nach dem Passwort von `sealsadmin`):

```powershell
Get-Content $env:USERPROFILE\.ssh\id_ed25519.pub | ssh sealsadmin@SERVER-IP "cat >> ~/.ssh/authorized_keys; chmod 600 ~/.ssh/authorized_keys"
ssh sealsadmin@SERVER-IP
```

Die zweite Zeile muss **ohne Passwortabfrage** anmelden (höchstens die Passphrase des Schlüssels). Erst dann weiter.

## 3. SSH absichern

Ab hier als `sealsadmin`. Der Inhalt entspricht [`deploy/ssh/10-ppc.conf`](../deploy/ssh/10-ppc.conf) (der Quellcode ist an dieser Stelle noch nicht auf dem Server, daher als Text). **Die bestehende Sitzung offen lassen**, bis die Anmeldung in einem zweiten Fenster geklappt hat; sonst sperrt man sich bei einem Fehler aus.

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

`sshd -t` darf nichts ausgeben. Dann in einem **zweiten PowerShell-Fenster** prüfen:

```powershell
ssh sealsadmin@SERVER-IP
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

Danach im zweiten PowerShell-Fenster noch einmal `ssh sealsadmin@SERVER-IP` testen.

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

Debian 13 liefert ein älteres Rust als die verlangte Version 1.88; deshalb kommt Rust über `rustup`. `rustup` installiert **nur für den angemeldeten Benutzer** (nach `~/.cargo` und `~/.rustup`), nicht systemweit. Deshalb alles in diesem Abschnitt **als `sealsadmin`** ausführen, nicht als root und nicht mit `sudo`. Wer Rust unter einem anderen Benutzer installiert hat, hat es für `sealsadmin` nicht.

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

* `whoami` muss `sealsadmin` zeigen.
* `source "$HOME/.cargo/env"` macht `cargo` in **dieser** Sitzung bekannt; die Zeile in `~/.bashrc` sorgt dafür, dass es in jeder neuen Sitzung bekannt ist.
* `command -v cargo` muss `/home/sealsadmin/.cargo/bin/cargo` zeigen, `rustc --version` 1.88 oder neuer.

Meldet ein späterer Befehl `cargo: Kommando nicht gefunden`, siehe [fehlersuche.md](fehlersuche.md), „Bauen oder Tests scheitern“.

Quellcode holen (das Repository ist öffentlich, keine Anmeldung nötig) und auf die gewünschte Version stellen. **Installationsverzeichnis ist immer `/opt/ppc-sealservice`**; es gehört `sealsadmin`, damit ohne `sudo` gebaut werden kann. Fertige Programme kommen immer nach `/usr/local/bin`.

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/ppc-sealservice
git clone https://github.com/WPreier/ppc-sealservice.git /opt/ppc-sealservice
cd /opt/ppc-sealservice
git tag --list 'v*'
git checkout main
```

Für einen festen Stand statt `main` den Tag auschecken, z. B. `git checkout v0.1.6`.

Prüfen und bauen, **als `sealsadmin` und ohne `sudo`** (nicht als root: sonst gehören Dateien in `target/` root, und spätere Builds als `sealsadmin` scheitern mit `Permission denied`):

```bash
whoami
bash ci/version.sh
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release --workspace
cargo run --locked --release -p portal-build
```

`whoami` muss `sealsadmin` zeigen; alle weiteren Befehle müssen ohne Fehler durchlaufen, `cargo test` meldet am Ende `test result: ok`, `portal-build` meldet `… Dateien nach portal/dist geschrieben.` (die Webseiten des Portals, ab 0.3.0; siehe [portal.md](portal.md)).

Dabei entsteht das Programm `target/release/seal-api` (ab 0.2.0); es wird in Abschnitt 10 nach `/usr/local/bin` kopiert. `cargo test` braucht keine Datenbank; der Ablauftest mit PostgreSQL läuft nur, wenn `SEAL_TEST_DATENBANK` gesetzt ist (in der CI), sonst meldet er „übersprungen“ und zählt als bestanden.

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

Die letzte Zeile muss die PostgreSQL-Version ausgeben. Die Tabellen legt `seal-api` beim ersten Start selbst an.

Konfiguration [`deploy/seal.env`](../deploy/seal.env):

```bash
sudo install -m 640 -o root -g seal /opt/ppc-sealservice/deploy/seal.env /etc/seal/seal.env
```

Geheimnisse kommen **nicht** in diese Datei: Die HMAC-Schlüssel der Mandanten liegen in der Datenbank (Abschnitt 10), die Signaturschlüssel der Checkpoints in `/etc/seal/signatur.key` (nur root, an den Dienst über systemd `LoadCredential` gereicht). Das ist eine Übergangslösung, bis die Signier-VM steht (siehe [architektur.md](architektur.md)).

## 9. Eingang: nginx, Apache oder sedat

Von außen erreichbar (Port 80 und 443) ist genau **ein** Programm, der Eingang. Er hält das TLS-Zertifikat für `seals.ppc.at` und reicht Anfragen an `seal-api` weiter (`127.0.0.1:8092`, Abschnitt 10). Drei Varianten sind beschrieben; **nur eine davon einrichten**. Die Konfigurationsdateien liegen im Repository unter [`deploy/`](../deploy/README.md) und werden von dort kopiert (der Quellcode liegt seit Abschnitt 7 in `/opt/ppc-sealservice`).

| Variante | Wann | Solange `seal-api` nicht läuft | Zertifikat |
|---|---|---|---|
| **9A nginx** | einfachste Einrichtung, mit Ratenbegrenzung | Platzhalterseite `200`, API `502` | certbot (webroot), automatisch, ohne Unterbrechung |
| **9B Apache** | wenn Apache bevorzugt wird (keine Ratenbegrenzung je IP) | Platzhalterseite `200`, API `503` | certbot (webroot), automatisch, ohne Unterbrechung |
| **9C sedat** | PPCs eigener Reverse-Proxy ([WPreier/sedat](https://github.com/WPreier/sedat)) mit Ratenbegrenzung, Sperren, Sandbox (Landlock, seccomp) und Audit-Log; geplant als gemeinsamer Eingang aller PPC-Dienste (ShopPlan Kap. 28) | reiner Proxy, antwortet `503` („all upstreams down“) | certbot mit einigen Sekunden Unterbrechung je Erneuerung (alle 60 Tage) oder sedats eigenes ACME DNS-01 |

Wechsel später: den alten Eingang abschalten (`sudo systemctl disable --now nginx`, `apache2` oder `sedat`), bevor der neue startet; sonst ist Port 80/443 belegt. Ein vorhandenes Zertifikat von certbot bleibt gültig und kann weiterverwendet werden.

### 9A. nginx

Konfiguration: [`deploy/nginx/seals.ppc.at`](../deploy/nginx/seals.ppc.at), vollständig für den Dienst PPC-Seal:

| Teil | Inhalt |
|---|---|
| Port 80 | nur `/.well-known/acme-challenge/` (Let's Encrypt) aus `/var/www/letsencrypt`, alles andere mit `308` auf HTTPS |
| Port 443 | TLS 1.2/1.3, HTTP/2, Zertifikat aus `/etc/letsencrypt/live/seals.ppc.at/` |
| `/v1/` | an `seal-api` (`127.0.0.1:8092`, Keepalive), Ratenbegrenzung 20 Anfragen/s je IP (Spitze 40), sonst `429` |
| `/log/`, `/seals/`, `/keys/` | an `seal-api` |
| `/` und alles andere | Portal (statische Seiten) aus `/var/www/seals`, nur `GET`/`HEAD`; eigene Fehlerseiten; Köpfe aus `/etc/nginx/snippets/ppc-seal-portal.conf` (CSP ohne `unsafe-inline`, `nosniff`, `no-referrer`, COOP/CORP) |
| Grenzen | 1 MiB je Anfrage, 15 s für Kopf und Körper, 30 s Wartezeit auf `seal-api` |
| Köpfe | HSTS ein Jahr, `nosniff`, `no-referrer`, CSP `default-src 'none'`; `X-Real-IP` und `X-Forwarded-For` werden gesetzt, nicht angehängt (nicht fälschbar) |
| Logs | `/var/log/nginx/seals-access.log`, `seals-error.log` |

Getestet am 10.12.2026 mit Testzertifikat und einer Attrappe für `seal-api`: Umleitung `308`, ACME-Pfad `200`, API und Log über HTTP/2 `200`, unbekannte Pfade `404`, ab der 51. Anfrage in Folge `429`.

Weil die Konfiguration das Zertifikat schon nennt, wird es **vor** dem Start von nginx geholt (certbot öffnet dafür kurz selbst Port 80), danach stellt `certbot reconfigure` die Erneuerung auf `webroot` um: ohne Unterbrechung, mit `reload` von nginx danach.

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

`nginx -t` muss „syntax is ok“ und „test is successful“ melden, `certbot renew --dry-run` „Congratulations, all simulated renewals succeeded“. Bis `seal-api` läuft (Abschnitt 10), antwortet `/v1/` mit `502`; `/` zeigt die Sprachwahl des Portals, `/de/`, `/en/` und die übrigen Sprachen die Startseite.

### 9B. Apache

Konfiguration: [`deploy/apache/seals.ppc.at.conf`](../deploy/apache/seals.ppc.at.conf), vollständig für den Dienst PPC-Seal, gleich aufgebaut wie bei nginx (Port 80 nur ACME und Umleitung, Port 443 mit TLS 1.2/1.3 und HTTP/2, `/v1/`, `/log/`, `/seals/`, `/keys/` an `seal-api`, alles andere Portal aus `/var/www/seals` (nur `GET`/`HEAD`, eigene Fehlerseiten), 1 MiB, 30 s, dieselben Sicherheitsköpfe, `X-Real-IP` und `X-Forwarded-For` gesetzt statt angehängt, Logs `/var/log/apache2/seals-access.log` und `seals-error.log`). **Unterschied:** Apache hat keine Ratenbegrenzung je Client-IP an Bord; wer sie braucht, nimmt nginx oder sedat.

Getestet am 10.12.2026 wie nginx (Umleitung `308`, ACME `200`, API und Log über HTTP/2 `200`, unbekannte Pfade `404`). Debian 13 liefert Apache 2.4 als Paket `apache2`.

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

`apache2ctl configtest` muss `Syntax OK` melden. Bis `seal-api` läuft (Abschnitt 10), antwortet `/v1/` mit `503`.

### 9C. sedat

sedat ist ein Rust-Programm von PPC und wird wie ppc-sealservice aus dem Quellcode gebaut. Grundlage: [sedat docs/INSTALL.md](https://github.com/WPreier/sedat/blob/main/docs/INSTALL.md), [docs/CONFIG.md](https://github.com/WPreier/sedat/blob/main/docs/CONFIG.md) und [docs/OPERATIONS.md](https://github.com/WPreier/sedat/blob/main/docs/OPERATIONS.md), Stand sedat 0.3.3 (**ältere Versionen genügen nicht**, siehe Tabelle).

**Konfiguration** [`deploy/sedat/sedat.toml`](../deploy/sedat/sedat.toml), die wichtigsten Punkte:

| Einstellung | Wert | Warum |
|---|---|---|
| `listen_tls`, `http_redirect_listen` | `0.0.0.0:443`, `0.0.0.0:80` | HTTPS von außen; HTTP leitet mit `308` auf HTTPS um |
| `listen` | `127.0.0.1:8088` | unverschlüsseltes HTTP nur lokal, zum Prüfen mit `curl` |
| `user`, `group` | `sedat` | sedat startet als root (für die Ports), gibt die Rechte danach ab |
| `state_dir`, `admin_socket` | `/var/lib/sedat`, `/var/lib/sedat/admin.sock` | Zustand, Audit-Log und Verwaltungs-Socket; Socket unter `state_dir`, damit die Landlock-Sandbox ihn erlaubt |
| `metrics_listen` | `127.0.0.1:9090` | Prometheus-Werte, nur lokal |
| `[tls]` | `/etc/sedat/tls/fullchain.pem`, `privkey.pem` | Zertifikat von certbot, bei jeder Erneuerung neu geladen |
| Routen `seals.ppc.at` | `/v1`, `/log`, `/seals`, `/keys` → `http://127.0.0.1:8092`; alles andere → `http://127.0.0.1:8094` | `seal-api` (Gesundheitsprüfung alle 10 s auf `/v1/health`) bzw. **Seda** mit dem Portal (Gesundheitsprüfung auf `/de/`); Wiederholung nur für GET/HEAD |
| `strip_prefix` (API-Routen) | `false` | sedat würde sonst `/v1` aus dem Pfad entfernen, bevor es an `seal-api` weiterleitet; ab sedat 0.3.3 |
| `proxy_protocol_outbound` (API-Routen) | `off` | gilt nur für diese Routen, auch wenn sedat für andere Seiten `v2` sendet; ab sedat 0.3.3 |
| `[proxy_protocol] outbound` | `off` | sedat würde sonst das PROXY-Protokoll v2 an `seal-api` senden, das `seal-api` (noch) nicht versteht |
| `[limits]` | 1024 Verbindungen, 1 MiB je Anfrage, 100 Anfragen/s je IP (Route: 20/s), Sperre 10 min nach 20 Verstößen | passt zu `MemoryMax=512M` und `LimitNOFILE` in der systemd-Einheit von sedat |
| `[security_headers]` | HSTS ein Jahr mit Subdomains, CSP `default-src 'none'` | für API und Log; die Portal-Route setzt mit `response_headers` ihre eigene CSP (ohne `unsafe-inline`) und `nosniff`, `no-referrer`, COOP, CORP |
| `[embedded_docs]` | aus | sedats eingebaute Doku nicht unter `seals.ppc.at` zeigen |
| `[logging] audit_jsonl` | `/var/lib/sedat/audit.jsonl` | Sperren, Reloads, Anmeldefehler als JSON-Zeilen |

Läuft sedat schon für andere Seiten (wie auf kmbhelp), nur den Block `[[routes.hosts]]` für `seals.ppc.at` mit seinen fünf `[[routes.hosts.paths]]` in die vorhandene `/etc/sedat/sedat.toml` übernehmen (gibt es den Block dort schon, tauscht ihn [`seal-sedat-block`](../deploy/sedat/seal-sedat-block) aus, siehe Abschnitt 12) und das Zertifikat für `seals.ppc.at` ergänzen; die globalen Abschnitte bleiben, wie sie sind.

Getestet mit sedat 0.2.17 (10.12.2026): `--validate` ohne Fehler; mit Testzertifikat und einer Attrappe für `seal-api` liefert sedat über HTTPS (HTTP/2) die Antwort mit allen Sicherheitsköpfen, HTTP leitet um, `health`, `ready` und `selftest` melden `OK`, Landlock und seccomp sind aktiv, und ein neues Zertifikat wird per Reload ohne Neustart übernommen.

**Bauen und installieren:**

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

Für einen festen Stand vor dem Bauen den Tag auschecken, z. B. `git checkout v0.3.3`.

**Benutzer, Verzeichnisse, Konfiguration:**

```bash
sudo adduser --system --group --home /var/lib/sedat --shell /usr/sbin/nologin sedat
sudo install -d -m 750 -o root -g sedat /etc/sedat /etc/sedat/tls
sudo install -d -m 750 -o sedat -g sedat /var/lib/sedat
sudo install -m 640 -o root -g sedat /opt/ppc-sealservice/deploy/sedat/sedat.toml /etc/sedat/sedat.toml
sudo install -m 755 /opt/ppc-sealservice/deploy/sedat/sedat-zertifikat /usr/local/bin/sedat-zertifikat
```

**Zertifikat** mit certbot im Modus `standalone`: certbot öffnet dafür kurz selbst Port 80. Deshalb hält certbot sedat bei jeder Erneuerung für einige Sekunden an (`--pre-hook`, `--post-hook`), und der Hook [`sedat-zertifikat`](../deploy/sedat/sedat-zertifikat) kopiert das neue Zertifikat nach `/etc/sedat/tls/`. Er schreibt mit `cat` in die bestehende Datei, weil sedats Landlock-Sandbox den Zugriff an genau diese Datei bindet; eine ersetzte Datei könnte sedat nach einem Reload nicht mehr lesen.

```bash
sudo apt install -y certbot
sudo certbot certonly --standalone -d seals.ppc.at --agree-tos -m preier@ppc.at --no-eff-email --pre-hook "systemctl stop sedat" --post-hook "systemctl start sedat" --deploy-hook /usr/local/bin/sedat-zertifikat
sudo ls -l /etc/sedat/tls
sudo certbot renew --dry-run
```

Beim ersten Mal melden die Hooks, dass es `sedat.service` noch nicht gibt; das ist harmlos. `ls` muss `fullchain.pem` und `privkey.pem` mit `root sedat` und `-rw-r-----` zeigen. certbot merkt sich die Hooks für die automatische Erneuerung (`certbot.timer`).

Ohne Unterbrechung bei der Erneuerung geht es mit sedats eigenem ACME DNS-01 (Abschnitt `[acme]` in der Konfiguration, TXT-Eintrag `_acme-challenge.seals.ppc.at` beim DNS-Anbieter, automatisch über Cloudflare oder einen Webhook): [sedat docs/ACME_DNS01.md](https://github.com/WPreier/sedat/blob/main/docs/ACME_DNS01.md). Dann `[tls]` auf `enabled = false` und den certbot-Teil weglassen.

**Konfiguration prüfen und Dienst einrichten** (die systemd-Einheit kommt unverändert aus dem sedat-Repository und startet mit `Type=notify` und Watchdog; die kleine Ergänzung [`override.conf`](../deploy/sedat/override.conf) verhindert, dass systemd `/var/lib/sedat` bei jedem Start root zuordnet, denn sedat schreibt dort nach dem Abgeben der Rechte als Benutzer `sedat`):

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

`--validate` meldet `Config OK (schema_version=1)`, `health` meldet `OK healthy`, `selftest` beginnt mit `OK selftest` und listet jede Prüfung mit `PASS`. Bis `seal-api` läuft (Abschnitt 10), meldet das Journal alle 10 s `upstream health: down` und `https://seals.ppc.at/` antwortet mit `503`; das ist bis dahin erwartet.

**Seda für das Portal.** sedat ist ein reiner Proxy; die Webseiten liefert [Seda](https://github.com/WPreier/seda) aus dem RAM aus (Stand Seda 0.2.11). Läuft Seda schon auf dem Server (wie auf kmbhelp für PPCWeb), bekommt PPC-Seal nur eine eigene Site: den Block aus [`deploy/seda/ppc-seal.toml`](../deploy/seda/ppc-seal.toml) an `/etc/seda/seda.toml` anhängen. Sonst Seda zuerst nach [Seda docs/INSTALL.md](https://github.com/WPreier/seda/blob/main/docs/INSTALL.md) einrichten.

```bash
sudo install -m 755 /opt/ppc-sealservice/deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
sudo cp /etc/seda/seda.toml /etc/seda/seda.toml.vor-ppc-seal
grep -q 'sites.ppcseal' /etc/seda/seda.toml || cat /opt/ppc-sealservice/deploy/seda/ppc-seal.toml | sudo tee -a /etc/seda/seda.toml > /dev/null
sudo seda --config /etc/seda/seda.toml --validate
sudo systemctl restart seda
curl -sSI http://127.0.0.1:8094/de/ | head -1
```

`--validate` meldet keine Fehler, `curl` zeigt `HTTP/1.1 200 OK`. Eine neue Site braucht einen Neustart von Seda; neue Inhalte später nur noch `seal-portal-veroeffentlichen` (lädt Seda selbst neu).

Neue sedat-Version einspielen: [sedat docs/UPDATE.md](https://github.com/WPreier/sedat/blob/main/docs/UPDATE.md); Kurzform in [neustart.md](neustart.md).

### Prüfen vom Windows-PC

PowerShell:

```powershell
Invoke-WebRequest https://seals.ppc.at/ -UseBasicParsing | Select-Object StatusCode
```

Erwartet bei nginx und Apache: `200`. Bei sedat `200`, sobald `seal-api` läuft; vorher eine Fehlermeldung mit `503`, wichtig ist dann nur, dass es **kein** Zertifikatsfehler ist.

## 10. Dienst `seal-api` unter systemd

Voraussetzung: Abschnitte 7 (gebaut, `target/release/seal-api` vorhanden) und 8 (Benutzer `seal`, PostgreSQL, `/etc/seal/seal.env`). Bauen geschieht **als `sealsadmin` ohne `sudo`**; nur Kopieren und Dienstverwaltung brauchen `sudo`.

Programm nach `/usr/local/bin` und prüfen:

```bash
whoami
cd /opt/ppc-sealservice
sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api
seal-api version
```

`seal-api version` muss die Version aus dem [CHANGELOG](../CHANGELOG.md) zeigen (z. B. `seal-api 0.2.0`).

**Signaturschlüssel** anlegen (nur einmal; eine vorhandene Datei **nie überschreiben**, sonst passen neue Checkpoints nicht mehr zu den veröffentlichten Schlüsseln):

```bash
sudo test -e /etc/seal/signatur.key && echo "Schlüssel schon vorhanden, NICHT neu erzeugen"
sudo sh -c 'umask 077; test -e /etc/seal/signatur.key || /usr/local/bin/seal-api schluessel erzeugen > /etc/seal/signatur.key'
sudo ls -l /etc/seal/signatur.key
sudo seal-api schluessel zeigen
```

`ls -l` muss `-rw------- 1 root root` zeigen. `schluessel zeigen` gibt zwei Zeilen aus (Ed25519 und ML-DSA-65) mit den öffentlichen Prüfschlüsseln. Die Datei `/etc/seal/signatur.key` zusätzlich sicher außerhalb des Servers aufbewahren (z. B. verschlüsselt im Passwortmanager); ohne sie kann nach einem Plattenausfall niemand mehr mit demselben Schlüssel weitersignieren.

Dienst einrichten und starten:

```bash
sudo install -m 644 /opt/ppc-sealservice/deploy/systemd/seal-api.service /etc/systemd/system/seal-api.service
sudo systemctl daemon-reload
sudo systemctl enable --now seal-api
systemctl status seal-api --no-pager
curl -fsS http://127.0.0.1:8092/v1/health
```

`systemctl status` muss `active (running)` zeigen, im Journal stehen `seal-api 0.2.0 lauscht auf 127.0.0.1:8092` und (beim ersten Start) `Checkpoint seals.ppc.at/log/2026: Größe 0`. `curl` antwortet mit `{"checkpoint":0,"database":"ok",…,"status":"healthy",…}`.

Im Eingang ist nichts einzuschalten: Die Konfigurationen aus `deploy/` leiten `/v1/`, `/log/`, `/seals/` und `/keys/` an `seal-api` weiter. nginx und Apache sofort; sedat erkennt `seal-api` über die Gesundheitsprüfung binnen 10 s von selbst (danach liefert auch `/` bei sedat `200`).

**Ersten Mandanten** (Kunden) anlegen; für eigene Tests z. B. „PPC Test“:

```bash
sudo -u seal seal-api mandant anlegen "PPC Test"
sudo -u seal seal-api mandant liste
```

Ausgegeben werden `PPC-Client` (Kennung) und `Schlüssel` (64 Zeichen hex). **Der Schlüssel wird nur dieses eine Mal angezeigt**; sicher an den Kunden geben. Ein verlorener Schlüssel lässt sich nicht wiederherstellen: dann den Mandanten sperren (`sudo -u seal seal-api mandant sperren KENNUNG`) und einen neuen anlegen.

**Probelauf** auf dem Server (KENNUNG und SCHLUESSEL aus der Ausgabe oben einsetzen):

```bash
echo '{"hashes":["9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6"],"reference":"Probelauf"}' > /tmp/rumpf.json
seal-api kopf KENNUNG SCHLUESSEL POST /v1/hashes /tmp/rumpf.json > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt -H 'Content-Type: application/json' --data-binary @/tmp/rumpf.json https://seals.ppc.at/v1/hashes
sleep 65
seal-api kopf KENNUNG SCHLUESSEL GET /v1/proof/9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6 > /tmp/kopf.txt
curl -sS -H @/tmp/kopf.txt https://seals.ppc.at/v1/proof/9dbe3cfc5af797f3516eb7c92f37fe507b83c13017aa9ddb57b9afe25a75a3a6
curl -sS https://seals.ppc.at/log/checkpoint
```

Die erste Antwort enthält `"accepted":[{…,"index":0,…}]`, die zweite (nach dem nächsten Checkpoint) `"format":"ppc-proof/1"` mit Einschlussbeweis und Checkpoint, die dritte den signierten Checkpoint mit zwei Zeilen, die mit `—` beginnen. Jede Anfrage braucht neue Köpfe (`seal-api kopf` erneut aufrufen): eine Nonce gilt nur einmal, die Zeit nur 2 Minuten. Wie ein Kunde dasselbe unter Windows mit PowerShell macht, steht in [api.md](api.md).

## 10a. Portal (Webseiten)

Das Portal sind statische Seiten in 22 Sprachen ([sprachen.md](sprachen.md)), gebaut mit `portal-build` aus `portal/` (Abschnitt 7) und veröffentlicht mit `seal-portal-veroeffentlichen` nach `/var/www/seals` (Abschnitt 9). Aufbau, Sprachen und Tests: [portal.md](portal.md). Nach jeder neuen Version:

```bash
cd /opt/ppc-sealservice
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
curl -sSI https://seals.ppc.at/de/ | grep -iE '^(HTTP|content-security-policy|x-content-type-options)'
curl -sS https://seals.ppc.at/.well-known/security.txt
```

Erwartet: `HTTP/2 200`, die CSP `default-src 'none'; script-src 'self'; …` und `nosniff`; `security.txt` mit `Contact:` und einem `Expires:` rund 180 Tage nach dem Bauen. **Wichtig:** `security.txt` läuft ab; das Portal deshalb mindestens alle sechs Monate neu bauen und veröffentlichen, auch ohne neue Version.

## 11. Abnahme

Alles grün, wenn diese Befehle das Erwartete zeigen (`EINGANG` durch `nginx`, `apache2` oder `sedat` ersetzen):

```bash
systemctl --failed --no-pager
systemctl is-active ssh nftables fail2ban chrony postgresql EINGANG seal-api
chronyc tracking | grep -E 'Leap status|System time'
sudo -u seal psql -d seal -c 'select 1;'
sudo certbot certificates
curl -sSI https://seals.ppc.at/ | head -1
```

* `systemctl --failed`: „0 loaded units listed“.
* `systemctl is-active`: jede Zeile `active`.
* `certbot certificates`: `seals.ppc.at`, „VALID: … days“.
* `curl`: `HTTP/2 200` (bei allen drei Eingängen; bei sedat, sobald Seda die Site `ppcseal` ausliefert).
* Portal: `https://seals.ppc.at/de/` und `/en/` im Browser, Sprachumschalter, Impressum, CRA-Dokumente; `curl -sS https://seals.ppc.at/.well-known/security.txt` zeigt `Contact:` und `Expires:` in der Zukunft.
* Zusätzlich je Eingang: nginx `sudo nginx -t`; Apache `sudo apache2ctl configtest`; sedat `echo selftest | sudo socat - UNIX-CONNECT:/var/lib/sedat/admin.sock`.
* `seal-api`: `systemctl is-active seal-api` = `active`, `curl -fsS https://seals.ppc.at/v1/health` zeigt `"status":"healthy"`, `curl -fsS https://seals.ppc.at/log/checkpoint` zeigt einen Checkpoint mit zwei Signaturzeilen, `curl -fsS https://seals.ppc.at/keys/` dieselben Prüfschlüssel wie `sudo seal-api schluessel zeigen`.

Was bei einem Fehler zu tun ist, steht in [fehlersuche.md](fehlersuche.md).

## 12. Neue Version einspielen

Für einen Server, der schon nach dieser Anleitung läuft. Alles **als `sealsadmin`** ausführen, nicht als root (als root angemeldet: zuerst `su - sealsadmin`). Wurde schon als root geholt oder gebaut, einmalig `sudo chown -R sealsadmin:sealsadmin /opt/ppc-sealservice`. Welche Version gerade ausgecheckt ist und was sich geändert hat:

```bash
cd /opt/ppc-sealservice
git describe --tags
git fetch --tags
git log --oneline HEAD..origin/main
```

Was neu ist, steht im [CHANGELOG](../CHANGELOG.md). Dann holen, prüfen, bauen (`v0.1.10` durch die gewünschte Version ersetzen; für den neuesten Stand `git checkout main` und `git pull --ff-only`). Ohne diesen Schritt bleibt der alte Quellstand liegen; ein Programm mit neuem Namen fehlt dann (z. B. ab 0.4.0 `package(s) portal-build not found`):

```bash
git checkout v0.1.10
source "$HOME/.cargo/env"
rustup update stable
bash ci/version.sh
cargo test --locked --workspace
cargo build --locked --release --workspace
```

Konfigurationsdateien vergleichen. Ab 0.1.12 sind die nginx- und Apache-Dateien vollständig und werden von certbot nicht mehr verändert; sie können wie die übrigen kopiert werden. Wurde der Server vor 0.1.12 mit `certbot --nginx` oder `certbot --apache` eingerichtet, gilt zuerst „Umstellung auf die vollständigen Konfigurationen“ unten.

**Server vor 0.4.0:** Die API-Pfade heißen seit 0.4.0 englisch. Neues `seal-api`, Eingang (nginx, Apache oder sedat) und Portal deshalb **zusammen** einspielen. Bleibt bei sedat die alte `sedat.toml`, fragt es weiter `/v1/gesund` ab, hält `seal-api` für ausgefallen und antwortet auf `/v1/` und `/log/` mit `503`; bei nginx und Apache sind `/seals/` und `/keys/` sonst nicht erreichbar. Datenbank, `/etc/seal/seal.env`, Signaturschlüssel und Mandanten bleiben, wie sie sind. Kundenprogramme anpassen: Tabelle in [api.md](api.md). Die vorige Fassung des Portals heißt jetzt `/var/www/seals.old`; ein vorhandenes `/var/www/seals.alt` kann weg.

```bash
sudo diff -u /etc/ssh/sshd_config.d/10-ppc.conf deploy/ssh/10-ppc.conf
sudo diff -u /etc/seal/seal.env deploy/seal.env
sudo diff -u /etc/systemd/system/seal-api.service deploy/systemd/seal-api.service
sudo diff -u /etc/nginx/snippets/ppc-seal-portal.conf deploy/nginx/ppc-seal-portal.conf
sudo diff -u /etc/nginx/sites-available/seals.ppc.at deploy/nginx/seals.ppc.at
sudo diff -u /etc/apache2/sites-available/seals.ppc.at.conf deploy/apache/seals.ppc.at.conf
sudo diff -u /etc/sedat/sedat.toml deploy/sedat/sedat.toml
```

Keine Ausgabe heißt: gleich. Meldet `diff` „No such file or directory“, ist dieser Teil auf dem Server nicht eingerichtet (z. B. der nicht gewählte Eingang); dann überspringen. Übernehmen, wo es Unterschiede gibt:

```bash
sudo install -m 640 -o root -g seal deploy/seal.env /etc/seal/seal.env
sudo install -m 644 deploy/systemd/seal-api.service /etc/systemd/system/seal-api.service
sudo systemctl daemon-reload
sudo install -m 755 deploy/portal/seal-portal-veroeffentlichen /usr/local/bin/seal-portal-veroeffentlichen
cargo run --locked --release -p portal-build
sudo seal-portal-veroeffentlichen /opt/ppc-sealservice/portal/dist
```

Bei nginx zusätzlich `sudo install -D -m 644 deploy/nginx/ppc-seal-portal.conf /etc/nginx/snippets/ppc-seal-portal.conf` und `sudo install -m 644 deploy/nginx/seals.ppc.at /etc/nginx/sites-available/seals.ppc.at`, dann `sudo nginx -t` und `sudo systemctl reload nginx`. Bei Apache die Datei aus `deploy/apache/` kopieren, `sudo apache2ctl configtest`, `sudo systemctl reload apache2`. **Server vor 0.3.0:** `/var/www/seals` enthält nur die alte Startseite; `seal-portal-veroeffentlichen` ersetzt sie durch das Portal. Bei sedat einmalig Seda wie in Abschnitt 9C („Seda für das Portal“) einrichten und die Routen übernehmen.

Bei sedat: Bedient sedat **nur** `seals.ppc.at`, `sudo install -m 640 -o root -g sedat deploy/sedat/sedat.toml /etc/sedat/sedat.toml`. Bedient es auch andere Seiten (wie auf kmbhelp), die Datei **nie ersetzen**, sonst gehen deren Routen verloren: nur den Block `[[routes.hosts]]` für `seals.ppc.at` mit seinen `[[routes.hosts.paths]]` austauschen. Das macht `sudo bash deploy/sedat/seal-sedat-block`: ohne weiteres Wort prüft es nur und zeigt den Unterschied, mit `uebernehmen` sichert es die Datei, tauscht den Block und lädt sedat neu, mit `zurueck` holt es die Sicherung zurück. Nach einem Ersatz von Hand neu laden wie in [neustart.md](neustart.md). Dann das neue Programm einspielen und `seal-api` neu starten (der Signaturschlüssel bleibt, wie er ist):

```bash
sudo install -m 755 target/release/seal-api /usr/local/bin/seal-api
sudo systemctl restart seal-api
seal-api version
curl -fsS http://127.0.0.1:8092/v1/health
```

Läuft auf dem Server noch kein `seal-api` (Server vor 0.2.0), statt dieser vier Zeilen den ganzen Abschnitt 10 ausführen. Zum Schluss die Abnahme aus Abschnitt 11.

### Umstieg auf den Verwaltungsbenutzer `sealsadmin`

Ab Version 0.1.9 heißt der Verwaltungsbenutzer `sealsadmin`. Auf einem Server, der noch einen anderen Benutzer verwendet (im Folgenden `ALTER-BENUTZER`), als dieser angemeldet:

```bash
sudo adduser sealsadmin
sudo usermod -aG sudo sealsadmin
sudo install -d -m 700 -o sealsadmin -g sealsadmin /home/sealsadmin/.ssh
sudo install -m 600 -o sealsadmin -g sealsadmin ~/.ssh/authorized_keys /home/sealsadmin/.ssh/authorized_keys
sudo sed -i 's/^AllowUsers .*/AllowUsers ALTER-BENUTZER sealsadmin/' /etc/ssh/sshd_config.d/10-ppc.conf
sudo sshd -t
sudo systemctl reload ssh
```

**Sitzung offen lassen** und in einem zweiten PowerShell-Fenster prüfen (Anmeldung ohne Passwort, `sudo` mit dem neuen Passwort):

```powershell
ssh sealsadmin@SERVER-IP
```

```bash
sudo -v
```

Klappt beides, als `sealsadmin` Rust neu einrichten (Abschnitt 7, `rustup` mit `source` und Eintrag in `~/.bashrc`; das Rust des alten Benutzers gilt für `sealsadmin` nicht), den Quellcode nach `/opt` bringen (siehe „Umzug nach /opt“ unten) und erst danach den alten Benutzer aus der SSH-Freigabe nehmen:

```bash
sudo install -m 644 /opt/ppc-sealservice/deploy/ssh/10-ppc.conf /etc/ssh/sshd_config.d/10-ppc.conf
sudo sshd -t
sudo systemctl reload ssh
```

Den alten Benutzer erst löschen, wenn nichts mehr in seinem Home-Verzeichnis gebraucht wird: `sudo deluser --remove-home ALTER-BENUTZER`.

### Umzug nach `/opt` (Server vor Version 0.1.10)

Bis 0.1.9 lag der Quellcode im Home-Verzeichnis (`~/ppc-sealservice`, `~/sedat`). Ab 0.1.10 ist das Installationsverzeichnis immer `/opt/ppc-sealservice` (bei Variante 9C zusätzlich `/opt/sedat`). Als `sealsadmin`:

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/ppc-sealservice
git clone https://github.com/WPreier/ppc-sealservice.git /opt/ppc-sealservice
cd /opt/ppc-sealservice
git checkout v0.1.10
source "$HOME/.cargo/env"
cargo test --locked --workspace
cargo build --locked --release --workspace
```

Bei sedat ebenso:

```bash
sudo install -d -m 755 -o sealsadmin -g sealsadmin /opt/sedat
git clone https://github.com/WPreier/sedat.git /opt/sedat
```

Programme bleiben in `/usr/local/bin`; dort ändert sich nichts. Der certbot-Hook für sedat liegt ab 0.1.10 ebenfalls in `/usr/local/bin` statt in `/usr/local/sbin`:

```bash
sudo install -m 755 /opt/ppc-sealservice/deploy/sedat/sedat-zertifikat /usr/local/bin/sedat-zertifikat
sudo sed -i 's#/usr/local/sbin/sedat-zertifikat#/usr/local/bin/sedat-zertifikat#' /etc/letsencrypt/renewal/seals.ppc.at.conf
sudo rm -f /usr/local/sbin/sedat-zertifikat
sudo certbot renew --dry-run
```

Läuft alles aus `/opt`, kann der alte Ordner im Home-Verzeichnis weg: `rm -rf ~/ppc-sealservice ~/sedat`.

### Umstellung auf die vollständigen Konfigurationen (Server vor 0.1.12)

Bis 0.1.11 hat certbot (`--nginx`, `--apache`) HTTPS selbst in die Dateien geschrieben. Ab 0.1.12 kommen vollständige Dateien aus `deploy/`; das vorhandene Zertifikat bleibt gültig (gleicher Pfad).

nginx:

```bash
sudo install -d -m 755 /var/www/letsencrypt
sudo install -m 644 /opt/ppc-sealservice/deploy/nginx/seals.ppc.at /etc/nginx/sites-available/seals.ppc.at
sudo nginx -t
sudo systemctl reload nginx
sudo certbot reconfigure --cert-name seals.ppc.at --webroot -w /var/www/letsencrypt --deploy-hook "systemctl reload nginx"
```

Apache (die von certbot angelegte Datei `seals.ppc.at-le-ssl.conf` wird nicht mehr gebraucht):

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

Danach `sudo certbot renew --dry-run` und die Abnahme aus Abschnitt 11.
