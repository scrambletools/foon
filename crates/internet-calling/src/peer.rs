//! The call's sound and picture: a WebRTC peer (str0m) on a thread of its own, with a UDP socket on each of this computer's addresses and the call's relays, reading each on a thread of its own.

use std::io::{self, ErrorKind};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use call_mailbox::{CallId, Relay};
use str0m::bwe::{Bitrate, BweKind};
use str0m::change::{SdpAnswer, SdpOffer, SdpPendingOffer};
use str0m::format::Codec;
use str0m::media::{Direction, Frequency, KeyframeRequestKind, MediaKind, MediaTime, Mid, Pt};
use str0m::net::{Protocol, Receive};
use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc, RtcConfig};

use crate::relay::Relaying;
use crate::{Routing, stun, turn};

/// What the network is first thought to bear, and what this side would like to send at most.
const START_RATE: Bitrate = Bitrate::kbps(1_000);

/// H.264's constrained baseline profile at level 5.1, as descriptions write it.
const CONSTRAINED_BASELINE: u32 = 0x0042_e033;

/// The most a call may send a second unless the app says less: a camera's picture at its full resolution.
pub const MOST_RATE: u64 = 15_000_000;

/// How long the STUN servers have to say this computer's address outside its network, and when each is asked.
const GATHER_WAIT: Duration = Duration::from_millis(1_000);
const ASK_AT: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_millis(250),
    Duration::from_millis(600),
];

/// How much longer the other sockets have once one is answered, as an unanswered one, often IPv6 with no STUN server reaching it, would hold the call up for the whole wait.
const GATHER_GRACE: Duration = Duration::from_millis(150);

/// The longest gathering waits before looking at the relays again.
const RELAY_LOOK: Duration = Duration::from_millis(50);

/// How long gathering waits for a relay once GATHER_WAIT has passed with none allocated, as a relay over TLS takes a few more round trips.
const RELAY_WAIT: Duration = Duration::from_secs(3);

/// How long the two sides may take to find a way to each other once both descriptions are known.
const CONNECT_WAIT: Duration = Duration::from_secs(15);

/// The longest the peer waits before looking at the time again.
const LOOK_EVERY: Duration = Duration::from_millis(100);

/// How long a socket's reader waits before seeing whether the peer stopped.
pub(crate) const READ_WAIT: Duration = Duration::from_millis(200);

/// Larger than any datagram a peer sends.
pub(crate) const DATAGRAM_MOST: usize = 2_048;

/// Whether a frame is sound or picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Opus.
    Sound,
    /// H.264 in Annex B form, with start codes.
    Picture,
}

/// A coded frame of a call's sound or picture.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Frame {
    pub kind: Kind,
    /// When it was captured, on a clock the side's sound and picture share.
    pub time: Duration,
    pub data: Arc<[u8]>,
}

/// What the call's sound and picture bring the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Media {
    /// A frame from the other side; not `whole` when something before it was lost, so a picture may need a keyframe.
    Frame { frame: Frame, whole: bool },
    /// What the network bears for this side's sound and picture now, in bits a second.
    Rate(u64),
    /// The other side lost the picture and wants a keyframe.
    KeyframeWanted,
}

/// How the call's sound and picture get through.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MediaState {
    /// The two sides have yet to say how to reach each other.
    #[default]
    Waiting,
    /// Trying the ways between the two computers.
    Connecting,
    /// Sound and picture go both ways.
    Connected,
    /// The way between them broke, and is being tried again.
    Interrupted,
    /// No way between them was found.
    Failed,
}

/// The ways a call's peer may find to the other side besides this computer's own addresses.
pub(crate) struct Routes {
    /// STUN servers, as `host:port`.
    pub(crate) stun: Vec<String>,
    /// The relays the mailbox gave for the call.
    pub(crate) relays: Vec<Relay>,
    /// Which ways to offer the other side.
    pub(crate) routing: Routing,
    /// The one authority to trust for a relay's server over TLS, in DER, or nothing for the system's.
    pub(crate) relay_authority: Option<Vec<u8>>,
    /// The most bits a second to send, which the app may change, and to ask of the other side.
    pub(crate) most: Arc<AtomicU64>,
}

/// What the peer tells the running thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PeerSaid {
    /// This side's offer or answer, for the other side.
    Description(String),
    Media(MediaState),
}

/// What comes to the peer's thread.
pub(crate) enum ToPeer {
    Frame(Frame),
    WantKeyframe,
    /// The other side's answer to this side's offer.
    Answer(String),
    /// A datagram one of the sockets read.
    Datagram {
        local: SocketAddr,
        from: SocketAddr,
        data: Vec<u8>,
    },
    /// A whole message from the server of relay number `relay`.
    Relayed {
        relay: usize,
        data: Vec<u8>,
    },
    Stop,
}

