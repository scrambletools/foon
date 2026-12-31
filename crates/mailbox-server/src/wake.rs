//! Wakes phones through the push service, and keeps the key they are woken with.

use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use call_mailbox::{Knock, WAKE_SERVICE, WakeKey, is_gone};
use rustls::ClientConfig;
use rustls::pki_types::ServerName;
use rustls_platform_verifier::ConfigVerifierExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;

use crate::Shared;
use crate::host::{Wake, unix_now};

/// How long the push service may take to answer.
const ANSWER_WAIT: Duration = Duration::from_secs(10);

/// How much of its answer is read, in bytes.
const ANSWER_MOST: u64 = 8_192;

/// The key in `file`, made there for this user only if there is none.
pub fn key_kept(file: &Path) -> io::Result<WakeKey> {
    match fs::read_to_string(file) {
        Ok(text) => WakeKey::parse(&text).ok_or_else(|| io::Error::other("not a key")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let key = loop {
                let mut bytes = [0; WakeKey::BYTES];
                getrandom::fill(&mut bytes).map_err(io::Error::other)?;
                if let Some(key) = WakeKey::from_bytes(&bytes) {
                    break key;
                }
            };
            let mut options = fs::OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            writeln!(options.open(file)?, "{}", key.to_text())?;
            Ok(key)
        }
        Err(error) => Err(error),
    }
}

/// Wakes the phones that `woken` names, for as long as the server runs.
pub(crate) async fn wake(
    key: Option<WakeKey>,
    mut woken: UnboundedReceiver<Wake>,
    shared: Arc<Shared>,
) {
    let Some(key) = key else {
        return std::future::pending().await;
    };
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let tls = match ClientConfig::with_platform_verifier() {
        Ok(config) => TlsConnector::from(Arc::new(config)),
        Err(error) => {
            eprintln!("foon-mailbox: phones stay asleep: {error}");
            return std::future::pending().await;
        }
    };
    while let Some((mailbox, token)) = woken.recv().await {
        let knock = key.knock(&token, unix_now());
        let (tls, shared) = (tls.clone(), shared.clone());
        tokio::spawn(async move {
            let answer = timeout(ANSWER_WAIT, post(&tls, &knock)).await;
            match answer.unwrap_or_else(|late| Err(late.into())) {
                Ok((200..300, _)) => {}
                Ok((status, why)) => {
                    eprintln!(
                        "foon-mailbox: a phone stays asleep, the push service said {status} {why:?}"
                    );
                    if is_gone(status) {
                        shared.hosts.cannot_wake(mailbox, &token);
                    }
                }
                Err(error) => eprintln!("foon-mailbox: a phone stays asleep: {error}"),
            }
        });
    }
}

/// Posts `knock` and gives the status and the text it is answered with.
async fn post(tls: &TlsConnector, knock: &Knock) -> io::Result<(u16, String)> {
    let host = WAKE_SERVICE.trim_start_matches("https://");
    let path = knock.url.trim_start_matches(WAKE_SERVICE);
    let mut request = format!("POST {path} HTTP/1.1\r\nHost: {host}\r\n");
    for (name, value) in &knock.headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    request.push_str("Content-Length: 0\r\nConnection: close\r\n\r\n");
    let name = ServerName::try_from(host).map_err(io::Error::other)?;
    let tcp = TcpStream::connect((host, 443)).await?;
    let mut line = tls.connect(name, tcp).await?;
    line.write_all(request.as_bytes()).await?;
    line.flush().await?;
    let mut answer = Vec::new();
    let read = line.take(ANSWER_MOST).read_to_end(&mut answer).await;
    if answer.is_empty() {
        read?;
    }
    let answer = String::from_utf8_lossy(&answer);
    let status = answer
        .split(' ')
        .nth(1)
        .and_then(|status| status.parse().ok())
        .ok_or_else(|| io::Error::other(format!("not an answer: {answer:?}")))?;
    let why = answer.split_once("\r\n\r\n").map_or("", |(_, body)| body);
    Ok((status, why.trim().chars().take(200).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_is_made_once() {
        let file = std::env::temp_dir().join(format!("mailbox-server-key-{}", std::process::id()));
        let _ = fs::remove_file(&file);
        let made = key_kept(&file).unwrap();
        assert_eq!(key_kept(&file).unwrap(), made);
        fs::write(&file, "something else").unwrap();
        assert!(key_kept(&file).is_err());
        fs::remove_file(&file).unwrap();
    }
}
