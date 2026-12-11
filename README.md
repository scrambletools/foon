# foon

Video calls between computers, from Scramble Tools. foon calls the other
computers on the same AVB network that take calls, and rings when one
calls. Calls over the internet come later, through WebRTC.

foon took calls over from [plaa](https://github.com/scrambletools/plaa),
which made them until now.

## Crates

- `foon`: the app. Its window lists the computers that take calls, each
  with a Call button. Settings turns calls on and picks the wired port,
  the name calls show, the camera on Linux, and the tray icon, which
  keeps foon running with its window closed. A call opens a window of
  its own.
- `tslan-av-calling`: calls between computers on an AVB network, as
  tsLAN's AV Calling Profile describes them. It finds the computers that
  take calls, rings one or is rung, binds the other side's streams once
  a call is answered, and lines the call's sound and pictures up. It
  runs as an extension on the network thread of avb-media, the AVB media
  crate in [Linux-AVB-Endpoint](https://github.com/scrambletools/Linux-AVB-Endpoint),
  which carries each computer's call streams: avb-endpointd's on Linux,
  and on a Mac an entity of avb-media's own.
- `call-mailbox`: call links, which ring their maker over the internet,
  and the mailbox on foon's service that passes a call's messages between
  the two apps until the call ends. It holds the messages and the
  mailbox's logic, which does no I/O, so the service and tests both run
  it.

## Building

foon builds with stable Rust 1.95 or later, and FFmpeg's development
libraries.

```
cargo test
```

On a Mac, `packaging/macos/bundle.sh` builds foon-dev.app.

A development build can make a test call nobody attends:
`--call NAME` rings the computer of that name once it takes calls,
`--answer NAME` answers that computer's call, and
`--hang-up-after SECONDS` ends the call that long after it's answered.
Each step goes to foon's log. Release builds don't take these options.

```
open target/macos/foon-dev.app --stderr /tmp/foon.log --args --call "Linux Desktop" --hang-up-after 120
```

## License

foon is licensed under either the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option.
