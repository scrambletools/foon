//! foon's mailbox service on Cloudflare: each mailbox is a Durable Object that runs call-mailbox's logic over hibernating WebSockets.
//!
//! The Worker passes `/mailbox/<mailbox>` and `/call/<mailbox>.<link>` to the mailbox's object. The object keeps the mailbox's key hash and links in its storage, the caller's state in its connection's attachment, and answers pings while it sleeps.

use call_mailbox::{
    Caller, Effect, FromCaller, FromOwner, Key, LinkId, Mailbox, PING, PONG, Route, Stored,
    ToCaller, from_text, to_text,
};
use worker::{
    Context, Date, Env, Request, Response, Result, State, WebSocket, WebSocketIncomingMessage,
    WebSocketPair, durable_object, event, js_sys, wasm_bindgen::JsValue,
    worker_sys::WebSocketRequestResponsePair,
};

/// The binding wrangler.toml gives the mailboxes' Durable Objects.
const MAILBOXES: &str = "MAILBOXES";

/// Where an object keeps its mailbox.
const STORED: &str = "mailbox";

/// The tags an object gives its connections.
const OWNER: &str = "owner";
const CALLER: &str = "caller";

/// A WebSocket's readyState while it is open.
const OPEN: u16 = 1;

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> Result<Response> {
    let Some(route) = Route::of(&request.path()) else {
        return Response::error("Not found", 404);
    };
    let upgrade = request.headers().get("Upgrade")?;
    if !upgrade.is_some_and(|upgrade| upgrade.eq_ignore_ascii_case("websocket")) {
        return Response::error("A mailbox is reached by WebSocket", 426);
    }
    env.durable_object(MAILBOXES)?
        .get_by_name(&route.mailbox().to_string())?
        .fetch_with_request(request)
        .await
}

/// One mailbox, with at most one owner's and one caller's connection.
#[durable_object]
pub struct MailboxObject {
    state: State,
}

impl worker::DurableObject for MailboxObject {
    fn new(state: State, _env: Env) -> Self {
        // The owner's app pings its mailbox, and the runtime answers without waking the object.
        if let Ok(pair) = WebSocketRequestResponsePair::new(PING, PONG) {
            state.set_websocket_auto_response(&pair);
        }
        MailboxObject { state }
    }

    async fn fetch(&self, request: Request) -> Result<Response> {
        match Route::of(&request.path()) {
            Some(Route::Owner(_)) => self.owner_comes(&request).await,
            Some(Route::Caller(_, link)) => self.caller_comes(link).await,
            None => Response::error("Not found", 404),
        }
    }

    async fn websocket_message(
        &self,
        socket: WebSocket,
        message: WebSocketIncomingMessage,
    ) -> Result<()> {
        let WebSocketIncomingMessage::String(text) = message else {
            return Ok(());
        };
        if text == PING {
            return socket.send_with_str(PONG);
        }
        // What a connection said before it closed still counts, as its close can arrive before this does.
        let tags = self.state.get_tags(&socket);
        let Some(mut mailbox) = self.mailbox(None).await? else {
            return Ok(());
        };
        let effects = if tags.iter().any(|tag| tag == OWNER) && owner_stays(&socket) {
            match from_text::<FromOwner>(&text) {
                Some(message) => mailbox.from_owner(message, now(), new_link),
                None => return Ok(()),
            }
        } else if tags.iter().any(|tag| tag == CALLER) && caller_of(&socket).is_some() {
            match from_text::<FromCaller>(&text) {
                Some(message) => mailbox.from_caller(message),
                None => return Ok(()),
            }
        } else {
            return Ok(());
        };
        self.carry_out(&mailbox, effects, None).await
    }

    async fn websocket_close(
        &self,
        socket: WebSocket,
        _code: usize,
        _reason: String,
        _clean: bool,
    ) -> Result<()> {
        let _ = socket.close(Some(1000), Some("closed"));
        self.left(&socket).await
    }

    async fn websocket_error(&self, socket: WebSocket, _error: worker::Error) -> Result<()> {
        self.left(&socket).await
    }

    async fn alarm(&self) -> Result<Response> {
        if let Some(mut mailbox) = self.mailbox(None).await? {
            let effects = mailbox.alarm(now());
            self.carry_out(&mailbox, effects, None).await?;
        }
        Response::empty()
    }
}

