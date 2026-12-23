# Changelog

## [Unreleased]

### Added

- Settings can name another call service for internet calls, such as
  one you run yourself: the Cloudflare Worker on your own Cloudflare
  account, or foon-mailbox on a server of yours. foon.run's tour shows
  how to set up either. Calls ring only between computers that name the
  same service.
- Calls ring with the tone picked in Settings: Chime, Bell, Marimba,
  Beeps or Soft. The ring has a volume of its own, and a button plays
  the tone. Settings also names the speaker calls ring on.
- Settings is split into tabs, as plaa's is: General, Sound, Network,
  Internet and Appearance.

### Fixed

- A ring could stay silent when the sound device asked for sound before
  the ring had any ready.

## [0.7.0] - 2026-12-16

foon's first release. It makes the video calls plaa made before plaa
0.8.0.

### Added

- Calls between computers on the same AVB network, on Linux and macOS.
  foon's window lists the computers there that take calls, each with a
  Call button, and foon rings when one of them calls. Calls follow
  tsLAN's AV Calling Profile. On Linux they go through avb-endpointd; on
  a Mac, foon runs an AVB entity of its own, which needs the BPF devices
  plaa's installer sets up.
- Calls over the internet, on Linux, macOS and Windows. foon makes call
  links on call.foon.run, and a link rings its maker from anywhere. A
  call's sound and picture go straight between the two computers over
  WebRTC, or through Cloudflare's relays where neither can reach the
  other: over UDP, or over TLS on port 443 on networks that block UDP.
  The call service never sees a link's secret and can't put its own
  keys into a call.
- On Windows, foon has internet calls only, with no AVB calls.
- Settings turns each kind of call on, and picks the wired port, the
  name calls show, the camera AVB calls send on Linux, and the camera
  and microphone internet calls send.
- On a computer with no hardware video encoder, Settings can download
  Cisco's OpenH264 to code the camera's pictures for internet calls.
- Settings has plaa's Appearance choices: light or dark, the accent
  color, corner radius, animations, and whether a call's buttons float
  over its pictures and hide while the pointer rests, or stay in a bar
  at the bottom of the window.
- On Linux and macOS, a tray icon, or a menu bar item on a Mac, keeps
  foon running with its window closed, so calls still ring.
- Settings has Check for Updates, which asks GitHub for foon's latest
  release only when you click it. Update and Restart installs a newer
  Windows installer, Mac disk image, or Linux .deb or .rpm in place,
  and waits while a call rings or lasts. A copy from an Arch package or
  from outside any package shows how to update it instead. Each release
  carries a manifest signed with foon's own key, and foon installs
  nothing that doesn't match it. Updates start with the release after
  this one.
- foon speaks 38 languages.
- Packages: .deb for Debian 13 and Ubuntu 24.04 and 26.04, .rpm for
  Fedora 44, and a PKGBUILD for Arch Linux, each for x86_64, aarch64
  and riscv64; MSI installers for Windows on x64 and arm64, signed by
  Scramble Tools LLC; and disk images for Macs with Apple Silicon and
  with Intel, signed and notarized. The Linux packages need
  avb-endpointd, and the release carries its packages and gptpd's.
