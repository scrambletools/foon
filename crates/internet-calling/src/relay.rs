//! A call's relays: an allocation on each of its TURN servers, reached over UDP or over a TCP connection, plain or TLS, each read on a thread of its own.

use std::io::{self, ErrorKind, Read, Write};
use std::net::{IpAddr, Shutdown, SocketAddr, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection};
use rustls_platform_verifier::ConfigVerifierExt;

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
    /// Starts allocating on `server` from `ip`, reading what the server sends into the peer's inputs as relay number `relay` until the peer stops; `tls` checks a TLS server, or the system's roots when there is none.
    pub(crate) fn open(
        relay: usize,
        server: turn::Server,
        ip: IpAddr,
        tls: Option<&Arc<ClientConfig>>,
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
                    Transport::Tls => {
                        let config = match tls {
                            Some(config) => config.clone(),
                            None => {
                                let _ =
                                    rustls::crypto::aws_lc_rs::default_provider().install_default();
                                Arc::new(
                                    ClientConfig::with_platform_verifier()
                                        .map_err(|error| error.to_string())?,
                                )
                            }
                        };
                        let name = ServerName::try_from(server.host.clone())
                            .map_err(|error| error.to_string())?;
                        Some((config, name))
                    }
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

/// Connects to the relay's server over TCP, through TLS where `tls` names the server, then writes what `outgoing` brings until the relay is dropped, while a thread of its own reads what the server sends.
fn stream(
    address: SocketAddr,
    tls: Option<(Arc<ClientConfig>, ServerName<'static>)>,
    relay: usize,
    outgoing: &Receiver<Vec<u8>>,
    input: &Sender<ToPeer>,
    stop: &Arc<AtomicBool>,
) -> io::Result<()> {
    let mut socket = TcpStream::connect_timeout(&address, CONNECT_WAIT)?;
    if stop.load(Ordering::Relaxed) {
        return Ok(());
    }
    socket.set_nodelay(true)?;
    socket.set_write_timeout(Some(WRITE_WAIT))?;
    // A socket's waits are shared by all its handles: the handshake's first, then the reader's.
    socket.set_read_timeout(Some(CONNECT_WAIT))?;
    let connection = match tls {
        Some((config, name)) => {
            let mut connection = ClientConnection::new(config, name).map_err(io::Error::other)?;
            while connection.is_handshaking() {
                connection.complete_io(&mut socket)?;
            }
            Some(Arc::new(Mutex::new(connection)))
        }
        None => None,
    };
    socket.set_read_timeout(Some(READ_WAIT))?;
    let reading = socket.try_clone()?;
    let (reading_tls, input, stopped) = (connection.clone(), input.clone(), stop.clone());
    spawn(move || read_stream(reading, reading_tls.as_deref(), relay, &input, &stopped))
        .map_err(io::Error::other)?;
    let written = outgoing.iter().try_for_each(|packet| match &connection {
        Some(connection) => {
            let mut connection = connection.lock().unwrap_or_else(PoisonError::into_inner);
            connection.writer().write_all(&packet)?;
            while connection.wants_write() {
                connection.write_tls(&mut socket)?;
            }
            Ok(())
        }
        None => socket.write_all(&packet),
    });
    if let Some(connection) = &connection {
        let mut connection = connection.lock().unwrap_or_else(PoisonError::into_inner);
        connection.send_close_notify();
        while connection.wants_write() && connection.write_tls(&mut socket).is_ok() {}
    }
    let _ = socket.shutdown(Shutdown::Both);
    written
}

/// Reads what the relay's server sends over TCP, through TLS where there is a connection, into the peer's inputs a whole message at a time, until the server closes or the peer stops.
fn read_stream(
    mut socket: TcpStream,
    tls: Option<&Mutex<ClientConnection>>,
    relay: usize,
    input: &Sender<ToPeer>,
    stop: &AtomicBool,
) {
    let mut raw = vec![0; 16_384];
    let mut read = Vec::new();
    while !stop.load(Ordering::Relaxed) {
        let size = match socket.read(&mut raw) {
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
        match tls {
            Some(connection) => {
                let mut connection = connection.lock().unwrap_or_else(PoisonError::into_inner);
                if let Err(error) = open_tls(&mut connection, &raw[..size], &mut read, &mut socket)
                {
                    eprintln!("internet-calling: the call's relay sent what TLS refused: {error}");
                    return;
                }
            }
            None => read.extend_from_slice(&raw[..size]),
        }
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

/// Passes `bytes` read from the socket through TLS, adding what they carried to `read`, and sends the server whatever TLS answers.
fn open_tls(
    connection: &mut ClientConnection,
    mut bytes: &[u8],
    read: &mut Vec<u8>,
    socket: &mut TcpStream,
) -> io::Result<()> {
    while !bytes.is_empty() {
        connection.read_tls(&mut bytes)?;
        connection.process_new_packets().map_err(io::Error::other)?;
        // Whatever came is added even where the read stops for want of more.
        match connection.reader().read_to_end(read) {
            Err(error) if error.kind() != ErrorKind::WouldBlock => return Err(error),
            _ => {}
        }
    }
    while connection.wants_write() {
        connection.write_tls(socket)?;
    }
    Ok(())
}
