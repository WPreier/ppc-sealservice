#!/usr/bin/env bash
# Prüft, dass die Versionsnummer überall gleich ist (docs/versionierung.md):
#   * Cargo.toml (workspace.package.version) und Cargo.lock
#   * oberster Eintrag im CHANGELOG.md („## [X.Y.Z] (TT.MM.JJJJ)“)
#   * Kopfzeile im README.md („Version X.Y.Z“)
#   * dasselbe in CHANGELOG.en.md und README.en.md
# Mit --tag zusätzlich: Der Tag vX.Y.Z zeigt auf HEAD (für Releases).
set -euo pipefail
cd "$(dirname "$0")/.."

version=$(sed -n '/^\[workspace.package\]/,/^\[/{s/^version *= *"\(.*\)"/\1/p}' Cargo.toml)
fehler=0
melde() { echo "FEHLER: $*" >&2; fehler=1; }

[[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+(-[0-9A-Za-z.-]+)?$ ]] || melde "Cargo.toml: keine semantische Version: '$version'"

kopf=$(grep -m1 -E '^## \[?[0-9]' CHANGELOG.md)
changelog=$(sed -E 's/^## \[?([^] ]+)\]?.*/\1/' <<<"$kopf")
[ "$changelog" = "$version" ] || melde "CHANGELOG.md: oberster Eintrag $changelog, Cargo.toml $version"
grep -qE '\([0-9]{1,2}\.[0-9]{1,2}\.[0-9]{4}\)' <<<"$kopf" || melde "CHANGELOG.md: oberster Eintrag ohne Datum (TT.MM.JJJJ)"

for f in README.md README.en.md; do
  grep -q "Version $version" "$f" || melde "$f: „Version $version“ fehlt in der Kopfzeile"
done
grep -m1 -E '^## \[?[0-9]' CHANGELOG.en.md | grep -qF "[$version]" || melde "CHANGELOG.en.md: oberster Eintrag ist nicht $version"

for crate in $(sed -n 's/^name = "\(.*\)"/\1/p' crates/*/Cargo.toml); do
  lock=$(awk -v n="$crate" '$0=="name = \""n"\""{getline; gsub(/version = |"/,""); print; exit}' Cargo.lock)
  [ "$lock" = "$version" ] || melde "Cargo.lock: $crate hat $lock statt $version (cargo update -w)"
done

if [ "${1:-}" = "--tag" ]; then
  ziel=$(git rev-parse -q --verify "refs/tags/v$version^{commit}" || true)
  [ "$ziel" = "$(git rev-parse HEAD)" ] || melde "Tag v$version fehlt oder zeigt nicht auf HEAD"
fi

[ "$fehler" = 0 ] && echo "Version $version einheitlich."
exit "$fehler"
