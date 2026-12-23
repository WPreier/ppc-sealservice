# Server configuration (Debian 13)

*Deutsch: [README.md](README.md)*

Templates for the server `seals.ppc.at`. They are set up following [docs/en/installation.md](../docs/en/installation.md); restart in [docs/en/neustart.md](../docs/en/neustart.md), troubleshooting in [docs/en/fehlersuche.md](../docs/en/fehlersuche.md). Comments in the files are in German.

| File | Target on the server | Purpose |
|---|---|---|
| `ssh/10-ppc.conf` | `/etc/ssh/sshd_config.d/10-ppc.conf` | SSH hardening, login only as `sealsadmin` with a key |
| `nginx/seals.ppc.at` | `/etc/nginx/sites-available/seals.ppc.at` | Entry point variant A (nginx): complete with HTTPS, portal from `/var/www/seals`, error pages per language, forwarding to `seal-api`, rate limiting |
| `apache/seals.ppc.at.conf` | `/etc/apache2/sites-available/seals.ppc.at.conf` | Entry point variant B (Apache 2.4): complete with HTTPS, portal from `/var/www/seals`, forwarding to `seal-api` |
| `sedat/sedat.toml` | `/etc/sedat/sedat.toml` | Entry point variant C ([sedat](https://github.com/WPreier/sedat), since 0.3.3): complete with HTTPS, portal through Seda, forwarding to `seal-api`, rate limiting, bans; with a shared sedat take over only the block `[[routes.hosts]]` |
| `sedat/seal-sedat-block` | stays in the repository | Exchanges only the block for `seals.ppc.at` in an `/etc/sedat/sedat.toml` shared with other sites, with check, backup and way back (since 0.4.2) |
| `sedat/override.conf` | `/etc/systemd/system/sedat.service.d/override.conf` | Addition to the sedat unit: `/var/lib/sedat` stays `sedat:sedat` |
| `sedat/sedat-zertifikat` | `/usr/local/bin/sedat-zertifikat` | certbot hook: provide the certificate for sedat |
| `systemd/seal-api.service` | `/etc/systemd/system/seal-api.service` | Service `seal-api` (since 0.2.0), signing key through `LoadCredential` |
| `seal.env` | `/etc/seal/seal.env` | Settings for `seal-api`, including the language of commands and journal (`SEAL_SPRACHE`) |
| `portal/seal-portal-veroeffentlichen` | `/usr/local/bin/seal-portal-veroeffentlichen` | Publish the portal (built with `portal-build`) to `/var/www/seals`, reload Seda (since 0.3.0) |
| `seda/ppc-seal.toml` | Block in `/etc/seda/seda.toml` | Seda site `ppcseal` on `127.0.0.1:8094` with `/var/www/seals` (entry point sedat, since 0.3.0) |
| `nginx/ppc-seal-portal.conf` | `/etc/nginx/snippets/ppc-seal-portal.conf` | Security headers of the portal pages with nginx (since 0.3.0) |

`seal-api` listens on `127.0.0.1:8092` by default, Seda (only with the entry point sedat) with the portal on `127.0.0.1:8094`; the entry points forward there. If you change the port, change it in `seal.env` and in the chosen entry point.

Of the three entry points, always **exactly one** runs on ports 80 and 443. The systemd unit for sedat comes unchanged from the sedat repository (`deploy/sedat.service`).