/// Where the app's frames go: to the call's peer, while a call has one and this side may send.
#[derive(Clone, Default)]
pub struct Sending {
    pub(crate) peer: Arc<Mutex<Option<Sender<ToPeer>>>>,
    /// Whether the call lets this side's sound and pictures go: once answered, or for a caller during a preview it lets run.
    allowed: Arc<AtomicBool>,
    pub(crate) most: Arc<AtomicU64>,
}

impl Sending {
    /// Sends a frame of this side's sound or picture; false when no call carries them, or the call doesn't let them go yet.
    pub fn send(&self, frame: Frame) -> bool {
        self.allowed.load(Ordering::Acquire) && self.tell(ToPeer::Frame(frame))
    }

    pub(crate) fn allow(&self, allowed: bool) {
        self.allowed.store(allowed, Ordering::Release);
    }

    /// Asks the other side for a keyframe, as when the picture can't be decoded.
    pub fn want_keyframe(&self) -> bool {
        self.tell(ToPeer::WantKeyframe)
    }

    /// Sends at most `bits` a second from now on, and asks as much of the other side from the next call on.
    pub fn set_most(&self, bits: u64) {
        self.most.store(bits, Ordering::Relaxed);
    }

    fn tell(&self, message: ToPeer) -> bool {
        self.peer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .is_some_and(|peer| peer.send(message).is_ok())
    }
}

/// A call's peer, which stops when dropped.
pub(crate) struct Peer {
    pub(crate) input: Sender<ToPeer>,
    thread: Option<JoinHandle<()>>,
}

impl Peer {
    /// Starts the peer for `call`, offering, or answering `offer`, and telling the running thread through `said` and the app through `media`.
    pub(crate) fn start(
        call: CallId,
        offer: Option<String>,
        routes: Routes,
        said: Sender<(CallId, PeerSaid)>,
        media: Option<Sender<Media>>,
    ) -> io::Result<Peer> {
        let (input, inputs) = mpsc::channel();
        let own = input.clone();
        let thread = std::thread::Builder::new()
            .name("call media".into())
            .spawn(move || {
                let told = said.clone();
                if let Err(error) = run(call, offer, &routes, said, media, &own, &inputs) {
                    eprintln!("internet-calling: the call's sound and picture stopped: {error}");
                    let _ = told.send((call, PeerSaid::Media(MediaState::Failed)));
                }
            })?;
        Ok(Peer {
            input,
            thread: Some(thread),
        })
    }

    /// Stops the peer and waits for its thread to end.
    pub(crate) fn stop_and_wait(mut self) {
        let _ = self.input.send(ToPeer::Stop);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.input.send(ToPeer::Stop);
    }
}

/// Runs the peer until it is told to stop.
fn run(
    call: CallId,
    offer: Option<String>,
    routes: &Routes,
    said: Sender<(CallId, PeerSaid)>,
    media: Option<Sender<Media>>,
    own: &Sender<ToPeer>,
    inputs: &Receiver<ToPeer>,
) -> Result<(), String> {
    let stop = Arc::new(AtomicBool::new(false));
    let _stopping = Stopping(stop.clone());
    let found = addresses();
    let mut sockets = Vec::new();
    for address in &found {
        sockets.push(listen(*address, own, &stop)?);
    }
    // The relays, from the first address that isn't this computer's own loopback and has servers of its family.
    let mut relays = Vec::new();
    for address in found.iter().filter(|address| !address.is_loopback()) {
        let servers: Vec<turn::Server> = turn::servers(&routes.relays, address.is_ipv4())
            .into_iter()
            .filter(|server| {
                routes.routing != Routing::RelayedOverTls
                    || server.transport == turn::Transport::Tls
            })
            .collect();
        if servers.is_empty() {
            continue;
        }
        for server in servers {
            let at = server.address;
            match Relaying::open(
                relays.len(),
                server,
                *address,
                routes.relay_authority.as_ref(),
                own,
                &stop,
            ) {
                Ok(relaying) => relays.push(relaying),
                Err(error) => {
                    eprintln!("internet-calling: could not reach the relay at {at}: {error}")
                }
            }
        }
        break;
    }
    let Some(reflexive) = gather(&sockets, &routes.stun, &mut relays, inputs) else {
        return Ok(());
    };
    let mut session = Session {
        call,
        rtc: coding().build(Instant::now()),
        sockets,
        relays,
        said,
        media,
        sound: None,
        picture: None,
        sound_pt: None,
        picture_pt: None,
        zero: None,
        state: MediaState::Waiting,
        connecting_since: None,
        timeout: Instant::now(),
        most: routes.most.clone(),
        asked: None,
        estimate: START_RATE.as_u64(),
        allowed: 0,
    };
    if routes.routing == Routing::Every {
        let hosts: Vec<SocketAddr> = session.sockets.iter().map(|(local, _)| *local).collect();
        for host in hosts {
            let candidate = Candidate::host(host, "udp").map_err(|error| error.to_string())?;
            session.rtc.add_local_candidate(candidate);
            session.drain()?;
        }
        for (mapped, base) in reflexive {
            let candidate = Candidate::server_reflexive(mapped, base, "udp")
                .map_err(|error| error.to_string())?;
            session.rtc.add_local_candidate(candidate);
            session.drain()?;
        }
    }
    // In the relays' order, so the agent likes a relay over UDP best.
    let relayed: Vec<(SocketAddr, SocketAddr)> = session
        .relays
        .iter()
        .filter_map(|relay| Some((relay.allocation.relayed()?, relay.local)))
        .collect();
    if relayed.is_empty() && routes.routing != Routing::Every {
        return Err("no relay to reach the other side through".into());
    }
    for (relayed, local) in relayed {
        let candidate =
            Candidate::relayed(relayed, local, "udp").map_err(|error| error.to_string())?;
        session.rtc.add_local_candidate(candidate);
        session.drain()?;
    }
    let mut pending = None;
    let description = match offer {
        None => {
            let mut change = session.rtc.sdp_api();
            let sound = change.add_media(MediaKind::Audio, Direction::SendRecv, None, None, None);
            let picture = change.add_media(MediaKind::Video, Direction::SendRecv, None, None, None);
            let (offer, waiting) = change.apply().ok_or("no offer to make")?;
            session.drain()?;
            session.sound = Some(sound);
            session.picture = Some(picture);
            pending = Some(waiting);
            offer.to_sdp_string()
        }
        Some(offer) => {
            session.asked = picture_limit(&offer);
            let offer = SdpOffer::from_sdp_string(&offer).map_err(|error| error.to_string())?;
            let answer = session
                .rtc
                .sdp_api()
                .accept_offer(offer)
                .map_err(|error| error.to_string())?;
            session.drain()?;
            session.connecting()?;
            answer.to_sdp_string()
        }
    };
    let _ = session.said.send((
        call,
        PeerSaid::Description(with_picture_limit(
            &description,
            routes.most.load(Ordering::Relaxed),
        )),
    ));
    session.go(inputs, pending)
}

