#!/usr/bin/env bash
# Packs each of foon's Linux packages in DIR with gptpd's, avb-endpointd's and install.sh, into an archive in DIR.
set -euo pipefail
dir=${1:?usage: archives.sh DIR VERSION}
version=${2:?usage: archives.sh DIR VERSION}
here=$(cd "$(dirname "$0")" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
shopt -s nullglob

pack() { # SYSTEM PROCESSOR FOON HELPER-PATTERN...
    local name=foon-$version-$1-$2 files=("$3") pattern matches
    shift 3
    for pattern in "$@"; do
        # shellcheck disable=SC2206
        matches=("$dir"/$pattern)
        [ ${#matches[@]} -eq 1 ] || { echo "archives.sh: ${#matches[@]} files match $pattern" >&2; exit 1; }
        files+=("${matches[0]}")
    done
    mkdir "$work/$name"
    cp "${files[@]}" "$work/$name/"
    install -m 755 "$here/install.sh" "$work/$name/"
    tar -C "$work" --owner=0 --group=0 --sort=name -czf "$dir/$name.tar.gz" "$name"
    echo "$name.tar.gz"
}

count=0
for file in "$dir"/foon_"$version"-1[.~]*_*.deb; do
    rest=$(basename "$file" .deb)
    rest=${rest#"foon_$version-1"?}
    arch=${rest##*_}
    pack "${rest%_*}" "$arch" "$file" "gptpd_*_$arch.deb" "avb-endpointd_*_$arch.deb"
    count=$((count + 1))
done
for file in "$dir"/foon-"$version"-1.fc*.rpm; do
    rest=$(basename "$file" .rpm)
    rest=${rest#"foon-$version-1.fc"}
    arch=${rest##*.}
    pack "fedora${rest%.*}" "$arch" "$file" "gptpd-*.$arch.rpm" "avb-endpointd-*.$arch.rpm"
    count=$((count + 1))
done
for file in "$dir"/foon-"$version"-*.pkg.tar.{zst,xz}; do
    arch=$(basename "${file%.pkg.tar.*}")
    arch=${arch##*-}
    pack arch "$arch" "$file" "gptpd-*-$arch.pkg.tar.*[tz]" "avb-endpointd-*-$arch.pkg.tar.*[tz]"
    count=$((count + 1))
done
[ "$count" -gt 0 ] || { echo "archives.sh: no foon package for $version in $dir" >&2; exit 1; }
