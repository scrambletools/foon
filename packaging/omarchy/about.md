[foon](https://foon.run) makes video calls between computers, over an AVB network or the internet. It is written in Rust, open source (MIT or Apache-2.0), runs natively on Wayland, and takes its colors from the Omarchy theme, following it as it changes.

- The package builds from source, from the tagged archive, and runs its tests.
- Calls over the internet need nothing more. Calls over an AVB network also need `avb-endpointd` and `gptpd`, which are optional: without them foon shows those calls as unavailable, and it takes them up once both are installed. foon has no install script and enables no service.
- It links FFmpeg, whose libraries change names between major versions, so `rebuild_on` names it.
- `"sync": false`: we send each version as a pull request, already built and tested.