/// A peer for Opus, and for H.264 of up to 4K at 30 pictures a second, each profile at level 5.1.
fn coding() -> RtcConfig {
    let mut config = Rtc::builder()
        .clear_codecs()
        .enable_opus(true, false)
        .enable_bwe(Some(START_RATE));
    for (payload, resent, profile) in [
        (127, 121, 0x0042_0033),
        (108, 109, CONSTRAINED_BASELINE),
        (123, 119, 0x004d_0033),
        (114, 115, 0x0064_0033),
    ] {
        config
            .codec_config()
            .add_h264(payload.into(), Some(resent.into()), true, profile);
    }
    config
}

/// Sets the readers' flag when the peer ends, however it ends.
struct Stopping(Arc<AtomicBool>);

impl Drop for Stopping {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// The addresses to listen on: the ones this computer reaches the internet from, or failing those, its loopback address, so calls between apps on it still work.
fn addresses() -> Vec<IpAddr> {
    // Connecting a UDP socket sends nothing: it only picks the address that would be sent from, here toward documentation addresses.
    let probes = [
        (
            IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1)), 9),
        ),
        (
            IpAddr::V6(Ipv6Addr::UNSPECIFIED),
            SocketAddr::new(
                IpAddr::V6(Ipv6Addr::new(0x2001, 0xdb8, 0, 0, 0, 0, 0, 1)),
                9,
            ),
        ),
    ];
    let mut found = Vec::new();
    for (unspecified, probe) in probes {
        let Ok(socket) = UdpSocket::bind(SocketAddr::new(unspecified, 0)) else {
            continue;
        };
        if socket.connect(probe).is_err() {
            continue;
        }
        let Ok(local) = socket.local_addr() else {
            continue;
        };
        let usable = match local.ip() {
            IpAddr::V4(ip) => !ip.is_unspecified() && !ip.is_loopback() && !ip.is_link_local(),
            IpAddr::V6(ip) => {
                !ip.is_unspecified() && !ip.is_loopback() && !ip.is_unicast_link_local()
            }
        };
        if usable {
            found.push(local.ip());
        }
    }
    if found.is_empty() {
        found.push(IpAddr::V4(Ipv4Addr::LOCALHOST));
    }
    found
}

/// Opens a socket on `address`, reading it into the peer's inputs until the peer stops.
fn listen(
    address: IpAddr,
    own: &Sender<ToPeer>,
    stop: &Arc<AtomicBool>,
) -> Result<(SocketAddr, UdpSocket), String> {
    let socket = UdpSocket::bind(SocketAddr::new(address, 0)).map_err(|error| error.to_string())?;
    let local = socket.local_addr().map_err(|error| error.to_string())?;
    let reading = socket.try_clone().map_err(|error| error.to_string())?;
    let (input, stop) = (own.clone(), stop.clone());
    std::thread::Builder::new()
        .name("call socket".into())
        .spawn(move || read(&reading, local, &input, &stop))
        .map_err(|error| error.to_string())?;
    Ok((local, socket))
}

