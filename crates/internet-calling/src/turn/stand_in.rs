//! A stand-in TURN server on this computer, for tests: it signs clients in, allocates, and relays between them and their peers as RFC 8656 has it.

use std::net::{IpAddr, SocketAddr, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::JoinHandle;
use std::time::Duration;

use call_mailbox::Relay;

use super::{
    ALLOCATE, CREATE_PERMISSION, DATA, DATA_VALUE, ERROR, ERROR_CODE, INDICATION, LIFETIME,
    Message, NONCE, REALM, REFRESH, SEND, SUCCESS, Server, UNAUTHORIZED, Writer, XOR_PEER_ADDRESS,
    XOR_RELAYED_ADDRESS, long_term_key, random_transaction,
};
use crate::stun;

const REALM_NAME: &[u8] = b"stand-in";
const NONCE_VALUE: &[u8] = b"stand-in-nonce";

/// One client's allocation.
struct Allocated {
    client: SocketAddr,
    socket: UdpSocket,
    permitted: Vec<IpAddr>,
}

/// The server, running on a thread of its own until dropped.
pub(crate) struct StandIn {
    /// The relay a mailbox would give for it.
    pub(crate) relay: Relay,
    relayed: Arc<AtomicUsize>,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl StandIn {
    /// Starts the server on `ip`.
    pub(crate) fn start(ip: IpAddr) -> StandIn {
        let socket = UdpSocket::bind(SocketAddr::new(ip, 0)).unwrap();
        socket
            .set_read_timeout(Some(Duration::from_millis(5)))
            .unwrap();
        let address = socket.local_addr().unwrap();
        let relay = Relay {
            urls: vec![format!("turn:{address}?transport=udp")],
            username: "stand-in-user".into(),
            credential: "stand-in-password".into(),
        };
        let key = long_term_key(
            &Server {
                address,
                username: relay.username.clone(),
                password: relay.credential.clone(),
            },
            REALM_NAME,
        );
        let (relayed, stop) = (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(AtomicBool::new(false)),
        );
        let thread = std::thread::spawn({
            let (relayed, stop) = (relayed.clone(), stop.clone());
            move || serve(&socket, ip, &key, &relayed, &stop)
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

fn serve(socket: &UdpSocket, ip: IpAddr, key: &[u8; 16], relayed: &AtomicUsize, stop: &AtomicBool) {
    let mut allocations: Vec<Allocated> = Vec::new();
    let mut buffer = vec![0; 2_048];
    while !stop.load(Ordering::Relaxed) {
        if let Ok((size, client)) = socket.recv_from(&mut buffer) {
            let Some(message) = Message::parse(&buffer[..size]) else {
                continue;
            };
            let allocation = allocations
                .iter_mut()
                .find(|allocation| allocation.client == client);
            if message.kind == SEND | INDICATION {
                let peer = message
                    .attribute(XOR_PEER_ADDRESS)
                    .and_then(|value| stun::address(value, Some(&message.transaction)));
                if let (Some(allocation), Some(peer), Some(data)) =
                    (allocation, peer, message.attribute(DATA_VALUE))
                    && allocation.permitted.contains(&peer.ip())
                {
                    let _ = allocation.socket.send_to(data, peer);
                    relayed.fetch_add(1, Ordering::Relaxed);
                }
                continue;
            }
            let answer = if !message.signed_with(key)
                || message.attribute(NONCE) != Some(NONCE_VALUE)
            {
                let mut writer = Writer::new(message.kind | ERROR, &message.transaction);
                writer.attribute(
                    ERROR_CODE,
                    &[0, 0, (UNAUTHORIZED / 100) as u8, (UNAUTHORIZED % 100) as u8],
                );
                writer.attribute(REALM, REALM_NAME);
                writer.attribute(NONCE, NONCE_VALUE);
                writer.finish(None)
            } else {
                let mut writer = Writer::new(message.kind | SUCCESS, &message.transaction);
                match message.kind {
                    ALLOCATE => {
                        let relayed_socket = UdpSocket::bind(SocketAddr::new(ip, 0)).unwrap();
                        relayed_socket.set_nonblocking(true).unwrap();
                        writer.address(XOR_RELAYED_ADDRESS, relayed_socket.local_addr().unwrap());
                        writer.attribute(LIFETIME, &600u32.to_be_bytes());
                        allocations.push(Allocated {
                            client,
                            socket: relayed_socket,
                            permitted: Vec::new(),
                        });
                    }
                    REFRESH => writer.attribute(LIFETIME, &600u32.to_be_bytes()),
                    CREATE_PERMISSION => {
                        if let Some(allocation) = allocation {
                            for (kind, value) in &message.attributes {
                                if *kind == XOR_PEER_ADDRESS
                                    && let Some(peer) =
                                        stun::address(value, Some(&message.transaction))
                                {
                                    allocation.permitted.push(peer.ip());
                                }
                            }
                        }
                    }
                    _ => continue,
                }
                writer.finish(Some(key))
            };
            let _ = socket.send_to(&answer, client);
        }
        for allocation in &allocations {
            while let Ok((size, peer)) = allocation.socket.recv_from(&mut buffer) {
                if !allocation.permitted.contains(&peer.ip()) {
                    continue;
                }
                let mut writer = Writer::new(DATA | INDICATION, &random_transaction());
                writer.address(XOR_PEER_ADDRESS, peer);
                writer.attribute(DATA_VALUE, &buffer[..size]);
                let _ = socket.send_to(&writer.finish(None), allocation.client);
                relayed.fetch_add(1, Ordering::Relaxed);
            }
        }
    }
}
