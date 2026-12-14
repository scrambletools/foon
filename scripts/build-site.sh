#!/usr/bin/env bash
# Assembles foon's website (foon.run) into OUT: the pages in site/, in
# every language they are translated into, with the latest release's
# downloads, plus the icon, from the repository.
#
#   scripts/build-site.sh [OUT]
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/site}

rm -rf "$out"
mkdir -p "$out"
cp -r "$root"/site/. "$out/"
# The translations go into the pages rather than beside them.
rm -rf "$out/i18n"
# The latest release, whose files fill in the download table, and its
# PKGBUILD, whose arch=() the Arch row lists, or null before the first
# release; gh needs to be signed in, as GH_TOKEN in CI.
release=$(mktemp)
pkgbuild=$(mktemp)
trap 'rm -f "$release" "$pkgbuild"' EXIT
tag=$(gh release list --repo scrambletools/foon --exclude-drafts --exclude-pre-releases \
    --limit 1 --json tagName --jq '.[0].tagName // ""')
if [ -n "$tag" ]; then
    gh api repos/scrambletools/foon/releases/latest >"$release"
    gh release download "$(jq -r .tag_name "$release")" --repo scrambletools/foon \
        --pattern PKGBUILD --output "$pkgbuild" --clobber
else
    echo null >"$release"
fi
python3 "$root/scripts/site-i18n.py" build "$out" "$release" "$pkgbuild"
cp "$root/data/icons/hicolor/scalable/apps/run.foon.svg" "$out/icon.svg"
echo "Built the site in $out"