/// Reads `socket` into the peer's inputs until the peer stops.
fn read(socket: &UdpSocket, local: SocketAddr, input: &Sender<ToPeer>, stop: &AtomicBool) {
    let _ = socket.set_read_timeout(Some(READ_WAIT));
    let mut buffer = vec![0; DATAGRAM_MOST];
    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((size, from)) => {
                let data = buffer[..size].to_vec();
                if input.send(ToPeer::Datagram { local, from, data }).is_err() {
                    return;
                }
            }
            // Windows reports a port that refused an earlier datagram on the next read.
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::WouldBlock
                        | ErrorKind::TimedOut
                        | ErrorKind::Interrupted
                        | ErrorKind::ConnectionReset
                        | ErrorKind::ConnectionRefused
                ) => {}
            Err(error) => {
                eprintln!("internet-calling: could not read the call's socket {local}: {error}");
                return;
            }
        }
    }
}

/// Asks the STUN servers for each socket's address outside this computer's network, giving each found with the socket's own, while the relays allocate; nothing if the peer was stopped meanwhile.
fn gather(
    sockets: &[(SocketAddr, UdpSocket)],
    servers: &[String],
    relays: &mut [Relaying],
    inputs: &Receiver<ToPeer>,
) -> Option<Vec<(SocketAddr, SocketAddr)>> {
    let servers: Vec<SocketAddr> = servers
        .iter()
        .filter_map(|server| server.to_socket_addrs().ok())
        .flatten()
        .collect();
    let mut asks = Vec::new();
    for (local, socket) in sockets {
        for server in &servers {
            if server.is_ipv4() == local.is_ipv4() {
                let mut transaction = [0; 12];
                getrandom::fill(&mut transaction).expect("the system gives random numbers");
                asks.push((*local, socket, *server, transaction));
            }
        }
    }
    let mut found: Vec<(SocketAddr, SocketAddr)> = Vec::new();
    let mut locals: Vec<SocketAddr> = asks.iter().map(|ask| ask.0).collect();
    locals.dedup();
    let mut answered: Vec<SocketAddr> = Vec::new();
    let began = Instant::now();
    let mut until = began + GATHER_WAIT;
    let mut asked = 0;
    loop {
        let now = Instant::now();
        for relaying in relays.iter_mut() {
            relaying.allocation.tick(now);
            relaying.flush();
        }
        let asking = answered.len() < locals.len() && now < until;
        if !asking && !allocating(relays, now.saturating_duration_since(began)) {
            break;
        }
        if asking && asked < ASK_AT.len() && began.elapsed() >= ASK_AT[asked] {
            for (local, socket, server, transaction) in &asks {
                if !answered.contains(local) {
                    let _ = socket.send_to(&stun::request(transaction), server);
                }
            }
            asked += 1;
        }
        let next_ask = ASK_AT.get(asked).map_or(until, |at| began + *at).min(until);
        let wait = if asking {
            next_ask
                .saturating_duration_since(Instant::now())
                .clamp(Duration::from_millis(1), RELAY_LOOK)
        } else {
            RELAY_LOOK
        };
        match inputs.recv_timeout(wait) {
            Ok(ToPeer::Relayed { relay, data }) => {
                if let Some(relaying) = relays.get_mut(relay) {
                    relaying.allocation.take(&data, Instant::now());
                    relaying.flush();
                }
            }
            Ok(ToPeer::Datagram { local, data, .. }) => {
                let mapped = asks
                    .iter()
                    .filter(|ask| ask.0 == local)
                    .find_map(|ask| stun::mapped_address(&data, &ask.3));
                if let Some(mapped) = mapped
                    && !answered.contains(&local)
                {
                    answered.push(local);
                    until = until.min(Instant::now() + GATHER_GRACE);
                    // An address with no NAT in front of it is already a host candidate.
                    if mapped != local {
                        found.push((mapped, local));
                    }
                }
            }
            Ok(ToPeer::Stop) | Err(RecvTimeoutError::Disconnected) => return None,
            Ok(_) | Err(RecvTimeoutError::Timeout) => {}
        }
    }
    Some(found)
}

/// Whether gathering still waits for the relays, `waited` into it: for all of them to settle until GATHER_WAIT, then while none has allocated until RELAY_WAIT.
fn allocating(relays: &[Relaying], waited: Duration) -> bool {
    if relays.iter().all(|relay| relay.allocation.settled()) {
        return false;
    }
    waited < GATHER_WAIT
        || (waited < RELAY_WAIT
            && relays
                .iter()
                .all(|relay| relay.allocation.relayed().is_none()))
}

/// The peer once its sockets are open.
struct Session {
    call: CallId,
    rtc: Rtc,
    sockets: Vec<(SocketAddr, UdpSocket)>,
    relays: Vec<Relaying>,
    said: Sender<(CallId, PeerSaid)>,
    media: Option<Sender<Media>>,
    sound: Option<Mid>,
    picture: Option<Mid>,
    sound_pt: Option<Pt>,
    picture_pt: Option<Pt>,
    /// When the app's frame time zero was, so both kinds of frames share one clock in the sender reports.
    zero: Option<Instant>,
    state: MediaState,
    /// When both descriptions were known, until the two sides connect.
    connecting_since: Option<Instant>,
    timeout: Instant,
    /// The most bits a second the app lets go, and the most the other side asked for.
    most: Arc<AtomicU64>,
    asked: Option<u64>,
    /// What the network bears, and the most the call is set to send.
    estimate: u64,
    allowed: u64,
}

