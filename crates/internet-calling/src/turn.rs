//! Just enough TURN (RFC 8656) over UDP, TCP or TLS to relay a call: an allocation on the call's TURN server, permissions for the other side's addresses, kept alive while the call lasts, and the call's datagrams wrapped in Send indications and unwrapped from Data indications. It does no I/O itself: it takes what the server sends and queues what to send it.

use std::net::{IpAddr, SocketAddr, ToSocketAddrs};
use std::time::{Duration, Instant};

use aws_lc_rs::hmac;
use call_mailbox::Relay;

use crate::stun;

const MAGIC_COOKIE: u32 = 0x2112_A442;
const HEADER: usize = 20;

/// The methods used, and the classes a message type adds to its method.
const ALLOCATE: u16 = 0x0003;
const REFRESH: u16 = 0x0004;
const SEND: u16 = 0x0006;
const DATA: u16 = 0x0007;
const CREATE_PERMISSION: u16 = 0x0008;
const INDICATION: u16 = 0x0010;
const SUCCESS: u16 = 0x0100;
const ERROR: u16 = 0x0110;

/// The attributes used.
const USERNAME: u16 = 0x0006;
const MESSAGE_INTEGRITY: u16 = 0x0008;
const ERROR_CODE: u16 = 0x0009;
const LIFETIME: u16 = 0x000D;
const XOR_PEER_ADDRESS: u16 = 0x0012;
const DATA_VALUE: u16 = 0x0013;
const REALM: u16 = 0x0014;
const NONCE: u16 = 0x0015;
const XOR_RELAYED_ADDRESS: u16 = 0x0016;
const REQUESTED_TRANSPORT: u16 = 0x0019;

/// UDP's protocol number, as REQUESTED-TRANSPORT names it.
const UDP: u8 = 17;

/// The error codes that ask for credentials, and for them again with a new nonce.
const UNAUTHORIZED: u16 = 401;
const STALE_NONCE: u16 = 438;

/// How long an allocation lasts unless the server says otherwise, and how long a permission does.
const DEFAULT_LIFETIME: Duration = Duration::from_secs(600);
const PERMISSION_LIFETIME: Duration = Duration::from_secs(300);

/// How long before a permission ends it is asked for again.
const PERMISSION_EARLY: Duration = Duration::from_secs(60);

/// How long a request over UDP waits for its answer after each time it is sent, before it is sent again; past the last wait it is given up.
const DATAGRAM_WAITS: [Duration; 5] = [
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_millis(1_000),
    Duration::from_millis(2_000),
    Duration::from_millis(2_000),
];

/// How long a request over TCP or TLS, which never needs sending again, waits for its answer before it is given up.
const STREAM_WAITS: [Duration; 1] = [Duration::from_secs(5)];

/// The most of the other side's addresses one request asks permission for.
const PEERS_MOST: usize = 8;

/// How soon a refresh or permission the server didn't give is asked for again.
const ASK_AGAIN: Duration = Duration::from_secs(5);

/// The most times in a row the server may ask for credentials again before the allocation counts as failed.
const RESTARTS_MOST: u8 = 4;

/// How a TURN server is reached.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Transport {
    Udp,
    Tcp,
    /// TLS over TCP, as `turns:` URLs name it.
    Tls,
}

/// A TURN server to relay through, with the credentials the mailbox gave for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Server {
    pub(crate) address: SocketAddr,
    /// The name its URL gives it, which TLS checks the server's certificate against.
    pub(crate) host: String,
    pub(crate) transport: Transport,
    username: String,
    password: String,
}

