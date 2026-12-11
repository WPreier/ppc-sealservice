# Server-Konfiguration (Debian 13)

Vorlagen für den Server `seals.ppc.at`. Eingerichtet werden sie nach [docs/installation.md](../docs/installation.md); Neustart in [docs/neustart.md](../docs/neustart.md), Fehlersuche in [docs/fehlersuche.md](../docs/fehlersuche.md).

| Datei | Ziel auf dem Server | Zweck |
|---|---|---|
| `ssh/10-ppc.conf` | `/etc/ssh/sshd_config.d/10-ppc.conf` | SSH-Härtung, Anmeldung nur als `sealsadmin` mit Schlüssel |
| `nginx/seals.ppc.at` | `/etc/nginx/sites-available/seals.ppc.at` | Eingang Variante A (nginx): vollständig mit HTTPS, Weiterleitung an `seal-api`, Ratenbegrenzung |
| `apache/seals.ppc.at.conf` | `/etc/apache2/sites-available/seals.ppc.at.conf` | Eingang Variante B (Apache 2.4): vollständig mit HTTPS, Weiterleitung an `seal-api` |
| `sedat/sedat.toml` | `/etc/sedat/sedat.toml` | Eingang Variante C ([sedat](https://github.com/WPreier/sedat), Stand 0.2.17): vollständig mit HTTPS, Weiterleitung an `seal-api`, Ratenbegrenzung, Sperren |
| `sedat/override.conf` | `/etc/systemd/system/sedat.service.d/override.conf` | Ergänzung zur sedat-Einheit: `/var/lib/sedat` bleibt `sedat:sedat` |
| `sedat/sedat-zertifikat` | `/usr/local/bin/sedat-zertifikat` | certbot-Hook: Zertifikat für sedat bereitstellen |
| `systemd/seal-api.service` | `/etc/systemd/system/seal-api.service` | Dienst `seal-api` (ab 0.2.0), Signaturschlüssel über `LoadCredential` |
| `seal.env` | `/etc/seal/seal.env` | Einstellungen für `seal-api` |
| `www/index.html` | `/var/www/seals/index.html` | Startseite (nginx, Apache; bei sedat liefert `seal-api` dieselbe Seite) |

`seal-api` lauscht standardmäßig auf `127.0.0.1:8092`; alle drei Eingänge leiten dorthin weiter. Wer den Port ändert, ändert ihn in `seal.env` und im gewählten Eingang.

Von den drei Eingängen läuft immer **genau einer** auf Port 80 und 443. Die systemd-Einheit für sedat kommt unverändert aus dem sedat-Repository (`deploy/sedat.service`).