impl Session {
    /// Takes what comes until told to stop, accepting the answer to `pending` when it comes.
    fn go(
        &mut self,
        inputs: &Receiver<ToPeer>,
        mut pending: Option<SdpPendingOffer>,
    ) -> Result<(), String> {
        loop {
            self.follow_most();
            let wait = self
                .timeout
                .saturating_duration_since(Instant::now())
                .min(LOOK_EVERY);
            match inputs.recv_timeout(wait) {
                Ok(ToPeer::Stop) | Err(RecvTimeoutError::Disconnected) => break,
                Ok(ToPeer::Datagram { local, from, data }) => self.receive(from, local, &data)?,
                Ok(ToPeer::Relayed { relay, data }) => self.relayed(relay, &data)?,
                Ok(ToPeer::Frame(frame)) => self.write(frame)?,
                Ok(ToPeer::WantKeyframe) => self.want_keyframe()?,
                Ok(ToPeer::Answer(answer)) => {
                    let Some(pending) = pending.take() else {
                        continue;
                    };
                    self.asked = picture_limit(&answer);
                    let answer =
                        SdpAnswer::from_sdp_string(&answer).map_err(|error| error.to_string())?;
                    self.rtc
                        .sdp_api()
                        .accept_answer(pending, answer)
                        .map_err(|error| error.to_string())?;
                    self.drain()?;
                    self.connecting()?;
                }
                Err(RecvTimeoutError::Timeout) => {}
            }
            for relay in &mut self.relays {
                relay.allocation.tick(Instant::now());
                relay.flush();
            }
            if Instant::now() >= self.timeout {
                self.rtc
                    .handle_input(Input::Timeout(Instant::now()))
                    .map_err(|error| error.to_string())?;
                self.drain()?;
            }
            if self
                .connecting_since
                .is_some_and(|since| since.elapsed() >= CONNECT_WAIT)
            {
                self.connecting_since = None;
                self.set_state(MediaState::Failed);
            }
        }
        self.rtc.disconnect();
        for relay in &mut self.relays {
            relay.allocation.release(Instant::now());
            relay.flush();
        }
        Ok(())
    }

    /// Both descriptions are known: the two sides start looking for each other.
    fn connecting(&mut self) -> Result<(), String> {
        self.follow_most();
        self.connecting_since = Some(Instant::now());
        self.set_state(MediaState::Connecting);
        self.drain()
    }

    /// Keeps to the less of what the app lets go and what the other side asked for.
    fn follow_most(&mut self) {
        let most = self.most.load(Ordering::Relaxed);
        let allowed = self.asked.map_or(most, |asked| asked.min(most));
        if self.allowed != allowed {
            self.allowed = allowed;
            self.rtc
                .bwe()
                .set_bitrate(Bitrate::ZERO, Bitrate::bps(allowed));
            self.tell_app(Media::Rate(self.estimate.min(allowed)));
        }
    }

    fn set_state(&mut self, state: MediaState) {
        if self.state != state {
            self.state = state;
            let _ = self.said.send((self.call, PeerSaid::Media(state)));
        }
    }

    fn tell_app(&self, media: Media) {
        if let Some(sink) = &self.media {
            let _ = sink.send(media);
        }
    }

    /// Takes what a relay's server sent: the other side's datagrams, unwrapped, come to the relayed address.
    fn relayed(&mut self, relay: usize, data: &[u8]) -> Result<(), String> {
        let Some(relaying) = self.relays.get_mut(relay) else {
            return Ok(());
        };
        let taken = relaying.allocation.take(data, Instant::now());
        relaying.flush();
        match (taken, relaying.allocation.relayed()) {
            (turn::Relayed::Data { from, data }, Some(relayed)) => {
                self.receive(from, relayed, &data)
            }
            _ => Ok(()),
        }
    }

    fn receive(
        &mut self,
        source: SocketAddr,
        destination: SocketAddr,
        data: &[u8],
    ) -> Result<(), String> {
        let now = Instant::now();
        let Ok(contents) = data.try_into() else {
            return Ok(());
        };
        let input = Input::Receive(
            now,
            Receive {
                proto: Protocol::Udp,
                source,
                destination,
                contents,
            },
        );
        if !self.rtc.accepts(&input) {
            return Ok(());
        }
        // A datagram the peer can't make sense of is dropped, as any stray one would be.
        let _ = self.rtc.handle_input(input);
        self.drain()
    }