/// The TURN servers among `relays` to relay through, at addresses of the family `ipv4` says: the first reached over UDP, then the first reached over TCP, with TLS on port 443 above all, as a network that blocks UDP most often still lets HTTPS through.
pub(crate) fn servers(relays: &[Relay], ipv4: bool) -> Vec<Server> {
    let mut datagram = None;
    let mut stream: Option<(u8, &Relay, Url)> = None;
    for relay in relays {
        for url in relay.urls.iter().filter_map(|url| parse(url)) {
            if url.transport == Transport::Udp {
                if datagram.is_none() {
                    datagram = Some((relay, url));
                }
                continue;
            }
            // TLS on 443 first, then TLS on another port, then plain TCP on 443, then plain TCP on another port.
            let rank = 2 * u8::from(url.transport != Transport::Tls) + u8::from(url.port != 443);
            if stream.as_ref().is_none_or(|(best, ..)| rank < *best) {
                stream = Some((rank, relay, url));
            }
        }
    }
    let stream = stream.map(|(_, relay, url)| (relay, url));
    [datagram, stream]
        .into_iter()
        .flatten()
        .filter_map(|(relay, url)| {
            let address = (url.host.as_str(), url.port)
                .to_socket_addrs()
                .ok()?
                .find(|address| address.is_ipv4() == ipv4)?;
            Some(Server {
                address,
                host: url.host,
                transport: url.transport,
                username: relay.username.clone(),
                password: relay.credential.clone(),
            })
        })
        .collect()
}

/// What a TURN URL names.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Url {
    host: String,
    port: u16,
    transport: Transport,
}

/// Reads a `turn:` or `turns:` URL (RFC 7065): a `turn:` URL that names no transport means UDP, and `turns:` means TLS over TCP.
fn parse(url: &str) -> Option<Url> {
    let (secure, rest) = match url.strip_prefix("turns:") {
        Some(rest) => (true, rest),
        None => (false, url.strip_prefix("turn:")?),
    };
    let (place, query) = rest.split_once('?').unwrap_or((rest, ""));
    let named = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(name, _)| *name == "transport")
        .map(|(_, transport)| transport.to_ascii_lowercase());
    let transport = match (secure, named.as_deref()) {
        (false, None | Some("udp")) => Transport::Udp,
        (false, Some("tcp")) => Transport::Tcp,
        (true, None | Some("tcp")) => Transport::Tls,
        _ => return None,
    };
    // A port follows the last colon, outside any IPv6 address's brackets.
    let (host, port) = match place.rsplit_once(':') {
        Some((host, port))
            if !port.contains(']') && (!host.contains(':') || host.ends_with(']')) =>
        {
            (host, Some(port.parse().ok()?))
        }
        _ => (place, None),
    };
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    if host.is_empty() {
        return None;
    }
    Some(Url {
        host: host.to_owned(),
        port: port.unwrap_or(if secure { 5349 } else { 3478 }),
        transport,
    })
}

/// How long the first message read from a TCP or TLS connection to a TURN server is: a STUN message, or ChannelData padded to four bytes; nothing until all of it has come.
pub(crate) fn frame_length(stream: &[u8]) -> Result<Option<usize>, &'static str> {
    let not_turn = "the relay's server sent something other than STUN";
    let Some(head) = stream.get(..4) else {
        return Ok(None);
    };
    let length = usize::from(u16::from_be_bytes([head[2], head[3]]));
    let whole = match head[0] {
        // A STUN message, once its magic cookie has come.
        0x00..=0x3F => {
            let Some(cookie) = stream.get(4..8) else {
                return Ok(None);
            };
            if cookie != MAGIC_COOKIE.to_be_bytes() || length % 4 != 0 {
                return Err(not_turn);
            }
            HEADER + length
        }
        // ChannelData, whose channel numbers run from 0x4000 to 0x4FFF.
        0x40..=0x4F => 4 + length.next_multiple_of(4),
        _ => return Err(not_turn),
    };
    Ok((stream.len() >= whole).then_some(whole))
}

/// How an allocation stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Allocating,
    Allocated,
    Failed,
}

/// What a request in flight asked.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Asked {
    Allocate,
    Refresh(u32),
    Permission(Vec<IpAddr>),
}

/// A request sent and not yet answered.
struct Pending {
    transaction: [u8; 12],
    asked: Asked,
    packet: Vec<u8>,
    sent: Instant,
    resent: usize,
}

/// A permission for one of the other side's addresses.
struct Permission {
    ip: IpAddr,
    /// When it ends, once the server grants it.
    until: Option<Instant>,
}

/// What a datagram from the server held for the call.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Relayed {
    /// A datagram the other side sent to the relayed address, from `from`.
    Data { from: SocketAddr, data: Vec<u8> },
    /// Nothing for the call: an answer to a request, or something unknown.
    Nothing,
}

