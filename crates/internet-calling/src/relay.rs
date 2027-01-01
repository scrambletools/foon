//! A call's relays: an allocation on each of its TURN servers, reached over UDP or over a TCP connection, plain or TLS, each read on a thread of its own.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use scramble_tls::Trust;

use crate::peer::{DATAGRAM_MOST, READ_WAIT, ToPeer};
use crate::turn::{self, Transport};

/// How long connecting to a relay's server over TCP may take, TLS's handshake included.
const CONNECT_WAIT: Duration = Duration::from_secs(3);

/// How long writing to a relay's server may stall before its connection counts as lost.
const WRITE_WAIT: Duration = Duration::from_secs(2);

/// One of the call's relays.
pub(crate) struct Relaying {
    pub(crate) allocation: turn::Allocation,
    /// This side's address toward the server, for the relayed candidate, which only looks at its family: over TCP, the interface's address with no port.
    pub(crate) local: SocketAddr,
    link: Link,
}

/// How a relay's packets reach its server.
enum Link {
    /// A socket of its own.
    Datagram(UdpSocket),
    /// A TCP connection that a thread of its own opens and writes to.
    Stream(Sender<Vec<u8>>),
}

impl Relaying {
    /// Starts allocating on `server` from `ip`, reading what the server sends into the peer's inputs as relay number `relay` until the peer stops; a TLS server's certificate has to come from `authority`, or from one the system trusts when there is none.
    pub(crate) fn open(
        relay: usize,
        server: turn::Server,
        ip: IpAddr,
        authority: Option<&Vec<u8>>,
        own: &Sender<ToPeer>,
        stop: &Arc<AtomicBool>,
    ) -> Result<Relaying, String> {
        let address = server.address;
        let (input, stopped) = (own.clone(), stop.clone());
        let (local, link) = match server.transport {
            Transport::Udp => {
                let socket =
                    UdpSocket::bind(SocketAddr::new(ip, 0)).map_err(|error| error.to_string())?;
                let local = socket.local_addr().map_err(|error| error.to_string())?;
                let reading = socket.try_clone().map_err(|error| error.to_string())?;
                spawn(move || read_datagrams(&reading, address, relay, &input, &stopped))?;
                (local, Link::Datagram(socket))
            }
            Transport::Tcp | Transport::Tls => {
                let tls = match server.transport {
                    Transport::Tls => Some((server.host.clone(), authority.cloned())),
                    Transport::Udp | Transport::Tcp => None,
                };
                let (packets, outgoing) = mpsc::channel();
                spawn(move || {
                    if let Err(error) = stream(address, tls, relay, &outgoing, &input, &stopped) {
                        eprintln!(
                            "internet-calling: the call's relay at {address} was lost: {error}"
                        );
                    }
                })?;
                (SocketAddr::new(ip, 0), Link::Stream(packets))
            }
        };
        Ok(Relaying {
            allocation: turn::Allocation::new(server, Instant::now()),
            local,
            link,
        })
    }

    /// Sends the server what the allocation has for it.
    pub(crate) fn flush(&mut self) {
        let packets = self.allocation.outgoing();
        match &self.link {
            Link::Datagram(socket) => {
                let server = self.allocation.server();
                for packet in packets {
                    let _ = socket.send_to(&packet, server);
                }
            }
            Link::Stream(sender) => {
                for packet in packets {
                    let _ = sender.send(packet);
                }
            }
        }
    }
}

fn spawn(work: impl FnOnce() + Send + 'static) -> Result<(), String> {
    std::thread::Builder::new()
        .name("call relay".into())
        .spawn(work)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Reads what the relay's server sends to its socket into the peer's inputs until the peer stops.
fn read_datagrams(
    socket: &UdpSocket,
    server: SocketAddr,
    relay: usize,
    input: &Sender<ToPeer>,
    stop: &AtomicBool,
) {
    let _ = socket.set_read_timeout(Some(READ_WAIT));
    let mut buffer = vec![0; DATAGRAM_MOST];
    while !stop.load(Ordering::Relaxed) {
        match socket.recv_from(&mut buffer) {
            Ok((size, from)) => {
                let data = buffer[..size].to_vec();
                if from == server && input.send(ToPeer::Relayed { relay, data }).is_err() {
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
                eprintln!("internet-calling: could not read the call's relay at {server}: {error}");
                return;
            }
        }
    }
}

/// Connects to the relay's server over TCP, through TLS where `tls` gives the server's name and the authority to trust alone, if any, then writes what `outgoing` brings until the relay is dropped, while a thread of its own reads what the server sends.
fn stream(
    address: SocketAddr,
    tls: Option<(String, Option<Vec<u8>>)>,
    relay: usize,
    outgoing: &Receiver<Vec<u8>>,
    input: &Sender<ToPeer>,
    stop: &Arc<AtomicBool>,
) -> io::Result<()> {
    let socket = TcpStream::connect_timeout(&address, CONNECT_WAIT)?;
    if stop.load(Ordering::Relaxed) {
        return Ok(());
    }
    socket.set_nodelay(true)?;
    socket.set_write_timeout(Some(WRITE_WAIT))?;
    // A socket's waits are shared by all its handles: the handshake's first, then the reader's.
    socket.set_read_timeout(Some(CONNECT_WAIT))?;
    let closing = socket.try_clone()?;
    let (input, stopped) = (input.clone(), stop.clone());
    let written = match tls {
        Some((name, authority)) => {
            let authority = authority.map(|authority| [authority]);
            let trust = authority
                .as_ref()
                .map_or(Trust::System, |authority| Trust::Only(authority));
            let connection = scramble_tls::connect(&name, socket, trust)?;
            closing.set_read_timeout(Some(READ_WAIT))?;
            let (reader, mut writer) = connection.split()?;
            spawn(move || read_stream(reader, relay, &input, &stopped))
                .map_err(io::Error::other)?;
            let written = write_stream(&mut writer, outgoing);
            let _ = writer.close();
            written
        }
        None => {
            closing.set_read_timeout(Some(READ_WAIT))?;
            let reader = socket.try_clone()?;
            spawn(move || read_stream(reader, relay, &input, &stopped))
                .map_err(io::Error::other)?;
            write_stream(&mut &socket, outgoing)
        }
    };
    let _ = closing.shutdown(Shutdown::Both);
    written
}

fn write_stream(writer: &mut impl Write, outgoing: &Receiver<Vec<u8>>) -> io::Result<()> {
    outgoing.iter().try_for_each(|packet| {
        writer.write_all(&packet)?;
        writer.flush()
    })
}

/// Reads what the relay's server sends over TCP into the peer's inputs a whole message at a time, until the server closes or the peer stops.
fn read_stream(mut reader: impl Read, relay: usize, input: &Sender<ToPeer>, stop: &AtomicBool) {
    let mut raw = vec![0; 16_384];
    let mut read = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        let size = match reader.read(&mut raw) {
            Ok(0) => return,
            Ok(size) => size,
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(error) => {
                if !stop.load(Ordering::Relaxed) {
                    eprintln!("internet-calling: could not read the call's relay: {error}");
                }
                return;
            }
        };
        read.extend_from_slice(&raw[..size]);
        loop {
            match turn::frame_length(&read) {
                Ok(Some(length)) => {
                    let data = read.drain(..length).collect();
                    if input.send(ToPeer::Relayed { relay, data }).is_err() {
                        return;
                    }
                }
                Ok(None) => break,
                Err(error) => {
                    eprintln!("internet-calling: {error}");
                    return;
                }
            }
        }
    }
}
