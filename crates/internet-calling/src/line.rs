//! Lines to the mailbox service: a WebSocket over TLS, or over plain TCP to a server on this computer for tests.

use std::io::{self, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::Arc;
use std::time::Duration;

use call_mailbox::Key;
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, ClientConnection, StreamOwned};
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::http::header::AUTHORIZATION;
use tungstenite::{Message, WebSocket};

/// How long connecting, and the TLS and WebSocket handshakes, may each take.
const CONNECT_WAIT: Duration = Duration::from_secs(10);

/// The mailbox service, as `https://host[:port]`, or `http://host:port` for a server without TLS.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Service {
    tls: bool,
    host: String,
    port: u16,
}

impl Service {
    pub(crate) fn parse(text: &str) -> Option<Service> {
        let (tls, rest) = if let Some(rest) = text.trim().strip_prefix("https://") {
            (true, rest)
        } else {
            (false, text.trim().strip_prefix("http://")?)
        };
        let authority = rest.trim_end_matches('/');
        if authority.is_empty() || authority.contains(['/', '?', '#', '@']) {
            return None;
        }
        let bracketed = authority.starts_with('[');
        let (host, port) = match authority.rsplit_once(':') {
            Some((host, port)) if !bracketed || host.ends_with(']') => (host, port.parse().ok()?),
            _ => (authority, if tls { 443 } else { 80 }),
        };
        (!host.is_empty()).then(|| Service {
            tls,
            host: host.to_owned(),
            port,
        })
    }

    pub(crate) fn tls(&self) -> bool {
        self.tls
    }

    fn url(&self, path: &str) -> String {
        let scheme = if self.tls { "wss" } else { "ws" };
        format!("{scheme}://{}:{}{path}", self.host, self.port)
    }

    /// The host as a name to connect to, without an IPv6 address's brackets.
    fn bare_host(&self) -> &str {
        self.host.trim_start_matches('[').trim_end_matches(']')
    }
}

/// What a line runs over.
pub(crate) enum Stream {
    Plain(TcpStream),
    Tls(Box<StreamOwned<ClientConnection, TcpStream>>),
}

