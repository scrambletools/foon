//! The server over TLS and over a restart, with a WebSocket client of the tests' own.
//!
//! localhost/ holds a self-signed certificate for localhost and 127.0.0.1, and its key, made for these tests only.

use std::path::PathBuf;
use std::sync::Arc;

use call_mailbox::{
    FromOwner, Key, MailboxId, PING, PONG, ToOwner, from_text, owner_path, to_text,
};
use futures_util::{SinkExt, StreamExt};
use mailbox_server::{Server, Settings, TlsFiles};
use rustls::pki_types::pem::PemObject;
use rustls::pki_types::{CertificateDer, ServerName};
use rustls::{ClientConfig, RootCertStore};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::http::header::AUTHORIZATION;
use tokio_tungstenite::tungstenite::{Error, Message};

const MAILBOX: MailboxId = MailboxId([4; 10]);
const KEY: Key = Key([5; 32]);

fn localhost() -> TlsFiles {
    let folder = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/localhost");
    TlsFiles {
        cert: folder.join("cert.pem"),
        key: folder.join("key.pem"),
    }
}

/// A client that trusts only the tests' certificate.
fn connector() -> TlsConnector {
    let mut roots = RootCertStore::empty();
    for cert in CertificateDer::pem_file_iter(localhost().cert).unwrap() {
        roots.add(cert.unwrap()).unwrap();
    }
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    TlsConnector::from(Arc::new(config))
}

/// Opens the owner's WebSocket to the mailbox at `stream`'s end, with `key` if any.
async fn owner<S>(stream: S, url: &str, key: Option<Key>) -> Result<WebSocketStream<S>, Error>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut request = format!("{url}{}", owner_path(MAILBOX))
        .into_client_request()
        .unwrap();
    if let Some(key) = key {
        request
            .headers_mut()
            .insert(AUTHORIZATION, key.bearer().parse().unwrap());
    }
    tokio_tungstenite::client_async(request, stream)
        .await
        .map(|(socket, _)| socket)
}

async fn over_tls(
    server: &Server,
    key: Option<Key>,
) -> Result<WebSocketStream<impl AsyncRead + AsyncWrite + Unpin>, Error> {
    let tcp = TcpStream::connect(server.address()).await.unwrap();
    let name = ServerName::try_from("localhost").unwrap();
    let tls = connector().connect(name, tcp).await.unwrap();
    let url = format!("wss://localhost:{}", server.address().port());
    owner(tls, &url, key).await
}

async fn plain(server: &Server, key: Option<Key>) -> Result<WebSocketStream<TcpStream>, Error> {
    let tcp = TcpStream::connect(server.address()).await.unwrap();
    owner(tcp, &server.service().replace("http", "ws"), key).await
}

async fn ask<S>(socket: &mut WebSocketStream<S>, text: &str) -> String
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    socket.send(Message::text(text)).await.unwrap();
    loop {
        if let Message::Text(text) = socket.next().await.unwrap().unwrap() {
            return text.as_str().to_owned();
        }
    }
}

fn status(refused: Result<impl Sized, Error>) -> u16 {
    match refused {
        Err(Error::Http(response)) => response.status().as_u16(),
        Err(error) => panic!("{error}"),
        Ok(_) => panic!("let in"),
    }
}

#[tokio::test]
async fn an_owner_reaches_its_mailbox_over_tls_and_others_are_turned_away() {
    let server = Server::start(Settings {
        tls: Some(localhost()),
        ..Settings::default()
    })
    .unwrap();
    assert!(server.service().starts_with("https://127.0.0.1:"));

    let mut socket = over_tls(&server, Some(KEY)).await.unwrap();
    assert_eq!(ask(&mut socket, PING).await, PONG);
    let listed = ask(&mut socket, &to_text(&FromOwner::ListLinks)).await;
    assert_eq!(listed, r#"{"type":"links","links":[]}"#);

    assert_eq!(status(over_tls(&server, Some(Key([6; 32]))).await), 403);
    assert_eq!(status(over_tls(&server, None).await), 401);
}

#[tokio::test]
async fn mailboxes_outlast_a_restart() {
    let folder =
        std::env::temp_dir().join(format!("mailbox-server-restart-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let settings = Settings {
        data: Some(folder.clone()),
        ..Settings::default()
    };

    let server = Server::start(settings.clone()).unwrap();
    let mut socket = plain(&server, Some(KEY)).await.unwrap();
    let made = ask(&mut socket, &to_text(&FromOwner::MakeLink { lasts: None })).await;
    let Some(ToOwner::LinkMade { link }) = from_text(&made) else {
        panic!("{made}");
    };
    drop(socket);
    drop(server);

    let server = Server::start(settings).unwrap();
    assert_eq!(server.links_held(MAILBOX), 1);
    assert_eq!(status(plain(&server, Some(Key([6; 32]))).await), 403);
    let mut socket = plain(&server, Some(KEY)).await.unwrap();
    let listed = ask(&mut socket, &to_text(&FromOwner::ListLinks)).await;
    assert_eq!(
        from_text(&listed),
        Some(ToOwner::Links { links: vec![link] })
    );
    drop(socket);
    drop(server);
    std::fs::remove_dir_all(&folder).unwrap();
}