    fn write(&mut self, frame: Frame) -> Result<(), String> {
        if self.state != MediaState::Connected {
            return Ok(());
        }
        let (mid, rate) = match frame.kind {
            Kind::Sound => (self.sound, Frequency::FORTY_EIGHT_KHZ),
            Kind::Picture => (self.picture, Frequency::NINETY_KHZ),
        };
        let Some(mid) = mid else {
            return Ok(());
        };
        let now = Instant::now();
        let zero = *self
            .zero
            .get_or_insert_with(|| now.checked_sub(frame.time).unwrap_or(now));
        let micros = u64::try_from(frame.time.as_micros()).unwrap_or(u64::MAX);
        let time = MediaTime::from_micros(micros).rebase(rate);
        let known = match frame.kind {
            Kind::Sound => &mut self.sound_pt,
            Kind::Picture => &mut self.picture_pt,
        };
        let Some(writer) = self.rtc.writer(mid) else {
            return Ok(());
        };
        if known.is_none() {
            *known = payload_type(writer.payload_params(), frame.kind);
        }
        let Some(pt) = *known else {
            return Ok(());
        };
        // A frame the peer can't take now, as when its queue is full, is dropped like a lost one.
        let _ = writer.write(pt, zero + frame.time, time, frame.data);
        self.drain()
    }

    fn want_keyframe(&mut self) -> Result<(), String> {
        let Some(mut writer) = self.picture.and_then(|mid| self.rtc.writer(mid)) else {
            return Ok(());
        };
        let _ = writer.request_keyframe(None, KeyframeRequestKind::Pli);
        self.drain()
    }

    /// Sends what the peer has to send and hears what it says, until it next wants the time.
    fn drain(&mut self) -> Result<(), String> {
        loop {
            match self.rtc.poll_output().map_err(|error| error.to_string())? {
                Output::Timeout(at) => {
                    self.timeout = at;
                    return Ok(());
                }
                Output::Transmit(transmit) => {
                    let relay = self
                        .relays
                        .iter_mut()
                        .find(|relay| relay.allocation.relayed() == Some(transmit.source));
                    if let Some(relay) = relay {
                        relay.allocation.wrap(
                            transmit.destination,
                            &transmit.contents,
                            Instant::now(),
                        );
                        relay.flush();
                        continue;
                    }
                    let socket = self
                        .sockets
                        .iter()
                        .find(|(local, _)| *local == transmit.source);
                    if let Some((_, socket)) = socket {
                        let _ = socket.send_to(&transmit.contents, transmit.destination);
                    }
                }
                Output::Event(event) => self.event(event),
            }
        }
    }

    fn event(&mut self, event: Event) {
        match event {
            Event::Connected => {
                self.connecting_since = None;
                self.set_state(MediaState::Connected);
            }
            Event::IceConnectionStateChange(IceConnectionState::Disconnected) => {
                if self.state == MediaState::Connected {
                    self.set_state(MediaState::Interrupted);
                }
            }
            Event::IceConnectionStateChange(
                IceConnectionState::Connected | IceConnectionState::Completed,
            ) => {
                if self.state == MediaState::Interrupted {
                    self.set_state(MediaState::Connected);
                }
            }
            Event::MediaAdded(added) => match added.kind {
                MediaKind::Audio => self.sound = Some(added.mid),
                MediaKind::Video => self.picture = Some(added.mid),
            },
            Event::MediaData(data) => {
                let kind = if Some(data.mid) == self.sound {
                    Kind::Sound
                } else if Some(data.mid) == self.picture {
                    Kind::Picture
                } else {
                    return;
                };
                self.tell_app(Media::Frame {
                    frame: Frame {
                        kind,
                        time: Duration::from_micros(data.time.as_micros()),
                        data: data.data,
                    },
                    whole: data.contiguous,
                });
            }
            Event::EgressBitrateEstimate(
                BweKind::Twcc { estimate, .. } | BweKind::Remb { estimate, .. },
            ) => {
                self.estimate = estimate.as_u64();
                self.tell_app(Media::Rate(self.estimate.min(self.allowed)));
            }
            Event::KeyframeRequest(_) => self.tell_app(Media::KeyframeWanted),
            _ => {}
        }
    }
}

/// The payload type to send `kind` with: Opus, or H.264 in packetization mode 1, constrained baseline first.
fn payload_type<'a>(
    params: impl Iterator<Item = &'a str0m::format::PayloadParams>,
    kind: Kind,
) -> Option<Pt> {
    let mut best: Option<(u8, Pt)> = None;
    for params in params {
        let spec = params.spec();
        let rank = match (kind, spec.codec) {
            (Kind::Sound, Codec::Opus) => 2,
            (Kind::Picture, Codec::H264) if spec.format.packetization_mode == Some(1) => {
                if spec
                    .format
                    .profile_level_id
                    .is_some_and(|id| id >> 8 == CONSTRAINED_BASELINE >> 8)
                {
                    2
                } else {
                    1
                }
            }
            _ => continue,
        };
        if best.is_none_or(|(best, _)| rank > best) {
            best = Some((rank, params.pt()));
        }
    }
    best.map(|(_, pt)| pt)
}