/// An allocation on a TURN server.
pub(crate) struct Allocation {
    server: Server,
    state: State,
    realm: Option<Vec<u8>>,
    nonce: Option<Vec<u8>>,
    /// The long-term credential's key, once the server named its realm.
    key: Option<[u8; 16]>,
    relayed: Option<SocketAddr>,
    refresh_at: Option<Instant>,
    /// How many times in a row the server asked for credentials again.
    restarts: u8,
    pending: Vec<Pending>,
    permissions: Vec<Permission>,
    outgoing: Vec<Vec<u8>>,
}

impl Allocation {
    /// Starts allocating on `server`, queuing the first request.
    pub(crate) fn new(server: Server, now: Instant) -> Allocation {
        let mut allocation = Allocation {
            server,
            state: State::Allocating,
            realm: None,
            nonce: None,
            key: None,
            relayed: None,
            refresh_at: None,
            restarts: 0,
            pending: Vec::new(),
            permissions: Vec::new(),
            outgoing: Vec::new(),
        };
        allocation.ask(Asked::Allocate, now);
        allocation
    }

    pub(crate) fn server(&self) -> SocketAddr {
        self.server.address
    }

    /// The address the server relays from, once allocated.
    pub(crate) fn relayed(&self) -> Option<SocketAddr> {
        self.relayed.filter(|_| self.state == State::Allocated)
    }

    /// Whether allocating is over, either way.
    pub(crate) fn settled(&self) -> bool {
        self.state != State::Allocating
    }

    /// What to send the server now.
    pub(crate) fn outgoing(&mut self) -> Vec<Vec<u8>> {
        std::mem::take(&mut self.outgoing)
    }

    /// Takes a datagram from the server.
    pub(crate) fn take(&mut self, packet: &[u8], now: Instant) -> Relayed {
        let Some(message) = Message::parse(packet) else {
            return Relayed::Nothing;
        };
        if message.kind == DATA | INDICATION {
            if self.relayed().is_none() {
                return Relayed::Nothing;
            }
            let from = message
                .attribute(XOR_PEER_ADDRESS)
                .and_then(|value| stun::address(value, Some(&message.transaction)));
            return match (from, message.attribute(DATA_VALUE)) {
                (Some(from), Some(data)) => Relayed::Data {
                    from,
                    data: data.to_vec(),
                },
                _ => Relayed::Nothing,
            };
        }
        let Some(at) = self
            .pending
            .iter()
            .position(|pending| pending.transaction == message.transaction)
        else {
            return Relayed::Nothing;
        };
        // An answer that says it is signed must be signed with this side's key.
        if message.integrity.is_some() && !self.key.is_some_and(|key| message.signed_with(&key)) {
            return Relayed::Nothing;
        }
        let asked = self.pending.remove(at).asked;
        let class = message.kind & ERROR;
        if class == SUCCESS {
            self.succeeded(asked, &message, now);
        } else if class == ERROR {
            self.refused(asked, &message, now);
        }
        Relayed::Nothing
    }

    fn succeeded(&mut self, asked: Asked, message: &Message, now: Instant) {
        self.restarts = 0;
        let lifetime = message
            .attribute(LIFETIME)
            .and_then(|value| <[u8; 4]>::try_from(value).ok())
            .map(|value| Duration::from_secs(u64::from(u32::from_be_bytes(value))));
        match asked {
            Asked::Allocate => {
                let relayed = message
                    .attribute(XOR_RELAYED_ADDRESS)
                    .and_then(|value| stun::address(value, Some(&message.transaction)));
                let Some(relayed) = relayed else {
                    self.state = State::Failed;
                    return;
                };
                self.relayed = Some(relayed);
                self.state = State::Allocated;
                self.refresh_at = Some(now + lifetime.unwrap_or(DEFAULT_LIFETIME) / 2);
                // The other side's addresses asked for before the allocation was made.
                let ips: Vec<IpAddr> = self
                    .permissions
                    .iter()
                    .map(|permission| permission.ip)
                    .collect();
                for ips in ips.chunks(PEERS_MOST) {
                    self.ask(Asked::Permission(ips.to_vec()), now);
                }
            }
            Asked::Refresh(_) => {
                self.refresh_at = Some(now + lifetime.unwrap_or(DEFAULT_LIFETIME) / 2);
            }
            Asked::Permission(ips) => {
                for permission in &mut self.permissions {
                    if ips.contains(&permission.ip) {
                        permission.until = Some(now + PERMISSION_LIFETIME);
                    }
                }
            }
        }
    }