impl Stream {
    fn tcp(&self) -> &TcpStream {
        match self {
            Stream::Plain(tcp) => tcp,
            Stream::Tls(tls) => &tls.sock,
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(tcp) => tcp.read(buffer),
            Stream::Tls(tls) => tls.read(buffer),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        match self {
            Stream::Plain(tcp) => tcp.write(buffer),
            Stream::Tls(tls) => tls.write(buffer),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        match self {
            Stream::Plain(tcp) => tcp.flush(),
            Stream::Tls(tls) => tls.flush(),
        }
    }
}

/// A WebSocket to the service, which never blocks once open.
pub(crate) type Line = WebSocket<Stream>;

/// Opens a line to `path` on the service, with `key` as a bearer when given; this blocks, so it runs on a thread of its own.
pub(crate) fn open(
    service: &Service,
    path: &str,
    key: Option<&Key>,
    tls: Option<&Arc<ClientConfig>>,
) -> Result<Line, String> {
    let addresses = (service.bare_host(), service.port)
        .to_socket_addrs()
        .map_err(|error| format!("{}: {error}", service.host))?;
    let mut failure = format!("{}: no address", service.host);
    let mut tcp = None;
    for address in addresses {
        match TcpStream::connect_timeout(&address, CONNECT_WAIT) {
            Ok(connected) => {
                tcp = Some(connected);
                break;
            }
            Err(error) => failure = format!("{address}: {error}"),
        }
    }
    let tcp = tcp.ok_or(failure)?;
    let failed = |error: io::Error| error.to_string();
    tcp.set_read_timeout(Some(CONNECT_WAIT)).map_err(failed)?;
    tcp.set_write_timeout(Some(CONNECT_WAIT)).map_err(failed)?;
    tcp.set_nodelay(true).map_err(failed)?;
    let stream = match tls {
        Some(config) if service.tls => {
            let name = ServerName::try_from(service.bare_host().to_owned())
                .map_err(|error| error.to_string())?;
            let connection =
                ClientConnection::new(config.clone(), name).map_err(|error| error.to_string())?;
            Stream::Tls(Box::new(StreamOwned::new(connection, tcp)))
        }
        _ if service.tls => return Err("no TLS settings".into()),
        _ => Stream::Plain(tcp),
    };
    let mut request = service
        .url(path)
        .into_client_request()
        .map_err(|error| error.to_string())?;
    if let Some(key) = key {
        let bearer = HeaderValue::from_str(&key.bearer()).map_err(|error| error.to_string())?;
        request.headers_mut().insert(AUTHORIZATION, bearer);
    }
    let (line, _) = tungstenite::client(request, stream).map_err(|error| error.to_string())?;
    line.get_ref().tcp().set_nonblocking(true).map_err(failed)?;
    Ok(line)
}

/// What a line said, if anything yet.
pub(crate) enum Heard {
    Text(String),
    /// Nothing more for now.
    Nothing,
    /// A ping, a pong or another message that says nothing to the calls.
    Other,
    Closed,
}

pub(crate) fn hear(line: &mut Line) -> Heard {
    match line.read() {
        Ok(Message::Text(text)) => Heard::Text(text.as_str().to_owned()),
        Ok(Message::Close(_)) => Heard::Closed,
        Ok(_) => Heard::Other,
        Err(tungstenite::Error::Io(error)) if blocked(&error) => Heard::Nothing,
        Err(_) => Heard::Closed,
    }
}

/// Sends `text`, or queues it for [`flush`]; false once the line is gone.
pub(crate) fn say(line: &mut Line, text: String) -> bool {
    outcome(line.send(Message::text(text)))
}

/// Sends what waits to go; false once the line is gone.
pub(crate) fn flush(line: &mut Line) -> bool {
    outcome(line.flush())
}

fn outcome(result: tungstenite::Result<()>) -> bool {
    match result {
        Ok(()) => true,
        Err(tungstenite::Error::Io(error)) => blocked(&error),
        Err(_) => false,
    }
}

fn blocked(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut | io::ErrorKind::Interrupted
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn service(tls: bool, host: &str, port: u16) -> Option<Service> {
        Some(Service {
            tls,
            host: host.into(),
            port,
        })
    }

    #[test]
    fn services_parse() {
        assert_eq!(
            Service::parse("https://calls.foon.run"),
            service(true, "calls.foon.run", 443)
        );
        assert_eq!(
            Service::parse("https://calls.foon.run/"),
            service(true, "calls.foon.run", 443)
        );
        assert_eq!(
            Service::parse("http://127.0.0.1:8787"),
            service(false, "127.0.0.1", 8787)
        );
        assert_eq!(
            Service::parse("http://[::1]:8787"),
            service(false, "[::1]", 8787)
        );
        assert_eq!(Service::parse("https://[::1]"), service(true, "[::1]", 443));
        assert_eq!(
            Service::parse(" http://localhost "),
            service(false, "localhost", 80)
        );
    }

    #[test]
    fn other_text_is_no_service() {
        for text in [
            "",
            "calls.foon.run",
            "ftp://calls.foon.run",
            "https://",
            "https://host/path",
            "https://user@host",
            "http://host:port",
            "http://host:70000",
        ] {
            assert_eq!(Service::parse(text), None, "{text}");
        }
    }

    #[test]
    fn urls_name_the_websocket_scheme() {
        let service = Service::parse("https://calls.foon.run").unwrap();
        assert_eq!(
            service.url("/mailbox/x"),
            "wss://calls.foon.run:443/mailbox/x"
        );
        let service = Service::parse("http://[::1]:8787").unwrap();
        assert_eq!(service.url("/call/a.b"), "ws://[::1]:8787/call/a.b");
        assert_eq!(service.bare_host(), "::1");
    }
}
