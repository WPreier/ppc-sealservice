# Server-Konfiguration (Debian 13)

*English: [README.en.md](README.en.md)*

Vorlagen für den Server `seals.ppc.at`. Eingerichtet werden sie nach [docs/installation.md](../docs/installation.md); Neustart in [docs/neustart.md](../docs/neustart.md), Fehlersuche in [docs/fehlersuche.md](../docs/fehlersuche.md).

| Datei | Ziel auf dem Server | Zweck |
|---|---|---|
| `ssh/10-ppc.conf` | `/etc/ssh/sshd_config.d/10-ppc.conf` | SSH-Härtung, Anmeldung nur als `sealsadmin` mit Schlüssel |
| `nginx/seals.ppc.at` | `/etc/nginx/sites-available/seals.ppc.at` | Eingang Variante A (nginx): vollständig mit HTTPS, Portal aus `/var/www/seals`, Fehlerseiten je Sprache, Weiterleitung an `seal-api`, Ratenbegrenzung |
| `apache/seals.ppc.at.conf` | `/etc/apache2/sites-available/seals.ppc.at.conf` | Eingang Variante B (Apache 2.4): vollständig mit HTTPS, Portal aus `/var/www/seals`, Weiterleitung an `seal-api` |
| `sedat/sedat.toml` | `/etc/sedat/sedat.toml` | Eingang Variante C ([sedat](https://github.com/WPreier/sedat), ab 0.3.3): vollständig mit HTTPS, Portal über Seda, Weiterleitung an `seal-api`, Ratenbegrenzung, Sperren; bei geteiltem sedat nur den Block `[[routes.hosts]]` übernehmen |
| `sedat/seal-sedat-block` | bleibt im Repository | Tauscht in einer mit anderen Seiten geteilten `/etc/sedat/sedat.toml` nur den Block für `seals.ppc.at` aus, mit Prüfung, Sicherung und Rückweg (ab 0.4.2) |
| `sedat/override.conf` | `/etc/systemd/system/sedat.service.d/override.conf` | Ergänzung zur sedat-Einheit: `/var/lib/sedat` bleibt `sedat:sedat` |
| `sedat/sedat-zertifikat` | `/usr/local/bin/sedat-zertifikat` | certbot-Hook: Zertifikat für sedat bereitstellen |
| `systemd/seal-api.service` | `/etc/systemd/system/seal-api.service` | Dienst `seal-api` (ab 0.2.0), Signaturschlüssel über `LoadCredential` |
| `seal.env` | `/etc/seal/seal.env` | Einstellungen für `seal-api`, auch die Sprache von Befehlen und Journal (`SEAL_SPRACHE`) |
| `portal/seal-portal-veroeffentlichen` | `/usr/local/bin/seal-portal-veroeffentlichen` | Portal (gebaut mit `portal-build`) nach `/var/www/seals` veröffentlichen, Seda neu laden (ab 0.3.0) |
| `seda/ppc-seal.toml` | Block in `/etc/seda/seda.toml` | Seda-Site `ppcseal` auf `127.0.0.1:8094` mit `/var/www/seals` (Eingang sedat, ab 0.3.0) |
| `nginx/ppc-seal-portal.conf` | `/etc/nginx/snippets/ppc-seal-portal.conf` | Sicherheitsköpfe der Portal-Seiten bei nginx (ab 0.3.0) |

`seal-api` lauscht standardmäßig auf `127.0.0.1:8092`, Seda (nur beim Eingang sedat) mit dem Portal auf `127.0.0.1:8094`; die Eingänge leiten dorthin weiter. Wer den Port ändert, ändert ihn in `seal.env` und im gewählten Eingang.

Von den drei Eingängen läuft immer **genau einer** auf Port 80 und 443. Die systemd-Einheit für sedat kommt unverändert aus dem sedat-Repository (`deploy/sedat.service`).