    fn refused(&mut self, asked: Asked, message: &Message, now: Instant) {
        let code = message.attribute(ERROR_CODE).and_then(|value| {
            let class = u16::from(*value.get(2)? & 0x07);
            let number = u16::from(*value.get(3)?);
            Some(class * 100 + number)
        });
        let nonce = message.attribute(NONCE).map(<[u8]>::to_vec);
        let first_ask = code == Some(UNAUTHORIZED) && self.key.is_none();
        if (first_ask || code == Some(STALE_NONCE))
            && nonce.is_some()
            && self.restarts < RESTARTS_MOST
        {
            if let Some(realm) = message.attribute(REALM) {
                self.realm = Some(realm.to_vec());
            }
            self.nonce = nonce;
            if let Some(realm) = &self.realm {
                self.key = Some(long_term_key(&self.server, realm));
                self.restarts += 1;
                self.ask(asked, now);
                return;
            }
        }
        self.not_given(asked, now);
    }

    /// The server refused a request, or never answered it.
    fn not_given(&mut self, asked: Asked, now: Instant) {
        match asked {
            Asked::Allocate => self.state = State::Failed,
            // Asked again a little later, while the allocation lasts.
            Asked::Refresh(lifetime) if lifetime > 0 => self.refresh_at = Some(now + ASK_AGAIN),
            Asked::Refresh(_) => {}
            Asked::Permission(ips) => {
                for permission in &mut self.permissions {
                    if ips.contains(&permission.ip) {
                        permission.until = Some(now + PERMISSION_EARLY + ASK_AGAIN);
                    }
                }
            }
        }
    }

    /// Wraps a datagram for `to` in a Send indication, asking permission for its address first where none was asked.
    pub(crate) fn wrap(&mut self, to: SocketAddr, data: &[u8], now: Instant) {
        if self.state == State::Failed {
            return;
        }
        if !self
            .permissions
            .iter()
            .any(|permission| permission.ip == to.ip())
        {
            self.permissions.push(Permission {
                ip: to.ip(),
                until: None,
            });
            if self.state == State::Allocated {
                self.ask(Asked::Permission(vec![to.ip()]), now);
            }
        }
        if self.state != State::Allocated {
            return;
        }
        let transaction = random_transaction();
        let mut writer = Writer::new(SEND | INDICATION, &transaction);
        writer.address(XOR_PEER_ADDRESS, to);
        writer.attribute(DATA_VALUE, data);
        self.outgoing.push(writer.finish(None));
    }

    /// Sends again what went unanswered, and keeps the allocation and its permissions alive.
    pub(crate) fn tick(&mut self, now: Instant) {
        let waits: &[Duration] = match self.server.transport {
            Transport::Udp => &DATAGRAM_WAITS,
            Transport::Tcp | Transport::Tls => &STREAM_WAITS,
        };
        let mut given_up = Vec::new();
        for pending in &mut self.pending {
            let wait = waits[pending.resent.min(waits.len() - 1)];
            if now.saturating_duration_since(pending.sent) < wait {
                continue;
            }
            if pending.resent + 1 >= waits.len() {
                given_up.push(pending.transaction);
                continue;
            }
            pending.sent = now;
            pending.resent += 1;
            self.outgoing.push(pending.packet.clone());
        }
        for transaction in given_up {
            if let Some(at) = self
                .pending
                .iter()
                .position(|pending| pending.transaction == transaction)
            {
                let asked = self.pending.remove(at).asked;
                self.not_given(asked, now);
            }
        }
        if self.state != State::Allocated {
            return;
        }
        let refreshing = self
            .pending
            .iter()
            .any(|pending| matches!(pending.asked, Asked::Refresh(_)));
        let permitting = self
            .pending
            .iter()
            .any(|pending| matches!(pending.asked, Asked::Permission(_)));
        if self.refresh_at.is_some_and(|at| now >= at) && !refreshing {
            self.refresh_at = None;
            let lifetime = u32::try_from(DEFAULT_LIFETIME.as_secs()).unwrap_or(600);
            self.ask(Asked::Refresh(lifetime), now);
        }
        let ending: Vec<IpAddr> = self
            .permissions
            .iter()
            .filter(|permission| {
                permission
                    .until
                    .is_some_and(|until| now + PERMISSION_EARLY >= until)
            })
            .map(|permission| permission.ip)
            .collect();
        if !ending.is_empty() && !permitting {
            for ip in &ending {
                if let Some(permission) = self
                    .permissions
                    .iter_mut()
                    .find(|permission| permission.ip == *ip)
                {
                    permission.until = None;
                }
            }
            for ips in ending.chunks(PEERS_MOST) {
                self.ask(Asked::Permission(ips.to_vec()), now);
            }
        }
    }

