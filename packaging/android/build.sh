#!/bin/bash
# ANDROID_HOME is the SDK, ANDROID_NDK_HOME the NDK; FOON_PRODUCTION=1 makes a release build.
set -euo pipefail

usage="usage: build.sh apk|aab FFMPEG ABI..."
kind=${1:?$usage}
ffmpegs=$(cd "${2:?$usage}" && pwd)
: "${3:?$usage}"
shift 2
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
main="$here/app/src/main"
built=${CARGO_TARGET_DIR:-$root/target}
kit=$("$here/kit.sh" scramble-ui)
tools=$(echo "${ANDROID_NDK_HOME:?}"/toolchains/llvm/prebuilt/*/bin)

# Gradle strips the package and sets the names of functions beside it, for the reports of crashes.
[ "$kind" != aab ] || export CARGO_PROFILE_RELEASE_STRIP=none

rm -rf "$main/jniLibs" "$main/assets/licenses"
for abi in "$@"; do
    case $abi in
        arm64-v8a) target=aarch64-linux-android ;;
        x86_64) target=x86_64-linux-android ;;
    esac
    FFMPEG_DIR="$ffmpegs/$abi" "$kit/android/cargo.sh" "$abi" build --release --locked \
        --manifest-path "$root/Cargo.toml" -p foon --example foon_android --features android
    mkdir -p "$main/jniLibs/$abi"
    cp "$built/$target/release/examples/libfoon_android.so" "$ffmpegs/$abi"/lib/*.so "$main/jniLibs/$abi/"
    if "$tools/llvm-readelf" -d "$main/jniLibs/$abi/"*.so | grep -q 'libc++_shared'; then
        cp "$(dirname "$tools")/sysroot/usr/lib/$target/libc++_shared.so" "$main/jniLibs/$abi/"
    fi
done

licenses="$main/assets/licenses"
mkdir -p "$licenses/fonts" "$licenses/ffmpeg"
cp "$root/LICENSE" "$root/docs/THIRD-PARTY.md" "$root/docs/THIRD-PARTY-LICENSES.txt" "$licenses/"
cp "$root"/packaging/licenses/* "$licenses/fonts/"
cp "$ffmpegs/$1"/licenses/* "$ffmpegs/$1/options.txt" "$licenses/ffmpeg/"

cd "$here"
# Maven Central at times turns busy builders away.
pack() { gradle --no-daemon --quiet "$1" || { sleep 90; gradle --no-daemon --quiet "$1"; }; }
case $kind in
    apk) pack assembleDebug; ls "$PWD"/app/build/outputs/apk/debug/*.apk ;;
    aab) pack bundleRelease; ls "$PWD"/app/build/outputs/bundle/release/*.aab ;;
    *) echo "$usage" >&2; exit 2 ;;
esac
