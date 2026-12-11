# foon

Video calls between computers, from Scramble Tools. foon calls the other
computers on the same AVB network that take calls, and rings when one
calls. Calls over the internet come later, through WebRTC.

foon took calls over from [plaa](https://github.com/scrambletools/plaa),
which made them until now.

## Crates

- `tslan-av-calling`: calls between computers on an AVB network, as
  tsLAN's AV Calling Profile describes them. It finds the computers that
  take calls, rings one or is rung, binds the other side's streams once
  a call is answered, and lines the call's sound and pictures up. It
  runs as an extension on the network thread of avb-media, the AVB media
  crate in [Linux-AVB-Endpoint](https://github.com/scrambletools/Linux-AVB-Endpoint),
  which carries each computer's call streams: avb-endpointd's on Linux,
  and on a Mac an entity of avb-media's own.

## Building

foon builds with stable Rust 1.95 or later.

```
cargo test
```

## License

foon is licensed under either the [MIT License](LICENSE-MIT) or the
[Apache License 2.0](LICENSE-APACHE), at your option.