    /// Lets the allocation go, as the call ends.
    pub(crate) fn release(&mut self, now: Instant) {
        if self.state == State::Allocated {
            self.ask(Asked::Refresh(0), now);
            self.state = State::Failed;
        }
    }

    /// Queues a request, signed once the server has named its realm.
    fn ask(&mut self, asked: Asked, now: Instant) {
        let transaction = random_transaction();
        let kind = match asked {
            Asked::Allocate => ALLOCATE,
            Asked::Refresh(_) => REFRESH,
            Asked::Permission(_) => CREATE_PERMISSION,
        };
        let mut writer = Writer::new(kind, &transaction);
        match &asked {
            Asked::Allocate => writer.attribute(REQUESTED_TRANSPORT, &[UDP, 0, 0, 0]),
            Asked::Refresh(lifetime) => writer.attribute(LIFETIME, &lifetime.to_be_bytes()),
            Asked::Permission(ips) => {
                for ip in ips {
                    writer.address(XOR_PEER_ADDRESS, SocketAddr::new(*ip, 0));
                }
            }
        }
        if let (Some(realm), Some(nonce)) = (&self.realm, &self.nonce) {
            writer.attribute(USERNAME, self.server.username.as_bytes());
            writer.attribute(REALM, realm);
            writer.attribute(NONCE, nonce);
        }
        let packet = writer.finish(self.key.as_ref());
        self.outgoing.push(packet.clone());
        self.pending.push(Pending {
            transaction,
            asked,
            packet,
            sent: now,
            resent: 0,
        });
    }
}

/// The long-term credential's key: MD5 of the username, realm and password.
fn long_term_key(server: &Server, realm: &[u8]) -> [u8; 16] {
    let mut text = server.username.as_bytes().to_vec();
    text.push(b':');
    text.extend(realm);
    text.push(b':');
    text.extend(server.password.as_bytes());
    md5::compute(text).0
}

fn random_transaction() -> [u8; 12] {
    let mut transaction = [0; 12];
    getrandom::fill(&mut transaction).expect("the system gives random numbers");
    transaction
}

/// A STUN message being written.
struct Writer {
    bytes: Vec<u8>,
    transaction: [u8; 12],
}

impl Writer {
    fn new(kind: u16, transaction: &[u8; 12]) -> Writer {
        let mut bytes = Vec::with_capacity(128);
        bytes.extend(kind.to_be_bytes());
        bytes.extend([0, 0]);
        bytes.extend(MAGIC_COOKIE.to_be_bytes());
        bytes.extend(transaction);
        Writer {
            bytes,
            transaction: *transaction,
        }
    }

    fn attribute(&mut self, kind: u16, value: &[u8]) {
        let length = u16::try_from(value.len()).expect("an attribute fits a datagram");
        self.bytes.extend(kind.to_be_bytes());
        self.bytes.extend(length.to_be_bytes());
        self.bytes.extend(value);
        let padding = value.len().next_multiple_of(4) - value.len();
        self.bytes.extend(std::iter::repeat_n(0, padding));
    }

