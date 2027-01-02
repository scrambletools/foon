# Releasing foon

`.github/workflows/release.yml` builds foon's packages, follows plaa's
release workflow, and drafts a GitHub release from a tag.

## Who sends what, and when

foon's repository publishes the direct downloads, as GitHub releases that
foon.run links to. For the stores and winget it only builds, tests, signs
and keeps the packages. The private
[publishing](https://github.com/scrambletools/publishing) repository sends
them, internal testing included, and holds the store keys. Its Upload isn't
started from foon's work: hand over the number of the finished run.

The Publish button doesn't work yet. Until it does, releases are built and
tested here and stay drafts, nothing is sent to winget or for store review,
and nobody asks the owner for a yes to publish in chat. Test builds to our own
testers go on as before. What a draft needs for the button is still to be
written here.

| Step | The owner's approval |
|---|---|
| Publish a GitHub release | The Publish button on the Scramble Tools Admin release page, with the owner's code |
| A test build to our own testers, in TestFlight or Google Play's internal testing | None, once it passes publishing's check. A yes first if waiting Google Play listing changes would go into review with it |
| Outside testers | A yes for that build |
| Prepare a version in a store, without sending it for review | None |
| Send a version for store review, or to winget | The owner's code, in publishing |
| Put a version on sale that passed review | Another yes |
| Google Play's first version | The yes comes before the review, as it goes on sale once it passes |
| Homebrew | None: it follows public releases |
| Omarchy | A yes for the first request, then none: it follows public releases |

## What it builds

| System | Package | Notes |
|---|---|---|
| Debian 13, Ubuntu 24.04, 26.04 and 26.10 | `.deb` for x86_64, aarch64 and riscv64 | Built in a container of each release, against its FFmpeg; riscv64 cross-built on x86_64 |
| Fedora 44 and 45 | `.rpm` for x86_64, aarch64 and riscv64 | The same, against Fedora's FFmpeg |
| Arch Linux | `PKGBUILD` for x86_64, aarch64 and riscv64 | Built from the tag's source with `makepkg -si`; the workflow builds and runs it from the tree on each, Arch Linux ARM and Arch Linux RISC-V for the last two |
| Arch Linux | `.pkg.tar.zst` for x86_64, aarch64 and riscv64 | Ready-made, with foon's own FFmpeg in `/usr/lib/foon`; in one archive with gptpd's and avb-endpointd's |
| Windows | MSI for x64 and arm64 | With BtbN's GPL FFmpeg DLLs; per-user, into `%LOCALAPPDATA%\Programs\foon` |
| macOS | Disk image for Apple Silicon and one for Intel | `foon.app` with Homebrew's FFmpeg; AVB needs plaa's installer for the BPF devices |

The Linux packages depend on avb-endpointd, whose `avb-netraw` opens
foon's raw sockets, and the release carries avb-endpointd's and gptpd's
packages from their own releases, as no distribution has them
(`AVB_ENDPOINTD_VERSION` and `GPTPD_VERSION` in the workflow). The site
offers one archive for each system and processor, such as
`foon-X.Y.Z-ubuntu24.04-amd64.tar.gz`, with foon's package, the other two
and `install.sh`, which installs them but keeps any that is installed in
a newer version (`packaging/linux/archives.sh`). All the apps share
`install.sh`, so foon's copy is not changed here alone. The single
packages stay on the release for foon's updater. There is
no plain archive or AppImage: neither could depend on the daemon, and
either would hold one release's FFmpeg names.

Raspberry Pi OS, 64-bit, has no package of its own: it is Debian 13 with
some packages replaced, FFmpeg's among them, and takes Debian's `.deb`
for aarch64. The workflow installs and runs it with Raspberry Pi's
repository in place (`packaging/linux/check-raspberry-pi.sh`), and
checks that it suits the Raspberry Pi 5's 16 KB pages.

The Arch package for riscv64 builds through QEMU, for want of RISC-V
runners, which takes hours. Only a run by hand builds it, as with
`gh workflow run release.yml -f only=arch`; a tag's does not, so a
release does not wait for it.

The ready-made Arch packages carry an FFmpeg built from source by
`packaging/arch/ffmpeg.sh`, with x264 and Opus in it, as Arch moves to
each new FFmpeg at once and would leave a foon built for the last one
unable to start. foon and that FFmpeg are built on Debian 13, whose C
library is older than Arch's; `packaging/arch/package.sh` then takes the
rest of the package from the `PKGBUILD`, so a package and a foon built
from the recipe replace each other. `packaging/arch/check.sh` installs
each without Arch's FFmpeg and runs it. FFmpeg's sources go with the
release, as `foon-VERSION-arch-library-sources.tar`. A security fix in
FFmpeg, x264 or Opus needs new commits in `ffmpeg.sh` and a foon
release. The release carries ready-made packages of gptpd and
avb-endpointd too, made from the programs in their `.deb`s and their own
`PKGBUILD`s, as foon's depends on them. All three are in `update.json`,
so foon updates a copy installed by hand or built from the `PKGBUILD`
with `pacman -U`; one from a pacman repository gets that repository's
command instead. foon 1.0.0 and older show the steps for the `PKGBUILD`.

There is nothing for 32-bit processors: Windows 11 has no 32-bit
version, and the Linux packages need avb-endpointd and gptpd, which are
not built for one.

When Fedora or Ubuntu has a new release, add it to the matrix of the
`linux` job, for each processor, and to `site/specs.html`; take out what
its distribution no longer supports.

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
3. Check the helpers the release carries, `AVB_ENDPOINTD_VERSION` and
   `GPTPD_VERSION` in `release.yml`: avb-endpointd 0.8.0 or later, and
   neither older than the one in triib's or plaa's current release
   (`release.yml` at triib's latest tag, `SHA256SUMS` on plaa's latest
   release). Where a newer one is already installed, apt refuses to go
   back to an older one, and foon's own updater then fails to update foon.
4. Try the packaging without releasing: run the Release workflow by hand
   (Actions, Release, Run workflow), or one system's packages with
   `gh workflow run release.yml -f only=windows`.
5. Tag and push: `git tag vX.Y.Z && git push origin vX.Y.Z`. The workflow
   checks that the tag matches `Cargo.toml`, builds the packages and
   drafts the release. The manifest is signed when the draft is made, so
   the draft's files must not be swapped afterwards.
6. Check that the draft has all its files, and leave it a draft. The owner
   publishes it with the Publish button, once that works (see
   [Who sends what, and when](#who-sends-what-and-when)). Never change, add
   or remove a published file: a fix is a new version.
7. Hand over the tag's finished runs for the stores and winget: Release,
   Mac App Store, iOS and Android. The packages of the last three are kept
   for a day.
8. Omarchy: only for foon's first version there, or a changed recipe. See
   [Omarchy](#omarchy).

## winget and the Microsoft Store

Nothing here sends anything to either. The private publishing repository
does, each time with the owner's approval, and holds the keys. Its README
says how. The Microsoft Store takes the first version only by hand;
winget's first goes from publishing too.

**winget** takes the release's signed MSIs, the same ones foon.run's
download table links to, so publish the release first. The package is
`ScrambleTools.foon`.

**Microsoft Store**: foon costs $4.99 there and stays free on foon.run.
The Store charges for MSIX packages only, so a tag's Release run packs
its MSIs again as `foon-VERSION.msixbundle`, with the same signed
programs, tries it on x64 and arm64 Windows, and keeps it for 7 days as
the artifact `microsoft-store-package`. The publishing repository takes
it from that run, which must have succeeded as a whole. The draft of the
GitHub release doesn't wait for this package. If the package expired, run
its jobs of that run again.

To pack a release's MSIs again just to try them, run `gh workflow run
msix.yml -f tag=vX.Y.Z`, or without a tag for the latest release.

The Store signs the package and updates foon, so that copy has no Check
for Updates. It takes no version that starts with 0, so the package's
first number is one more than foon's: 1.0.0 is 2.0.0.0 there.

Until Partner Center has given foon an identity, the package carries a
trial one the Store refuses. Once the name is reserved as an MSIX app,
set the repository variables `MSSTORE_IDENTITY_NAME`,
`MSSTORE_IDENTITY_PUBLISHER` and `MSSTORE_IDENTITY_PUBLISHER_NAME` from
its Product identity page. The first submission also asks why foon needs
`runFullTrust`: it is a desktop program that runs with the person's own
rights.

## Homebrew

Nothing here sends anything to Homebrew. Once
[our tap](https://github.com/scrambletools/homebrew-tap) has a cask for
foon, the tap moves it to the latest public release once a day. foon has
none yet.

## Omarchy

foon is to go in the Omarchy Package Repository, which Install, Package
in Omarchy's menu installs apps from. Its recipes are in
[omarchy-pkgs](https://github.com/omacom/omarchy-pkgs). An app gets in by
a pull request there, which one of its maintainers has to merge. foon is
not in it yet.

**The owner approves the first request, by opening that pull request.**
Once Omarchy has foon, updates need no approval: its bot watches foon's
GitHub releases, and opens and merges a pull request for each new version
that builds. So publishing a release on GitHub is also what sends it to
Omarchy. The bot ignores drafts and prereleases, and foon's releases are
drafts until all their files are in them.

The bot changes only the version and checksums. When a release changes
the recipe, such as with a new dependency or build step, it takes a
pull request of ours, as at first. For those two, once the release is
published:

1. Start the Omarchy workflow on its tag:
   `gh workflow run omarchy.yml --ref vX.Y.Z -f tag=vX.Y.Z`. It sends
   nothing. It puts the release's own `PKGBUILD`, for x86_64 and ARM64,
   into a copy of omarchy-pkgs (`scripts/omarchy-recipe.py`), the first
   time with the watch the bot follows, and stops when Omarchy has that
   recipe already. Then it runs Omarchy's checks of a recipe, builds the
   package with Omarchy's tools on both architectures, foon's tests
   included, and installs, runs and removes the x86_64 one. The commit and
   the request's text are its `omarchy-recipe` artifact.
2. Hand over that run's number for Upload in
   [publishing](https://github.com/scrambletools/publishing#omarchy), with
   the platform `omarchy`; it isn't started from foon's work. With
   `upload` it puts the commit in our fork of omarchy-pkgs, and links the
   request to open.

foon's own PKGBUILD requires avb-endpointd, which requires gptpd. Omarchy
has neither, so its recipe only suggests the two (`OPTIONAL` in the
workflow): without them foon makes internet calls and shows AVB calls as
unavailable. foon 1.0.0 does not do that yet, so the first version for
Omarchy is the one after it, and the workflow refuses an earlier one.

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

## Outside pull requests

`.github/workflows/cla.yml` asks everyone who wrote a commit in a pull
request to accept `CLA.md`, records on the branch `cla-signatures` who
did, and sets the check `cla`. It runs on each comment on a pull request
and every six hours, or by hand (Actions, Contributor agreement, Run
workflow).

No outsider has accepted through it yet, so don't rely on the check
alone. Before merging an outside pull request, also check by hand that:

- each author, and anyone named in a `Co-authored-by` line, which the
  check doesn't read, posted the sentence at the end of `CLA.md` as a
  comment;
- `cla-signatures` holds a file for each of them.

The check doesn't stop a merge by itself. It stays failed on an outside
pull request with a commit you made on GitHub's website, such as Update
branch or a suggestion you applied, as GitHub's signature there doesn't
prove who the author is. Look at that commit yourself before merging.

## Mac App Store

A version's tag also starts `.github/workflows/mac-app-store.yml`, which
builds foon again for the store with `packaging/macos/app-store.sh`, for
Apple Silicon and Intel in one app, beside the disk images, which stay as
they are. It signs the package and keeps it for a day as the run's
artifact `app-store-package`: one `.pkg` of the tag's version, with a
build number higher than any run's before it, and `whats-new.txt` when
`packaging/macos/whats-new/X.Y.Z.txt` exists. Leave other systems and AVB
calls out of that text. Tags with a hyphen, for prereleases, make none.

Nothing here uploads it. A private publishing repository does, and holds
the App Store Connect key. Its Upload takes one run at a time, and a
second one waiting cancels the first, so don't start it from foon's work,
not even for a check: hand over the number of the finished run.
Submitting for review there waits for the owner's approval each time, and
every version is set to "Manually release this version", which takes
another yes once it has passed.

Run by hand on a branch, the workflow builds an unsigned package to try,
as the artifact `mac-app-store-unsigned`. If a package expired before it
was uploaded, run the workflow by hand on the tag.

To try foon on a real Mac before a release, run the workflow by hand on
main with "testflight" ticked. It signs the package as a tag does, without
a release, and marks it `TFInternalTestingOnly`, which keeps it from
outside testers and from the store. The publishing repository uploads it,
and Scramble Tools' own testers get it in the TestFlight app for 90 days.
The run also asks for `ITSAppUsesNonExemptEncryption`: no if foon uses
only encryption Apple exempts, such as macOS's own. That answer is the
owner's. A package from a tag leaves it out, so App Store Connect asks.

The listing's texts are in `packaging/app-store`, by Apple's language codes:
`listing` for every device, and the description that differs on a Mac in
`macos` and on iPhone and iPad in `ios`. Publishing's Pictures workflow puts
them in the version being prepared, and its README has the rules.

The store takes only an app in App Sandbox, so its version differs from
the disk image's:

- It makes internet calls only. The sandbox has no entitlement for the
  Mac's BPF devices, which calls on the AVB network need.
- It has no updater, as the store updates it.
- It uses no private parts of macOS: it is built with foon's `app-store`
  feature and without `network-clock`, and `packaging/macos/private-apis.sh`
  stops the build if one gets in.
- It doesn't offer Cisco's OpenH264, as the store lets no app load code
  it downloads. VideoToolbox codes a Mac's calls.
- It carries its own FFmpeg under the LGPL
  (`packaging/macos/app-store-ffmpeg.sh`), as the terms of the GPL, which
  Homebrew's build is under, conflict with the store's. The build stops
  if a library with GPL parts, or any library but FFmpeg's, gets into the
  app, or if FFmpeg lacks a codec calls need: H.264 through VideoToolbox
  and Opus. x264 and x265 aren't among them.
- Its encryption is all Apple's, so the App Store asks for no document
  about it: calls use CryptoKit and CommonCrypto through str0m's
  `apple-crypto`, secure connections use Secure Transport through
  scramble-tls, and FFmpeg is built by scramble-media's `apple/ffmpeg.sh`.
  scramble-media's `apple/check-encryption.sh` stops the build if another
  cipher gets in. ChaCha20 stays, for random numbers alone.
- Its settings are its own, in `~/Library/Containers/run.foon`.

A tag signs with these secrets, and makes no package until all are set:

| Secret | What |
|---|---|
| `APP_STORE_P12`, `APP_STORE_P12_PASSWORD` | The Apple Distribution and Mac Installer Distribution certificates with their keys in one .p12, in base64, and its password |
| `APP_STORE_PROFILE` | The Mac App Store provisioning profile for `run.foon`, in base64 |

### iPhone and iPad

The iOS workflow builds `foon.app` with `packaging/ios/bundle.sh` and has an
iPhone's and an iPad's simulator call each other (`packaging/tests/ios.sh`).

On a version's tag, `packaging/ios/app-store-sign.sh` then signs the app with
Apple Distribution from `APP_STORE_P12` and the profile in the secret
`APP_STORE_PROFILE_IOS`. The run keeps the `.ipa` for a day as
`app-store-package-ios`, with `whats-new.txt` when
`packaging/ios/whats-new/X.Y.Z.txt` exists, whose first line is the version.
Tags with a hyphen make none. If the package expired before it was uploaded,
run the workflow by hand on the tag. Review and going on sale take the same
approvals as on the Mac.

For a TestFlight trial, run it by hand on main with "testflight" ticked. That
package is signed the same way and marked `TFInternalTestingOnly`, which keeps
it from the store. The publishing repository uploads both.

Both packages say `ITSAppUsesNonExemptEncryption` is no, which publishing
requires of an iPhone package. The signing stops if the app has encryption
other than Apple's.

The App ID `run.foon` needs Push Notifications, for a closed foon to ring,
and Associated Domains, for call links to open it. The signing script says
which of them the profile lacks.

Apple's push service rings a closed iPhone through Apple's own call screen.
For that the mailbox service needs three secrets besides `WAKE_KEY`:

| Secret | What |
|---|---|
| `APPLE_KEY` | The text of the .p8 key file for Apple's push service |
| `APPLE_KEY_ID` | The key's ID |
| `APPLE_TEAM_ID` | The team's ID |

Without them, iPhones ring only while foon is open.

## Google Play

`.github/workflows/android.yml` builds foon for Android and calls between it
and a computer, on emulators of a phone and a laptop. On a version's tag, and
when started by hand on main, it also signs the package with foon's upload key
from the environment `release` and keeps it for a day, or 30 on a tag, as `google-play-package`,
with `packaging/android/whats-new/X.Y.Z.txt` beside it as `whats-new.txt`. The
shared publishing takes it from there: a tag's run for a release, a run by hand
on main for a trial by our own testers.

foon's first version goes on sale as soon as Google's review passes it, so the
owner's yes to sell it comes before it is sent for review.

Google takes each version code once. Before every upload of a version that was
uploaded already, raise `FOON_BUILD` in the workflow.
