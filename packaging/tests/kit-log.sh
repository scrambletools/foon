set -eux
packaging/android/kit.sh scramble-ui
f=$(echo ~/.cargo/git/checkouts/android-activity-*/e521e88/android-activity/src/input/sdk.rs)
grep -n 'if device_id == 0 {' "$f"
sed -i 's/if device_id == 0 {/if device_id == i32::MIN {/' "$f"
grep -n 'i32::MIN' "$f"
rm -rf target/*/release/.fingerprint/android-activity-* target/*/release/.fingerprint/winit-*