impl MailboxObject {
    /// The mailbox as stored, with the connections it still has, but for `leaving`, or none if no owner has claimed it.
    async fn mailbox(&self, leaving: Option<&WebSocket>) -> Result<Option<Mailbox>> {
        let Some(stored) = self.state.storage().get::<Stored>(STORED).await? else {
            return Ok(None);
        };
        let staying = |socket: &WebSocket| leaving.is_none_or(|leaving| !same(socket, leaving));
        let owner = self
            .state
            .get_websockets_with_tag(OWNER)
            .iter()
            .any(|socket| owner_stays(socket) && staying(socket));
        let caller = self
            .state
            .get_websockets_with_tag(CALLER)
            .iter()
            .filter(|socket| staying(socket))
            .find_map(caller_of);
        Ok(Some(Mailbox::restore(stored, owner, caller)))
    }

    /// The owner's app connects with its key: the first to come claims the mailbox, and a later connection takes over from an earlier one.
    async fn owner_comes(&self, request: &Request) -> Result<Response> {
        let bearer = request.headers().get("Authorization")?;
        let Some(key) = bearer.as_deref().and_then(Key::from_bearer) else {
            return Response::error("The mailbox's key is wanted", 401);
        };
        match self.mailbox(None).await? {
            Some(mailbox) if mailbox.opens_for(&key) => {}
            Some(_) => return Response::error("Not this mailbox's key", 403),
            None => {
                let mailbox = Mailbox::new(&key);
                self.state.storage().put(STORED, mailbox.stored()).await?;
            }
        }
        for earlier in self.state.get_websockets_with_tag(OWNER) {
            let _ = earlier.serialize_attachment(true);
            let _ = earlier.close(Some(1000), Some("another connection took over"));
        }
        let pair = WebSocketPair::new()?;
        self.state
            .accept_websocket_with_tags(&pair.server, &[OWNER]);
        Response::from_websocket(pair.client)
    }

    /// Someone opens a link: the mailbox takes the connection, or tells it why not and closes it.
    async fn caller_comes(&self, link: LinkId) -> Result<Response> {
        let pair = WebSocketPair::new()?;
        let knocked = match self.mailbox(None).await? {
            Some(mut mailbox) => mailbox.knock(link, now()).map(|effects| (mailbox, effects)),
            None => Err(call_mailbox::Refusal::Closed),
        };
        match knocked {
            Ok((mailbox, effects)) => {
                self.state
                    .accept_websocket_with_tags(&pair.server, &[CALLER]);
                self.carry_out(&mailbox, effects, Some(&pair.server))
                    .await?;
            }
            Err(why) => {
                pair.server.accept()?;
                pair.server
                    .send_with_str(to_text(&ToCaller::Refused { why }))?;
                pair.server.close(Some(1000), Some("refused"))?;
            }
        }
        Response::from_websocket(pair.client)
    }

    /// A connection closed or failed, once: the mailbox hears that its owner or its caller left.
    async fn left(&self, socket: &WebSocket) -> Result<()> {
        if self.state.get_tags(socket).iter().any(|tag| tag == OWNER) {
            // Only the last of the owner's connections leaving takes the owner away, and only once.
            if !owner_stays(socket) {
                return Ok(());
            }
            let _ = socket.serialize_attachment(true);
            if self.owner_is_here(socket) {
                return Ok(());
            }
            let Some(mut mailbox) = self.mailbox(Some(socket)).await? else {
                return Ok(());
            };
            let effects = mailbox.owner_left();
            return self.carry_out(&mailbox, effects, None).await;
        }
        let Some(caller) = caller_of(socket) else {
            return Ok(());
        };
        forget_caller(socket);
        let Some(mailbox) = self.mailbox(Some(socket)).await? else {
            return Ok(());
        };
        let owner = self.owner_is_here(socket);
        let mut mailbox = Mailbox::restore(mailbox.stored().clone(), owner, Some(caller));
        let effects = mailbox.caller_left();
        self.carry_out(&mailbox, effects, Some(socket)).await
    }

