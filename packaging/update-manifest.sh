#!/usr/bin/env bash
# Writes and signs DIR/update.json, which foon's updater reads, from the
# release's files in DIR, with scramble-ui's scripts/update-manifest.py,
# as plaa's packaging/update-manifest.sh does:
#
#   packaging/update-manifest.sh SCRIPT DIR VERSION KEY
#
# Each .deb, .rpm and Arch target lists avb-endpointd's and gptpd's packages of
# its processor too, as no repository carries them.
set -euo pipefail
script=${1:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
dir=${2:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
version=${3:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
key=${4:?usage: update-manifest.sh SCRIPT DIR VERSION KEY}
shopt -s nullglob

fail() { echo "update-manifest.sh: $*" >&2; exit 1; }

# The one file in DIR that matches a pattern.
one() {
    # The pattern is left unquoted, so it globs.
    # shellcheck disable=SC2206
    local matches=("$dir"/$1)
    [ ${#matches[@]} -eq 1 ] || fail "${#matches[@]} files match $1"
    basename "${matches[0]}"
}

# The processor as Rust names it, from a package's name for it.
rust_arch() {
    case $1 in
    amd64 | x64 | x86_64) echo x86_64 ;;
    arm64 | aarch64) echo aarch64 ;;
    riscv64) echo riscv64 ;;
    *) fail "no processor for $1" ;;
    esac
}

targets=()
for arch in x64 arm64; do
    targets+=("windows-$(rust_arch "$arch")-msi=$(one "foon-$version-$arch.msi")")
done
for arch in arm64 x86_64; do
    targets+=("macos-$(rust_arch "$arch")-dmg=$(one "foon-$version-$arch.dmg")")
done
debs=0
for path in "$dir"/foon_"$version"-1.*_*.deb; do
    name=$(basename "$path")
    rest=${name#"foon_$version-1."}
    rest=${rest%.deb}
    flavor=${rest%_*}
    arch=${rest##*_}
    endpointd=$(one "avb-endpointd_*_$arch.deb")
    gptpd=$(one "gptpd_*_$arch.deb")
    targets+=("linux-$(rust_arch "$arch")-deb-$flavor=$name,$endpointd,$gptpd")
    debs=$((debs + 1))
done
rpms=0
for path in "$dir"/foon-"$version"-1.*.rpm; do
    name=$(basename "$path")
    rest=${name#"foon-$version-1."}
    rest=${rest%.rpm}
    flavor=${rest%.*}
    arch=${rest##*.}
    endpointd=$(one "avb-endpointd-*.$arch.rpm")
    gptpd=$(one "gptpd-*.$arch.rpm")
    targets+=("linux-$(rust_arch "$arch")-rpm-$flavor=$name,$endpointd,$gptpd")
    rpms=$((rpms + 1))
done
for arch in x86_64 aarch64 riscv64; do
    foon=$(one "foon-$version-*-$arch.pkg.tar.*[tz]")
    endpointd=$(one "avb-endpointd-*-$arch.pkg.tar.*[tz]")
    gptpd=$(one "gptpd-*-$arch.pkg.tar.*[tz]")
    targets+=("linux-$arch-pacman=$foon,$endpointd,$gptpd")
done
[ "$debs" -gt 0 ] || fail "no foon .deb for $version in $dir"
[ "$rpms" -gt 0 ] || fail "no foon .rpm for $version in $dir"
python3 "$script" write --app foon --version "$version" --tag "v$version" --key "$key" \
    "$dir" "${targets[@]}"
