//! A stand-in TURN server on this computer, for tests: it signs clients in over UDP or TLS, allocates, and relays between them and their peers as RFC 8656 has it.

use std::io::{ErrorKind, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime};

use call_mailbox::Relay;
use rustls::pki_types::{PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::{ServerConfig, ServerConnection, StreamOwned};

use super::{
    ALLOCATE, CREATE_PERMISSION, DATA, DATA_VALUE, ERROR, ERROR_CODE, INDICATION, LIFETIME,
    Message, NONCE, REALM, REFRESH, SEND, SUCCESS, Server, Transport, UNAUTHORIZED, Writer,
    XOR_PEER_ADDRESS, XOR_RELAYED_ADDRESS, frame_length, long_term_key, random_transaction,
};
use crate::stun;

const REALM_NAME: &[u8] = b"stand-in";
const NONCE_VALUE: &[u8] = b"stand-in-nonce";
const USERNAME: &str = "stand-in-user";
const PASSWORD: &str = "stand-in-password";

/// How long the server waits for a client before looking at the relayed sockets again.
const LOOK: Duration = Duration::from_millis(5);

/// The server, running on a thread of its own until dropped.
pub(crate) struct StandIn {
    /// The relay a mailbox would give for it.
    pub(crate) relay: Relay,
    relayed: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl StandIn {
    /// Starts the server on `ip`, reached over UDP.
    pub(crate) fn start(ip: IpAddr) -> StandIn {
        let socket = UdpSocket::bind(SocketAddr::new(ip, 0)).unwrap();
        socket.set_read_timeout(Some(LOOK)).unwrap();
        let url = format!("turn:{}?transport=udp", socket.local_addr().unwrap());
        StandIn::run(url, move |key, relayed, stop| {
            serve_datagrams(&socket, ip, &key, &relayed, &stop);
        })
    }

    /// Starts the server on `ip`, reached over TLS, giving with it the authority to trust for its certificate.
    pub(crate) fn start_tls(ip: IpAddr) -> (StandIn, Vec<u8>) {
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        // Apple's systems refuse a certificate that lasts for years or doesn't say it's a server's.
        let mut params = rcgen::CertificateParams::new([ip.to_string()]).unwrap();
        let (now, day) = (SystemTime::now(), Duration::from_secs(86_400));
        params.not_before = (now - day).into();
        params.not_after = (now + 30 * day).into();
        params.extended_key_usages = vec![rcgen::ExtendedKeyUsagePurpose::ServerAuth];
        let signing_key = rcgen::KeyPair::generate().unwrap();
        let certificate = params.self_signed(&signing_key).unwrap().der().clone();
        let key = PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(signing_key.serialize_der()));
        let server = ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(vec![certificate.clone()], key)
            .unwrap();
        let listener = TcpListener::bind(SocketAddr::new(ip, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let url = format!("turns:{}?transport=tcp", listener.local_addr().unwrap());
        let server = Arc::new(server);
        let stand_in = StandIn::run(url, move |key, relayed, stop| {
            serve_streams(&listener, &server, ip, key, &relayed, &stop);
        });
        (stand_in, certificate.to_vec())
    }

    fn run(
        url: String,
        serve: impl FnOnce([u8; 16], Arc<AtomicUsize>, Arc<AtomicBool>) + Send + 'static,
    ) -> StandIn {
        let relay = Relay {
            urls: vec![url],
            username: USERNAME.into(),
            credential: PASSWORD.into(),
        };
        let named = Server {
            address: SocketAddr::new(IpAddr::from([0, 0, 0, 0]), 0),
            host: String::new(),
            transport: Transport::Udp,
            username: USERNAME.into(),
            password: PASSWORD.into(),
        };
        let key = long_term_key(&named, REALM_NAME);
        let (relayed, stop) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        let thread = std::thread::spawn({
            let (relayed, stop) = (relayed.clone(), stop.clone());
            move || serve(key, relayed, stop)
        });
        StandIn {
            relay,
            relayed,
            stop,
            thread: Some(thread),
        }
    }

    /// How many datagrams it relayed, either way.
    pub(crate) fn relayed(&self) -> usize {
        self.relayed.load(Ordering::Relaxed)
    }
}

impl Drop for StandIn {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// One client's allocation, once made.
#[derive(Default)]
struct Client {
    socket: Option<UdpSocket>,
    permitted: Vec<IpAddr>,
}

impl Client {
    /// Answers a message from the client, giving what goes back to it.
    fn hear(
        &mut self,
        packet: &[u8],
        ip: IpAddr,
        key: &[u8; 16],
        relayed: &AtomicUsize,
    ) -> Option<Vec<u8>> {
        let message = Message::parse(packet)?;
        if message.kind == SEND | INDICATION {
            let peer = message
                .attribute(XOR_PEER_ADDRESS)
                .and_then(|value| stun::address(value, Some(&message.transaction)));
            if let (Some(socket), Some(peer), Some(data)) =
                (&self.socket, peer, message.attribute(DATA_VALUE))
                && self.permitted.contains(&peer.ip())
            {
                let _ = socket.send_to(data, peer);
                relayed.fetch_add(1, Ordering::Relaxed);
            }
            return None;
        }
        if !message.signed_with(key) || message.attribute(NONCE) != Some(NONCE_VALUE) {
            let mut writer = Writer::new(message.kind | ERROR, &message.transaction);
            writer.attribute(
                ERROR_CODE,
                &[0, 0, (UNAUTHORIZED / 100) as u8, (UNAUTHORIZED % 100) as u8],
            );
            writer.attribute(REALM, REALM_NAME);
            writer.attribute(NONCE, NONCE_VALUE);
            return Some(writer.finish(None));
        }
        let mut writer = Writer::new(message.kind | SUCCESS, &message.transaction);
        match message.kind {
            ALLOCATE => {
                let socket = UdpSocket::bind(SocketAddr::new(ip, 0)).unwrap();
                socket.set_nonblocking(true).unwrap();
                writer.address(XOR_RELAYED_ADDRESS, socket.local_addr().unwrap());
                writer.attribute(LIFETIME, &600u32.to_be_bytes());
                self.socket = Some(socket);
            }
            REFRESH => writer.attribute(LIFETIME, &600u32.to_be_bytes()),
            CREATE_PERMISSION => {
                for (kind, value) in &message.attributes {
                    if *kind == XOR_PEER_ADDRESS
                        && let Some(peer) = stun::address(value, Some(&message.transaction))
                    {
                        self.permitted.push(peer.ip());
                    }
                }
            }
            _ => return None,
        }
        Some(writer.finish(Some(key)))
    }

    /// What the client's peers sent to its relayed address, as Data indications for it.
    fn peers_sent(&self, relayed: &AtomicUsize) -> Vec<Vec<u8>> {
        let mut indications = Vec::new();
        let Some(socket) = &self.socket else {
            return indications;
        };
        let mut buffer = vec![0; 2_048];
        while let Ok((size, peer)) = socket.recv_from(&mut buffer) {
            if !self.permitted.contains(&peer.ip()) {
                continue;
            }
            let mut writer = Writer::new(DATA | INDICATION, &random_transaction());
            writer.address(XOR_PEER_ADDRESS, peer);
            writer.attribute(DATA_VALUE, &buffer[..size]);
            indications.push(writer.finish(None));
            relayed.fetch_add(1, Ordering::Relaxed);
        }
        indications
    }
}

fn serve_datagrams(
    socket: &UdpSocket,
    ip: IpAddr,
    key: &[u8; 16],
    relayed: &AtomicUsize,
    stop: &AtomicBool,
) {
    let mut clients: Vec<(SocketAddr, Client)> = Vec::new();
    let mut buffer = vec![0; 2_048];
    while !stop.load(Ordering::Relaxed) {
        if let Ok((size, from)) = socket.recv_from(&mut buffer) {
            let at = match clients.iter().position(|(client, _)| *client == from) {
                Some(at) => at,
                None => {
                    clients.push((from, Client::default()));
                    clients.len() - 1
                }
            };
            if let Some(answer) = clients[at].1.hear(&buffer[..size], ip, key, relayed) {
                let _ = socket.send_to(&answer, from);
            }
        }
        for (client, state) in &clients {
            for indication in state.peers_sent(relayed) {
                let _ = socket.send_to(&indication, client);
            }
        }
    }
}

fn serve_streams(
    listener: &TcpListener,
    config: &Arc<ServerConfig>,
    ip: IpAddr,
    key: [u8; 16],
    relayed: &Arc<AtomicUsize>,
    stop: &Arc<AtomicBool>,
) {
    let mut connections = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        match listener.accept() {
            Ok((stream, _)) => {
                let (config, relayed, stop) = (config.clone(), relayed.clone(), stop.clone());
                connections.push(std::thread::spawn(move || {
                    serve_stream(stream, config, ip, &key, &relayed, &stop);
                }));
            }
            Err(_) => std::thread::sleep(LOOK),
        }
    }
    for connection in connections {
        let _ = connection.join();
    }
}

fn serve_stream(
    stream: TcpStream,
    config: Arc<ServerConfig>,
    ip: IpAddr,
    key: &[u8; 16],
    relayed: &AtomicUsize,
    stop: &AtomicBool,
) {
    // Some systems hand an accepted connection the listener's own nonblocking.
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(LOOK)).unwrap();
    let mut tls = StreamOwned::new(ServerConnection::new(config).unwrap(), stream);
    let mut client = Client::default();
    let (mut buffer, mut read) = (vec![0; 4_096], Vec::new());
    while !stop.load(Ordering::Relaxed) {
        match tls.read(&mut buffer) {
            Ok(0) => return,
            Ok(size) => read.extend_from_slice(&buffer[..size]),
            Err(error) if matches!(error.kind(), ErrorKind::WouldBlock | ErrorKind::TimedOut) => {}
            Err(_) => return,
        }
        while let Ok(Some(length)) = frame_length(&read) {
            let packet: Vec<u8> = read.drain(..length).collect();
            if let Some(answer) = client.hear(&packet, ip, key, relayed)
                && tls.write_all(&answer).is_err()
            {
                return;
            }
        }
        for indication in client.peers_sent(relayed) {
            if tls.write_all(&indication).is_err() {
                return;
            }
        }
    }
}