    fn owner_is_here(&self, leaving: &WebSocket) -> bool {
        self.state
            .get_websockets_with_tag(OWNER)
            .iter()
            .any(|socket| owner_stays(socket) && !same(socket, leaving))
    }

    /// Does what the mailbox answered, in order; `caller` is the caller's connection when the event came from it or for it.
    async fn carry_out(
        &self,
        mailbox: &Mailbox,
        effects: Vec<Effect>,
        caller: Option<&WebSocket>,
    ) -> Result<()> {
        let owners: Vec<WebSocket> = self
            .state
            .get_websockets_with_tag(OWNER)
            .into_iter()
            .filter(|socket| owner_stays(socket) && is_open(socket))
            .collect();
        let callers: Vec<WebSocket> = match caller {
            Some(caller) => vec![caller.clone()],
            None => self
                .state
                .get_websockets_with_tag(CALLER)
                .into_iter()
                .filter(|socket| caller_of(socket).is_some())
                .collect(),
        };
        for effect in effects {
            match effect {
                Effect::ToOwner(message) => {
                    let text = to_text(&message);
                    for owner in &owners {
                        let _ = owner.send_with_str(&text);
                    }
                }
                Effect::ToCaller(message) => {
                    let text = to_text(&message);
                    for caller in callers.iter().filter(|socket| is_open(socket)) {
                        let _ = caller.send_with_str(&text);
                    }
                }
                Effect::CloseCaller => {
                    for caller in &callers {
                        forget_caller(caller);
                        let _ = caller.close(Some(1000), Some("call over"));
                    }
                }
                Effect::Store => {
                    self.state.storage().put(STORED, mailbox.stored()).await?;
                }
                Effect::Alarm(Some(at)) => {
                    let at = js_sys::Date::new(&JsValue::from_f64(at as f64 * 1000.0));
                    self.state
                        .storage()
                        .set_alarm(worker::ScheduledTime::new(at))
                        .await?;
                }
                Effect::Alarm(None) => self.state.storage().delete_alarm().await?,
                Effect::CallerIs(state) => {
                    for caller in &callers {
                        caller.serialize_attachment(Some(state))?;
                    }
                }
            }
        }
        Ok(())
    }
}

/// The caller's state, kept on its connection; none once the mailbox is done with it.
fn caller_of(socket: &WebSocket) -> Option<Caller> {
    socket
        .deserialize_attachment::<Option<Caller>>()
        .ok()
        .flatten()
        .flatten()
}

/// Marks a caller's connection as done with, so its closing changes nothing.
fn forget_caller(socket: &WebSocket) {
    let _ = socket.serialize_attachment(None::<Caller>);
}

/// Whether an owner's connection is still the mailbox's: not replaced, and its leaving not yet heard.
fn owner_stays(socket: &WebSocket) -> bool {
    socket.deserialize_attachment::<bool>().ok().flatten() != Some(true)
}

/// Whether a connection can still be sent to; whether it is still the mailbox's is its attachment's to say.
fn is_open(socket: &WebSocket) -> bool {
    let socket: &worker::web_sys::WebSocket = socket.as_ref();
    socket.ready_state() == OPEN
}

fn same(one: &WebSocket, other: &WebSocket) -> bool {
    let one: &JsValue = AsRef::<worker::web_sys::WebSocket>::as_ref(one).as_ref();
    let other: &JsValue = AsRef::<worker::web_sys::WebSocket>::as_ref(other).as_ref();
    js_sys::Object::is(one, other)
}

fn now() -> u64 {
    Date::now().as_millis() / 1000
}

fn new_link() -> LinkId {
    let mut bytes = [0; LinkId::BYTES];
    getrandom::fill(&mut bytes).expect("the runtime gives random numbers");
    LinkId(bytes)
}

#[cfg(test)]
mod tests {
    #[test]
    fn wrangler_binds_the_mailboxes_to_their_object() {
        let wrangler = include_str!("../wrangler.toml");
        let binding = format!(
            r#"{{ name = "{}", class_name = "MailboxObject" }}"#,
            super::MAILBOXES
        );
        assert!(wrangler.contains(&binding), "{wrangler}");
        assert!(wrangler.contains(r#"new_sqlite_classes = ["MailboxObject"]"#));
    }
}
