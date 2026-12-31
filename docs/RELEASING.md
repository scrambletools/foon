# Releasing foon

`.github/workflows/release.yml` builds foon's packages, follows plaa's
release workflow, and drafts a GitHub release from a tag.

## What it builds

| System | Package | Notes |
|---|---|---|
| Debian 13, Ubuntu 24.04 and 26.04 | `.deb` for x86_64, aarch64 and riscv64 | Built in a container of each release, against its FFmpeg; riscv64 cross-built on x86_64 |
| Fedora 44 | `.rpm` for x86_64, aarch64 and riscv64 | The same, against Fedora's FFmpeg |
| Arch Linux | `PKGBUILD` for x86_64, aarch64 and riscv64 | Built from the tag's source with `makepkg -si`; CI builds and runs it from the tree |
| Windows | MSI for x64 and arm64 | With BtbN's GPL FFmpeg DLLs; per-user, into `%LOCALAPPDATA%\Programs\foon` |
| macOS | Disk image for Apple Silicon and one for Intel | `foon.app` with Homebrew's FFmpeg; AVB needs plaa's installer for the BPF devices |

The Linux packages depend on avb-endpointd, whose `avb-netraw` opens
foon's raw sockets, and the release carries avb-endpointd's and gptpd's
packages from their own releases, as no distribution has them
(`AVB_ENDPOINTD_VERSION` and `GPTPD_VERSION` in the workflow). There is
no plain archive or AppImage: neither could depend on the daemon, and
either would hold one release's FFmpeg names.

The Windows and Mac packages carry GPL builds of FFmpeg, so the release
also carries their sources: `foon-VERSION-windows-ffmpeg-sources.tar`
and `foon-VERSION-macos-ARCH-library-sources.tar` for each Mac.

Homebrew makes no Intel bottles, so the Intel Mac's job builds FFmpeg
from source, which takes hours the first time;
`packaging/macos/homebrew-cache.sh` keeps the builds. A tag's run sees
only its own cache and main's, so run the workflow by hand on main once
before tagging whenever Homebrew's FFmpeg has moved on.

Each release also has `SHA256SUMS`, and `update.json` with its signature
`update.json.sig`, which foon's updater reads (scramble-ui's
`docs/UPDATES.md`). The manifest is signed with the `UPDATE_SIGNING_KEY`
repository secret; its public half is `KEY` in `crates/foon/src/update.rs`.

## Third-party licenses

Every package carries `docs/THIRD-PARTY.md` and
`docs/THIRD-PARTY-LICENSES.txt`, the license texts of the crates. Run
`python3 scripts/third-party.py` after dependencies change, and with
`--rust` after a new Rust release; CI checks both files.

The Windows packages also carry `docs/THIRD-PARTY-FFMPEG.txt`, the license
texts of the libraries inside their FFmpeg. When that build changes, the
workflow's `windows-ffmpeg-sources` job fails: put the file it uploads as
`ffmpeg-notices` there.

## Steps

1. Update the version in `Cargo.toml` and run `cargo check` so
   `Cargo.lock` follows.
2. Write the version's section in `CHANGELOG.md`, as `## [X.Y.Z]`; the
   release notes are taken from it, or made by GitHub when there is none.
3. Try the packaging without releasing: run the Release workflow by hand
   (Actions, Release, Run workflow), or one system's packages with
   `gh workflow run release.yml -f only=windows`.
4. Tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`. The workflow
   checks that the tag matches `Cargo.toml`, builds the packages and
   drafts the release. Check the draft and publish it. The manifest is
   signed when the draft is made, so the draft's files must not be
   swapped afterwards.

## Windows code signing

The workflow signs foon.exe, the DLLs and the MSI with Microsoft's Azure
Artifact Signing, through the repository variables `AZURE_CLIENT_ID`,
`AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`, `AZURE_SIGNING_ENDPOINT`,
`AZURE_SIGNING_ACCOUNT` and `AZURE_CERTIFICATE_PROFILE`; where
`AZURE_SIGNING_ACCOUNT` is empty, it builds them unsigned. The signing
account and certificate profile are the ones triib and plaa use. foon
needs an app registration of its own, whose ID is `AZURE_CLIENT_ID`, with
the Artifact Signing Certificate Profile Signer role on the profile and a
federated credential with the issuer
`https://token.actions.githubusercontent.com`, the audience
`api://AzureADTokenExchange` and the subject
`repo:scrambletools@339924107/foon@1491981678:environment:release`.

foon's updater installs only an MSI that Windows finds signed by
Scramble Tools LLC, so an unsigned release can't update anyone.

## macOS signing

`packaging/macos/bundle.sh --dmg` signs every library the app carries,
then the app and the disk image, with the identity in
`FOON_SIGN_IDENTITY` where it is set, else ad hoc; given
`FOON_NOTARY_KEY`, `FOON_NOTARY_KEY_ID` and `FOON_NOTARY_ISSUER`, it has
the app and the disk image notarized and staples their tickets.

The release workflow's macOS job runs in the environment `release` and
reads the variables `MACOS_APP_IDENTITY`, `APPLE_API_KEY_ID` and
`APPLE_API_ISSUER` and the secrets `MACOS_APP_P12`, `MACOS_P12_PASSWORD`
and `APPLE_API_KEY`, as plaa's does for its app. Until
`MACOS_APP_IDENTITY` is set the job signs ad hoc; once it is, it checks
that the app, every library and the disk image are signed by it, that
both are notarized with their tickets stapled, and that Gatekeeper
accepts them. foon's updater installs only a notarized app from Scramble
Tools' team, so an ad hoc release can't update anyone.