/// `sdp` asking the other side for at most `bits` a second in its pictures, where that is less than every call may send.
fn with_picture_limit(sdp: &str, bits: u64) -> String {
    let mut limited = String::with_capacity(sdp.len() + 16);
    let mut picture = false;
    for line in sdp.split_inclusive('\n') {
        limited.push_str(line);
        if line.starts_with("m=") {
            picture = line.starts_with("m=video");
        } else if picture && line.starts_with("c=") && bits < MOST_RATE {
            limited.push_str(&format!("b=AS:{}\r\n", bits / 1_000));
        }
    }
    limited
}

/// The most bits a second `sdp` asks for in pictures.
fn picture_limit(sdp: &str) -> Option<u64> {
    sdp.lines()
        .skip_while(|line| !line.starts_with("m=video"))
        .skip(1)
        .take_while(|line| !line.starts_with("m="))
        .find_map(|line| line.strip_prefix("b=AS:"))
        .and_then(|kilobits| kilobits.trim().parse::<u64>().ok())
        .map(|kilobits| kilobits.saturating_mul(1_000))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_asks_for_fewer_bits_in_pictures_alone() {
        let sdp = "v=0\r\nm=audio 9 X 111\r\nc=IN IP4 0.0.0.0\r\na=mid:0\r\nm=video 9 X 96\r\nc=IN IP4 0.0.0.0\r\na=mid:1\r\n";
        assert_eq!(with_picture_limit(sdp, MOST_RATE), sdp);
        assert_eq!(picture_limit(sdp), None);
        let limited = with_picture_limit(sdp, 500_000);
        assert_eq!(limited.matches("b=AS:500\r\n").count(), 1);
        assert_eq!(picture_limit(&limited), Some(500_000));
    }

    /// A STUN server on loopback that answers the sockets in `answers` with the address given for each, and ignores the rest.
    fn server(answers: Vec<(SocketAddr, SocketAddr)>) -> (String, Arc<AtomicBool>) {
        let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(50)))
            .unwrap();
        let address = socket.local_addr().unwrap().to_string();
        let stop = Arc::new(AtomicBool::new(false));
        let stopping = stop.clone();
        std::thread::spawn(move || {
            let mut buffer = [0; 512];
            while !stopping.load(Ordering::Relaxed) {
                let Ok((size, from)) = socket.recv_from(&mut buffer) else {
                    continue;
                };
                let Some((_, mapped)) = answers.iter().find(|(asker, _)| *asker == from) else {
                    continue;
                };
                if size >= 20 {
                    let transaction: [u8; 12] = buffer[8..20].try_into().unwrap();
                    let _ = socket.send_to(&response(&transaction, *mapped), from);
                }
            }
        });
        (address, stop)
    }

    /// A Binding success response with an IPv4 XOR-MAPPED-ADDRESS.
    fn response(transaction: &[u8; 12], mapped: SocketAddr) -> Vec<u8> {
        let SocketAddr::V4(mapped) = mapped else {
            panic!("IPv4 only");
        };
        let cookie: u32 = 0x2112_a442;
        let mut packet = vec![0x01, 0x01, 0x00, 0x0c];
        packet.extend(cookie.to_be_bytes());
        packet.extend(transaction);
        packet.extend([0x00, 0x20, 0x00, 0x08, 0x00, 0x01]);
        packet.extend((mapped.port() ^ 0x2112).to_be_bytes());
        packet.extend((u32::from(*mapped.ip()) ^ cookie).to_be_bytes());
        packet
    }

    /// Loopback sockets read into one channel, as the peer reads its own.
    fn sockets(count: usize) -> (Vec<(SocketAddr, UdpSocket)>, Receiver<ToPeer>, Stopping) {
        let (input, inputs) = mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let mut sockets = Vec::new();
        for _ in 0..count {
            let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
            let local = socket.local_addr().unwrap();
            let (reading, input, stop) = (socket.try_clone().unwrap(), input.clone(), stop.clone());
            std::thread::spawn(move || read(&reading, local, &input, &stop));
            sockets.push((local, socket));
        }
        (sockets, inputs, Stopping(stop))
    }

    /// The next description a peer says, or the next media state.
    fn heard(said: &Receiver<(CallId, PeerSaid)>, wanted: impl Fn(&PeerSaid) -> bool) -> PeerSaid {
        let until = Instant::now() + Duration::from_secs(15);
        loop {
            let wait = until.saturating_duration_since(Instant::now());
            let (_, heard) = said
                .recv_timeout(wait)
                .expect("the peer said nothing in time");
            if wanted(&heard) {
                return heard;
            }
        }
    }

    /// Calls from a peer that offers only `relay`, one of the stand-in's, to a peer that offers its own addresses, giving the offer.
    fn call_through(relay: Relay, routing: Routing, relay_authority: Option<Vec<u8>>) -> String {
        let call = CallId(7);
        let description = |said: &PeerSaid| matches!(said, PeerSaid::Description(_));
        let connected = |said: &PeerSaid| *said == PeerSaid::Media(MediaState::Connected);
        let (said, offering) = mpsc::channel();
        let relayed_only = Routes {
            stun: Vec::new(),
            relays: vec![relay],
            routing,
            relay_authority,
            most: Arc::new(AtomicU64::new(MOST_RATE)),
        };
        let offerer = Peer::start(call, None, relayed_only, said, None).unwrap();
        let PeerSaid::Description(offer) = heard(&offering, description) else {
            unreachable!()
        };
        assert!(offer.contains(" typ relay"), "{offer}");
        assert!(!offer.contains(" typ host"), "{offer}");
        let (said, answering) = mpsc::channel();
        let direct = Routes {
            stun: Vec::new(),
            relays: Vec::new(),
            routing: Routing::Every,
            relay_authority: None,
            most: Arc::new(AtomicU64::new(MOST_RATE)),
        };
        let answerer = Peer::start(call, Some(offer.clone()), direct, said, None).unwrap();
        let PeerSaid::Description(answer) = heard(&answering, description) else {
            unreachable!()
        };
        offerer.input.send(ToPeer::Answer(answer)).unwrap();
        heard(&offering, connected);
        heard(&answering, connected);
        offerer.stop_and_wait();
        answerer.stop_and_wait();
        offer
    }

    /// An address of this computer's own outside loopback, which relayed candidates need.
    fn outside_address() -> Option<IpAddr> {
        let found = addresses()
            .into_iter()
            .find(|ip| ip.is_ipv4() && !ip.is_loopback());
        if found.is_none() {
            eprintln!("no address outside this computer to relay on");
        }
        found
    }

    #[test]
    fn a_call_connects_through_the_relay_alone() {
        let Some(ip) = outside_address() else {
            return;
        };
        let stand_in = turn::stand_in::StandIn::start(ip);
        call_through(stand_in.relay.clone(), Routing::Relayed, None);
        assert!(stand_in.relayed() > 0);
    }

    #[test]
    fn a_call_connects_through_a_relay_over_tls_alone() {
        let Some(ip) = outside_address() else {
            return;
        };
        let (stand_in, authority) = turn::stand_in::StandIn::start_tls(ip);
        let udp = turn::stand_in::StandIn::start(ip);
        // The relay over UDP is left out, so only TLS carries the call.
        let mut relay = stand_in.relay.clone();
        relay.urls.extend(udp.relay.urls.clone());
        call_through(relay, Routing::RelayedOverTls, Some(authority));
        assert!(stand_in.relayed() > 0);
        assert_eq!(udp.relayed(), 0);
    }

    #[test]
    fn gathering_ends_once_each_socket_is_answered() {
        let (sockets, inputs, _stopping) = sockets(1);
        let mapped: SocketAddr = "203.0.113.7:4000".parse().unwrap();
        let (answering, stop_answering) = server(vec![(sockets[0].0, mapped)]);
        let (silent, stop_silent) = server(Vec::new());
        let began = Instant::now();
        let found = gather(&sockets, &[silent, answering], &mut [], &inputs).unwrap();
        assert_eq!(found, vec![(mapped, sockets[0].0)]);
        assert!(
            began.elapsed() < Duration::from_millis(100),
            "{:?}",
            began.elapsed()
        );
        stop_answering.store(true, Ordering::Relaxed);
        stop_silent.store(true, Ordering::Relaxed);
    }

    #[test]
    fn an_address_outside_any_nat_ends_gathering_without_a_candidate() {
        let (sockets, inputs, _stopping) = sockets(1);
        let (server, stop) = server(vec![(sockets[0].0, sockets[0].0)]);
        let began = Instant::now();
        let found = gather(&sockets, &[server], &mut [], &inputs).unwrap();
        assert!(found.is_empty());
        assert!(
            began.elapsed() < Duration::from_millis(100),
            "{:?}",
            began.elapsed()
        );
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn a_socket_never_answered_holds_gathering_only_briefly() {
        let (sockets, inputs, _stopping) = sockets(2);
        let mapped: SocketAddr = "203.0.113.7:4000".parse().unwrap();
        let (server, stop) = server(vec![(sockets[0].0, mapped)]);
        let began = Instant::now();
        let found = gather(&sockets, &[server], &mut [], &inputs).unwrap();
        let took = began.elapsed();
        assert_eq!(found, vec![(mapped, sockets[0].0)]);
        assert!(took >= GATHER_GRACE && took < GATHER_GRACE * 2, "{took:?}");
        stop.store(true, Ordering::Relaxed);
    }

    #[test]
    fn with_no_answer_gathering_gives_up_after_its_wait() {
        let (sockets, inputs, _stopping) = sockets(1);
        let (server, stop) = server(Vec::new());
        let began = Instant::now();
        assert_eq!(
            gather(&sockets, &[server], &mut [], &inputs),
            Some(Vec::new())
        );
        let took = began.elapsed();
        assert!(
            took >= GATHER_WAIT && took < GATHER_WAIT + Duration::from_millis(200),
            "{took:?}"
        );
        stop.store(true, Ordering::Relaxed);
    }
}
