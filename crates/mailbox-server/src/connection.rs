//! One connection: its WebSocket handshake, which names its mailbox, then what it says and what it is told until it closes.

use std::sync::Arc;
use std::time::Duration;

use call_mailbox::{Key, PING, PONG, Route, ToCaller, to_text};
use futures_util::{SinkExt, StreamExt};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::sync::mpsc;
use tokio::time::{Instant, sleep_until, timeout};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tokio_tungstenite::tungstenite::http::StatusCode;
use tokio_tungstenite::tungstenite::http::header::AUTHORIZATION;
use tokio_tungstenite::tungstenite::protocol::WebSocketConfig;

use crate::Shared;
use crate::host::{Heard, Say, Turned};

/// How long a connection's TLS and WebSocket handshakes may take.
pub(crate) const HANDSHAKE_WAIT: Duration = Duration::from_secs(10);

/// How long a connection may say nothing before it counts as gone; foon pings its mailbox every 30 s.
const SILENT_MOST: Duration = Duration::from_secs(90);

/// The largest message taken, well above any of call-mailbox's.
const MESSAGE_MOST: usize = 64 << 10;

pub(crate) async fn serve<S>(stream: S, shared: Arc<Shared>, number: u64)
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let mut asked = None;
    let callback = |request: &Request, response: Response| -> Result<Response, ErrorResponse> {
        let Some(route) = Route::of(request.uri().path()) else {
            return Err(refusal(StatusCode::NOT_FOUND, "Not found"));
        };
        let key = request
            .headers()
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(Key::from_bearer);
        if let Route::Owner(mailbox) = route {
            match &key {
                None => {
                    return Err(refusal(
                        StatusCode::UNAUTHORIZED,
                        "The mailbox's key is wanted",
                    ));
                }
                Some(key) if !shared.hosts.owner_may_enter(mailbox, key) => {
                    return Err(refusal(StatusCode::FORBIDDEN, "Not this mailbox's key"));
                }
                Some(_) => {}
            }
        }
        asked = Some((route, key));
        Ok(response)
    };
    let config = WebSocketConfig::default()
        .max_message_size(Some(MESSAGE_MOST))
        .max_frame_size(Some(MESSAGE_MOST));
    let handshake = tokio_tungstenite::accept_hdr_async_with_config(stream, callback, Some(config));
    let Ok(Ok(mut socket)) = timeout(HANDSHAKE_WAIT, handshake).await else {
        return;
    };
    let Some((route, key)) = asked else {
        return;
    };

    let (line, mut said) = mpsc::unbounded_channel();
    let (mailbox, role) = match shared.hosts.enter(route, key, number, line) {
        Ok(entered) => entered,
        Err(turned) => {
            if let Turned::Refused(why) = turned {
                let _ = socket
                    .send(Message::text(to_text(&ToCaller::Refused { why })))
                    .await;
            }
            let _ = socket.close(None).await;
            return;
        }
    };

    let mut heard_at = Instant::now();
    loop {
        tokio::select! {
            heard = socket.next() => {
                heard_at = Instant::now();
                match heard {
                    Some(Ok(Message::Text(text))) if text.as_str() == PING => {
                        if socket.send(Message::text(PONG)).await.is_err() {
                            break;
                        }
                    }
                    Some(Ok(Message::Text(text))) => {
                        if shared.hosts.hear(mailbox, role, number, text.as_str()) == Heard::Cut {
                            break;
                        }
                    }
                    Some(Ok(Message::Close(_)) | Err(_)) | None => break,
                    Some(Ok(_)) => {}
                }
            }
            told = said.recv() => match told {
                Some(Say::Text(text)) => {
                    if socket.send(Message::text(text)).await.is_err() {
                        break;
                    }
                }
                Some(Say::Close) | None => {
                    let _ = socket.close(None).await;
                    break;
                }
            },
            () = sleep_until(heard_at + SILENT_MOST) => break,
        }
    }
    shared.hosts.leave(mailbox, role, number);
}

fn refusal(status: StatusCode, why: &str) -> ErrorResponse {
    let mut response = ErrorResponse::new(Some(why.into()));
    *response.status_mut() = status;
    response
}
