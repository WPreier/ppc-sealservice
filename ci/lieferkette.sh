#!/usr/bin/env bash
# Stückliste (SBOM) nach CycloneDX für jedes Crate im Workspace
# (CRA Anhang I Teil II Nr. 1, Prüfliste B-01 in docs/sicherheitsaudit.md).
#
# Erzeugt ziel/lieferkette/<crate>.cdx.json mit Herstellerangaben (aus Cargo.toml,
# [workspace.metadata.hersteller]) und SHA256SUMS darüber.
# Braucht cargo-cyclonedx (cargo install --locked cargo-cyclonedx).
# In der CI läuft das im Job „Lieferkette“; das Ergebnis liegt als Artefakt am Lauf.
set -euo pipefail
cd "$(dirname "$0")/.."
AUS=ziel/lieferkette
rm -rf "$AUS"
mkdir -p "$AUS"

cargo cyclonedx --version >/dev/null 2>&1 || { echo "FEHLER: cargo-cyclonedx fehlt (cargo install --locked cargo-cyclonedx)" >&2; exit 2; }

cargo cyclonedx --format json --spec-version 1.5 --target all -q
for datei in $(git ls-files -co --exclude-standard -- 'crates/*/*.cdx.json'); do
  mv "$datei" "$AUS/$(basename "$(dirname "$datei")").cdx.json"
done
python3 -I ci/sbom_hersteller.py Cargo.toml "$AUS"/*.cdx.json
( cd "$AUS" && sha256sum -- *.cdx.json > SHA256SUMS )
echo "SBOM in $AUS:"
cat "$AUS/SHA256SUMS"
