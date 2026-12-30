[foon](https://foon.run) makes video calls between computers, over an AVB network or the internet. It is written in Rust, open source (MIT or Apache-2.0), runs natively on Wayland, and takes its colors from the Omarchy theme, following it as it changes.

- The package builds from source, from the tagged archive, and runs its tests.
- Calls over the internet need nothing more. Calls over an AVB network also need `avb-endpointd` and `gptpd`, which are optional: without them foon shows those calls as unavailable, and it takes them up once both are installed. foon has no install script and enables no service.
- It links FFmpeg, whose libraries change names between major versions, so `rebuild_on` names it.
- `upstream` watches foon's GitHub releases, which are published only once all their files are in them, so new versions need no request from us. We send one when the recipe itself changes.
