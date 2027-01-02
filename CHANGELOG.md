# Changelog

## [Unreleased]

### Added

- Ready-made packages for Arch Linux, Arch Linux ARM and Arch Linux
  RISC-V, in one download with avb-endpointd and gptpd. They carry
  foon's own FFmpeg, so a new FFmpeg on Arch doesn't stop foon.
- On Arch, Update and Restart installs the new version, unless foon came
  from a pacman repository, which then updates it.
- Packages for Fedora 45 and Ubuntu 26.10.
- Internet calls send the camera's full resolution, up to 4K, as far as
  the network and the computer bear it. They sent 720p at most.
- Settings can lower the quality of internet calls to save data. It
  limits what foon sends, and what it asks the other side to send.

### Changed

- foon runs on Linux without avb-endpointd and gptpd. Internet calls work
  as ever, and calls on the AVB network show as unavailable, naming what
  to install. They come on by themselves once both are installed, with
  the settings they had.
- For Debian, Ubuntu and Fedora there is one download for each system,
  with foon, avb-endpointd and gptpd in it and a script that installs
  them. It keeps an avb-endpointd or gptpd that is already newer.
- On a Mac, calls and secure connections use macOS's own encryption.
- On a Mac with the menu bar item on, foon leaves the Dock and the app
  switcher while it has no window open. It is back as a window opens, as
  for an incoming call.

### Fixed

- On phones, the camera button stands further from the settings button.
- The switch under the call link field stands further from it.
- Settings offer the system's accent color only where the system has one.
  Elsewhere the switch stayed on and did nothing.
- foon in Malay reads from left to right. It was mirrored as if
  Malay were written in Arabic letters.
- A new link for a day says that it ends in 24 hours, not 25.
- On Linux, foon stopped as it started where Mesa's software Vulkan
  driver draws it on a processor without half-precision floats, as on
  RISC-V and on PCs from before about 2012. `WGPU_BACKEND=gl` is no
  longer needed there.

## [1.0.0] - 2026-12-30

### Added

- Call previews, for AVB calls and internet calls. A switch beside
  Call, and in the calling window, lets the person you call see and
  hear you while it rings. Their foon shows a preview only from the
  computers and links they chose, and sends nothing until they answer.
  The calling window says when they can see and hear you. AVB calls do
  it as AV Calling 4.8 describes; older foons and call services ring
  without it.
- Check how you look before a call. The camera button at the top of
  foon's window opens a live, mirrored view of your camera that only you
  see. It shows the camera Settings name for calls, or the first one,
  and closes when you make or accept a call, which then has the camera.
- Raw video in AVB calls. A Mac's camera sends raw 4:2:2 pictures when
  the other side asks for tsLAN Basic Video's raw format, and raw
  pictures from the other side show whole once their last line is due.
- AVB calls line up sound and picture by the delays each side states,
  as Basic Video asks. foon times each camera, keeps its delay in
  picture-latencies.toml in its data folder, and keeps the same delay
  for a whole call, with the camera turned off and on again.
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

### Changed

- foon is now under the GNU General Public License, version 3 or later,
  in place of the MIT License or the Apache License 2.0. Scramble Tools
  also offers a commercial license, which COMMERCIAL.md describes.
  Earlier versions keep their license.
- Every package carries the license texts of the open source code foon is
  built from.
- AVB calls send a key picture at least once a second, at most 195,000
  octets a picture, and H.264 at no higher a level than the pictures
  need, as Basic Video asks. A picture that would be too late or too
  big is left out whole, and the next one is a key picture.
- An AVB stream that brings no picture for a second shows the other
  side's camera as off.
- The Linux packages need avb-endpointd 0.8.0, and the release carries
  it with gptpd 0.2.5.
- About foon on macOS names Scramble Tools LLC.

### Fixed

- foon times the H.264 pictures of AVB calls by their AVTP timestamps
  alone, so pictures from a talker that writes RFC 6184's 90 kHz H.264
  timestamps show at the right time.
- Sound devices that take 24-bit samples, as many USB headsets do, were
  silent. They now play the ring and a call's sound, and record the
  microphone.
- A Name in calls typed without pressing Enter wasn't saved. Closing
  Settings now saves what was typed in its fields.
- A ring could stay silent when the sound device asked for sound before
  the ring had any ready.
- AVB calls to and from a computer went without sound once a controller
  had renamed its Call streams. foon now finds them whatever their names.
- On Linux, another program of the same user could cut foon off from
  D-Bus, crash it or use up its memory. foon now has zbus 5.19.2, which
  fixes that.
- On an X11 desktop without libxkbcommon's X11 library, foon crashed as
  it started. Its Linux packages now ask for the X11 libraries it loads.

### Known issues

- On Linux, foon stops as it starts where Mesa's software Vulkan driver
  draws its window on a processor without half-precision float
  instructions: most RISC-V ones, and x86-64 ones from before about 2012.
  Start it with `WGPU_BACKEND=gl foon`. A graphics card with a Vulkan
  driver of its own shouldn't be affected.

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
