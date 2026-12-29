[foon](https://foon.run) makes video calls between computers, directly over the local network or the internet. It is written in Rust, open source (MIT or Apache-2.0), runs natively on Wayland, and takes its colors from the Omarchy theme, following it as it changes.

- The package builds from source, from the tagged archive, and runs its tests.
- It depends on `avb-endpointd`, which rings foon for calls over AVB networks and whose helper opens raw sockets so that foon runs without root. foon has no install script and enables no service.
- It links FFmpeg, whose libraries change names between major versions, so `rebuild_on` names it.
- `"sync": false`: we send each version as a pull request, already built and tested.