    /// An address, masked with the cookie and the transaction as the XOR attributes are.
    fn address(&mut self, kind: u16, address: SocketAddr) {
        let mut mask = [0; 16];
        mask[0..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
        mask[4..16].copy_from_slice(&self.transaction);
        let port = address.port() ^ (MAGIC_COOKIE >> 16) as u16;
        let mut value = vec![0];
        match address.ip() {
            IpAddr::V4(ip) => {
                value.push(0x01);
                value.extend(port.to_be_bytes());
                value.extend(ip.octets().iter().zip(mask).map(|(byte, mask)| byte ^ mask));
            }
            IpAddr::V6(ip) => {
                value.push(0x02);
                value.extend(port.to_be_bytes());
                value.extend(ip.octets().iter().zip(mask).map(|(byte, mask)| byte ^ mask));
            }
        }
        self.attribute(kind, &value);
    }

    /// The message, signed with `key` where given.
    fn finish(mut self, key: Option<&[u8; 16]>) -> Vec<u8> {
        if let Some(key) = key {
            // The length signed counts the MESSAGE-INTEGRITY attribute that follows.
            self.set_length(self.bytes.len() - HEADER + 24);
            let tag = hmac::sign(
                &hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, key),
                &self.bytes,
            );
            self.attribute(MESSAGE_INTEGRITY, tag.as_ref());
        }
        self.set_length(self.bytes.len() - HEADER);
        self.bytes
    }

    fn set_length(&mut self, length: usize) {
        let length = u16::try_from(length).expect("a message fits a datagram");
        self.bytes[2..4].copy_from_slice(&length.to_be_bytes());
    }
}

/// A STUN message as read.
struct Message<'a> {
    kind: u16,
    transaction: [u8; 12],
    attributes: Vec<(u16, &'a [u8])>,
    /// Where MESSAGE-INTEGRITY begins, and its value.
    integrity: Option<(usize, &'a [u8])>,
    packet: &'a [u8],
}

impl<'a> Message<'a> {
    fn parse(packet: &'a [u8]) -> Option<Message<'a>> {
        if packet.len() < HEADER
            || packet[0] & 0xc0 != 0
            || packet[4..8] != MAGIC_COOKIE.to_be_bytes()
        {
            return None;
        }
        let length = usize::from(u16::from_be_bytes([packet[2], packet[3]]));
        let body = packet.get(HEADER..HEADER + length)?;
        let mut attributes = Vec::new();
        let mut integrity = None;
        let mut at = 0;
        while at + 4 <= body.len() {
            let kind = u16::from_be_bytes([body[at], body[at + 1]]);
            let size = usize::from(u16::from_be_bytes([body[at + 2], body[at + 3]]));
            let value = body.get(at + 4..at + 4 + size)?;
            // What follows MESSAGE-INTEGRITY, as FINGERPRINT, isn't signed, so it isn't read either.
            if integrity.is_some() {
                break;
            }
            if kind == MESSAGE_INTEGRITY {
                integrity = Some((HEADER + at, value));
            } else {
                attributes.push((kind, value));
            }
            at += 4 + size.next_multiple_of(4);
        }
        Some(Message {
            kind: u16::from_be_bytes([packet[0], packet[1]]),
            transaction: packet[8..20].try_into().ok()?,
            attributes,
            integrity,
            packet,
        })
    }

    fn attribute(&self, kind: u16) -> Option<&'a [u8]> {
        self.attributes
            .iter()
            .find(|(found, _)| *found == kind)
            .map(|(_, value)| *value)
    }

    /// Whether MESSAGE-INTEGRITY is there and right for `key`.
    fn signed_with(&self, key: &[u8; 16]) -> bool {
        let Some((at, tag)) = self.integrity else {
            return false;
        };
        let mut signed = self.packet[..at].to_vec();
        let length = u16::try_from(at - HEADER + 24).unwrap_or(u16::MAX);
        signed[2..4].copy_from_slice(&length.to_be_bytes());
        hmac::verify(
            &hmac::Key::new(hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, key),
            &signed,
            tag,
        )
        .is_ok()
    }
}

#[cfg(test)]
pub(crate) mod stand_in;
#[cfg(test)]
mod tests;
