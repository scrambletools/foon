# foon

Video calls between computers, from Scramble Tools. foon calls the other
computers on the same AVB network that take calls, and rings when one
calls. It also calls over the internet through WebRTC: a call link it
makes rings it from anywhere. On Windows it has no AVB calls, only
internet ones.

foon took calls over from [plaa](https://github.com/scrambletools/plaa),
which made them until now.

## Crates

- `foon`: the app. Its window lists the computers on the AVB network
  that take calls, each with a Call button and a choice to preview its
  calls, then the call links this
  computer made and a field to call someone else's. Settings, in five
  tabs, turns each kind of call on and picks the wired port, the name
  calls show, the camera on Linux, the camera and microphone internet
  calls send, the ring's tone and volume, the speaker, and the tray
  icon, which keeps foon running with its window closed; on a Mac foon is
  then only in the menu bar, not in the Dock. A call opens a
  window of its own, and so does the mirror, which shows this
  computer's camera to the person at it alone, with no call.
- `tslan-av-calling`: calls between computers on an AVB network, as
  tsLAN's AV Calling Profile describes them. It finds the computers that
  take calls, rings one or is rung, binds the other side's streams once
  a call is answered, and lines the call's sound and pictures up. A
  caller can let the callee preview the call (§4.8) by turning on the
  switch under the computers before it rings. A callee that previews the
  caller's computer then binds the caller's streams while it rings, and
  sends nothing until it answers. It
  runs as an extension on the network thread of avb-media, the AVB media
  crate in [Linux-AVB-Endpoint](https://github.com/scrambletools/Linux-AVB-Endpoint),
  which carries each computer's call streams: avb-endpointd's on Linux,
  and on a Mac an entity of avb-media's own.
- `call-mailbox`: call links, which ring their maker over the internet,
  and the mailbox on foon's service that passes a call's messages between
  the two apps until the call ends. It holds the messages and the
  mailbox's logic, which does no I/O, so the service and tests both run
  it.
- `internet-calling`: the app's side of calls over the internet. It
  keeps this computer's mailbox and the links it made, rings a link's
  maker and proves it holds the link's secret, and runs each call from
  ringing to hanging up. Once the maker's app rings, the caller offers a
  WebRTC session (str0m) for the call's sound and pictures, and the maker
  answers it when it takes the call; the link's secret vouches for both
  descriptions, so the service can't slip its own keys in. Where the
  caller turned on its preview switch and the maker's link asks for
  previews, the maker answers the offer as it rings instead: it sees and
  hears the caller, who sees a sign saying so, and sends nothing until
  it takes the call. A call then
  carries the Opus and H.264 frames the app codes, over UDP between the
  two computers, or through the TURN relays the mailbox gives both sides
  as the call rings, where neither can reach the other: one over UDP,
  and one over TLS on port 443 for networks that block UDP. Its tests
  run two apps against mailbox-server on 127.0.0.1, and calls through
  stand-in TURN servers over UDP and TLS.
- `mailbox-server`: the mailbox service as a server of its own,
  `foon-mailbox`. It runs call-mailbox's mailboxes over WebSockets on
  tokio, keeps each mailbox as a small file, and speaks TLS from
  certificate files.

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

## The mailbox service

Internet calls ring through a mailbox service, which foon's settings name
by its address. There are two ways to run it, and both speak the same
protocol from call-mailbox: `foon-mailbox` on a machine of our own, or a
Cloudflare Worker.

### foon-mailbox

`foon-mailbox` is one binary. It keeps the mailboxes in a folder, a file
of about 100 bytes each, and lets expired links go every hour:

```
cargo run -p mailbox-server -- --data mailboxes
```

That serves plain WebSockets on 127.0.0.1:8787. On a server it speaks TLS
from certbot's certificate, which it loads again within the hour once
certbot renews it:

```
foon-mailbox --listen 0.0.0.0:443 --data /var/lib/foon-mailbox/mailboxes \
  --cert /var/lib/foon-mailbox/tls/fullchain.pem --key /var/lib/foon-mailbox/tls/privkey.pem
```

`packaging/mailbox-server/` has a systemd unit for it, and a certbot
deploy hook that copies the renewed certificate where the service can
read it. certbot runs the hook on each renewal, so the first certificate
needs it run by hand, with `RENEWED_LINEAGE` naming its folder in
`/etc/letsencrypt/live/`.

### The Cloudflare Worker

`service/` holds the same service as a Cloudflare Worker, with a Durable
Object for each mailbox whose WebSockets hibernate between messages. It
has a Cargo workspace of its own, as it builds for wasm32 only:

```
cd service
cargo clippy --target wasm32-unknown-unknown
```

Running it takes worker-build (`cargo install worker-build --version
0.9.0`) and wrangler, which npx fetches into npm's cache, so foon's
repository holds no Node packages. `wrangler dev` builds the Worker and
serves it on 127.0.0.1:8787, and `npx wrangler@4.173.1 deploy` sends it
to Cloudflare, where it runs at `https://call.foon.run`, a custom domain
in foon.run's zone that foon uses, and at
`https://foon-mailbox.foon.workers.dev`, which earlier builds used:

```
cd service
npx wrangler@4.173.1 dev --ip 127.0.0.1 --port 8787
```

A call link opened in a browser gets a short page from the Worker
(`service/src/link.html`) that says to paste the link into foon and
points to foon.run. The link's secret, after the `#`, stays in the
browser, as browsers never send that part.

The relays come from Cloudflare's TURN service. As a call rings, the
Worker makes credentials for it with the TURN key that the secrets
`TURN_KEY_ID` and `TURN_KEY_API_TOKEN` name, gives them to both sides,
and revokes them when the call ends; they last four hours at most. It
gives them only while the account's TURN traffic over the last 31 days
stays under 700 GB, 70% of the 1,000 GB a month that Cloudflare relays
free, which it reads with the secrets `ACCOUNT_ID` and
`ANALYTICS_API_TOKEN` (a token with Account Analytics read). Without
any of the four, or when the traffic can't be read, calls ring with no
relay. Each secret is set with `npx wrangler@4.173.1 secret put NAME`
in service/, which asks for its value.

### Testing either

internet-calling's end-to-end tests start a mailbox-server of their own.
Given `INTERNET_CALLING_SERVICE`, they ring through that service instead,
such as `foon-mailbox` or `wrangler dev` on 127.0.0.1:8787:

```
INTERNET_CALLING_SERVICE=http://127.0.0.1:8787 cargo test -p internet-calling --test calls
```

Their calls ask no STUN server for their address outside the network
unless `INTERNET_CALLING_STUN` names one, such as
`stun.cloudflare.com:3478`.

A development build of foon can make an internet call with nobody
there. `--make-link FILE` makes a link, writes it to FILE and answers
its call, `--call-link LINK` calls a link, and `--hang-up-after SECONDS`
ends the call that long after it's answered. The test sends only the
microphone its settings name, and doesn't start without it. As the call
ends, foon's log says what it sent and brought. With `--relay-only`, that
side offers the call only through the relays its mailbox gives, and with
`--relay-only-tls` only through a relay reached over TLS.

## Updates

A release build of foon can update itself from its GitHub releases,
through scramble-ui's updater, as plaa does. foon goes online for it
only when you click Check for Updates in Settings. The check asks
GitHub for the latest release's `update.json` and its signature, with
no token and nothing about the computer. foon installs only a release
whose manifest is signed with foon's own update key, and Update and
Restart waits while a call rings or lasts. docs/RELEASING.md says how
releases are built and signed.

## License

foon is free software under the [GNU General Public License, version 3 or
later](LICENSE). You can use it for anything, including at work, and you can
change it and share it under the same license.

If the GPL does not suit you, for example because you want to build foon
into a closed source product, Scramble Tools LLC also offers a
[commercial license](COMMERCIAL.md). Write to
[legal@scramble.tools](mailto:legal@scramble.tools).

Versions before 1.0.0 were released under the MIT License or the Apache
License 2.0, at your option, and stay under them.

Contributions are accepted under the [Contributor License
Agreement](CLA.md). See [CONTRIBUTING.md](CONTRIBUTING.md).
