//! foon's mailbox service on Cloudflare: each mailbox is a Durable Object that runs call-mailbox's logic over hibernating WebSockets.
//!
//! The Worker passes `/mailbox/<mailbox>` and `/<mailbox>.<link>` to the mailbox's object, and answers a link opened in a browser with a page on taking it to foon. The object keeps the mailbox's key hash and links in its storage, the caller's state in its connection's attachment, and answers pings while it sleeps.
//!
//! When a call rings, the object gives both sides credentials for Cloudflare's TURN service, made with the TURN key the secrets `TURN_KEY_ID` and `TURN_KEY_API_TOKEN` name, and revokes them once the call is over. It gives none once the account's TURN traffic nears Cloudflare's free allowance, which it reads with the secrets `ACCOUNT_ID` and `ANALYTICS_API_TOKEN`, or when it can't read it.
//!
//! A phone's app leaves a token with its mailbox, and a ring wakes it through Google's push service, signed with the key the secret `WAKE_KEY` holds, made with `openssl rand 32 | basenc --base64url | tr -d =`. An iPhone's goes through Apple's, signed with the key file the secret `APPLE_KEY` holds, whose ID is in `APPLE_KEY_ID` and team in `APPLE_TEAM_ID`.

use call_mailbox::{
    APPLE, AppleKey, CallId, Caller, Effect, FromCaller, FromOwner, Key, Knock, LinkId, Mailbox,
    PING, PONG, Relay, Route, Stored, ToCaller, ToOwner, WakeKey, from_text, is_gone,
    is_gone_at_apple, to_text,
};
use std::collections::VecDeque;

use serde::Deserialize;
use worker::{
    AbortSignal, Context, Date, Env, Fetch, Headers, Method, Request, RequestInit, Response,
    Result, State, WebSocket, WebSocketIncomingMessage, WebSocketPair, console_error, console_log,
    durable_object, event, js_sys, wasm_bindgen::JsValue, worker_sys::WebSocketRequestResponsePair,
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

/// Where an object keeps the usernames of the relay credentials it gave, until it revokes them.
const RELAYS: &str = "relays";

/// The secrets naming foon's TURN key at Cloudflare and the token that makes credentials with it.
const TURN_KEY_ID: &str = "TURN_KEY_ID";
const TURN_KEY_API_TOKEN: &str = "TURN_KEY_API_TOKEN";

/// Where Cloudflare makes and revokes TURN credentials.
const TURN_API: &str = "https://rtc.live.cloudflare.com/v1/turn/keys";

/// The secrets naming the Cloudflare account and a token that reads its analytics, for the TURN traffic so far.
const ACCOUNT_ID: &str = "ACCOUNT_ID";
const ANALYTICS_API_TOKEN: &str = "ANALYTICS_API_TOKEN";

/// Where Cloudflare answers analytics queries.
const GRAPHQL: &str = "https://api.cloudflare.com/client/v4/graphql";

/// How long a call's relay credentials last at most, in seconds, so no one call relays for long; they are revoked once the call is over.
const RELAY_LIFE: u32 = 4 * 3_600;

/// The TURN traffic Cloudflare sends its clients, in bytes, past which calls get no relays: 70% of the 1,000 GB a month that Cloudflare relays free, leaving room for calls already relayed.
const RELAY_BUDGET: u64 = 700_000_000_000;

/// How many days back the budget counts: as long as the longest month, so it holds whatever day Cloudflare's billing month starts.
const BUDGET_DAYS: f64 = 31.0;

/// The secret holding the key phones are woken with.
const WAKE_KEY: &str = "WAKE_KEY";

/// The secrets holding the key Apple's push service knows foon's maker by, its ID, and the maker's team.
const APPLE_KEY: &str = "APPLE_KEY";
const APPLE_KEY_ID: &str = "APPLE_KEY_ID";
const APPLE_TEAM_ID: &str = "APPLE_TEAM_ID";

/// Where iPhones look up which app opens this site's links, and the answer: foon, for call links alone.
const APPLE_LINKS_PATH: &str = "/.well-known/apple-app-site-association";
const APPLE_LINKS: &str = include_str!("apple-app-site-association.json");

/// How long the push service may take to answer, in milliseconds.
const WAKE_WAIT: u32 = 10_000;

/// How long a ring waits for Cloudflare's TURN service, in milliseconds, before it goes on without relays.
const TURN_WAIT: u32 = 3_000;

/// The page a call link shows in a browser, the same for every link, with nothing from the request in it.
const LINK_PAGE: &str = include_str!("link.html");

/// The link page's headers: it loads nothing from elsewhere, passes no link on, stays out of search engines and caches, and runs only its own inline style and script, which are fixed.
const LINK_PAGE_HEADERS: [(&str, &str); 5] = [
    (
        "Content-Security-Policy",
        "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'",
    ),
    ("Referrer-Policy", "no-referrer"),
    ("X-Content-Type-Options", "nosniff"),
    ("X-Robots-Tag", "noindex"),
    ("Cache-Control", "no-store"),
];

/// Cloudflare's answer: WebRTC's iceServers, of which those with credentials are its TURN servers.
#[derive(Deserialize)]
struct IceServers {
    #[serde(rename = "iceServers")]
    ice_servers: Vec<IceServer>,
}

#[derive(Deserialize)]
struct IceServer {
    urls: Vec<String>,
    username: Option<String>,
    credential: Option<String>,
}

#[event(fetch)]
async fn fetch(request: Request, env: Env, _context: Context) -> Result<Response> {
    if request.path() == APPLE_LINKS_PATH {
        let mut links = Response::ok(APPLE_LINKS)?;
        links
            .headers_mut()
            .set("Content-Type", "application/json")?;
        return Ok(links);
    }
    let Some(route) = Route::of(&request.path()) else {
        return Response::error("Not found", 404);
    };
    let upgrade = request.headers().get("Upgrade")?;
    if !upgrade.is_some_and(|upgrade| upgrade.eq_ignore_ascii_case("websocket")) {
        // A link opened in a browser gets a page on taking it to foon, and its secret, after #, never reaches the Worker.
        if matches!(route, Route::Caller(..))
            && matches!(request.method(), Method::Get | Method::Head)
        {
            return link_page();
        }
        return Response::error("A mailbox is reached by WebSocket", 426);
    }
    env.durable_object(MAILBOXES)?
        .get_by_name(&route.mailbox().to_string())?
        .fetch_with_request(request)
        .await
}

/// The page for a call link opened in a browser.
fn link_page() -> Result<Response> {
    let mut page = Response::from_html(LINK_PAGE)?;
    for (name, value) in LINK_PAGE_HEADERS {
        page.headers_mut().set(name, value)?;
    }
    Ok(page)
}

/// One mailbox, with at most one owner's and one caller's connection.
#[durable_object]
pub struct MailboxObject {
    state: State,
    env: Env,
}

impl worker::DurableObject for MailboxObject {
    fn new(state: State, env: Env) -> Self {
        // The owner's app pings its mailbox, and the runtime answers without waking the object.
        if let Ok(pair) = WebSocketRequestResponsePair::new(PING, PONG) {
            state.set_websocket_auto_response(&pair);
        }
        MailboxObject { state, env }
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
        let mut mailbox = match self.mailbox(None).await? {
            Some(mailbox) if mailbox.opens_for(&key) => mailbox,
            Some(_) => return Response::error("Not this mailbox's key", 403),
            None => {
                let mailbox = Mailbox::new(&key);
                self.state.storage().put(STORED, mailbox.stored()).await?;
                mailbox
            }
        };
        for earlier in self.state.get_websockets_with_tag(OWNER) {
            let _ = earlier.serialize_attachment(true);
            let _ = earlier.close(Some(1000), Some("another connection took over"));
        }
        let pair = WebSocketPair::new()?;
        self.state
            .accept_websocket_with_tags(&pair.server, &[OWNER]);
        let effects = mailbox.owner_came();
        self.carry_out(&mailbox, effects, None).await?;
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
        let mut mailbox = mailbox.clone();
        let mut effects = VecDeque::from(effects);
        while let Some(effect) = effects.pop_front() {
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
                Effect::Relays(call) => {
                    let relays = self.relays().await;
                    let text = to_text(&ToOwner::Relays {
                        call,
                        relays: relays.clone(),
                    });
                    for owner in &owners {
                        let _ = owner.send_with_str(&text);
                    }
                    let text = to_text(&ToCaller::Relays { call, relays });
                    for caller in callers.iter().filter(|socket| is_open(socket)) {
                        let _ = caller.send_with_str(&text);
                    }
                }
                Effect::EndRelays(_) => self.end_relays().await,
                Effect::WakeKey => {
                    let key = self.wake_key().map(|key| key.public());
                    let apple = self.apple_key().is_some();
                    let text = to_text(&ToOwner::WakeKey { key, apple });
                    for owner in &owners {
                        let _ = owner.send_with_str(&text);
                    }
                }
                Effect::Wake(token, call) => {
                    if self.wake(&token, call).await {
                        continue;
                    }
                    // Others may have come and gone while the push service answered.
                    if let Some(now) = self.mailbox(None).await? {
                        mailbox = now;
                        effects.extend(mailbox.cannot_wake(&token));
                    }
                }
                Effect::CallerIs(state) => {
                    for caller in &callers {
                        caller.serialize_attachment(Some(&state))?;
                    }
                }
            }
        }
        Ok(())
    }
}

impl MailboxObject {
    /// New relay credentials for a call, kept to be revoked once it's over; none where the service has no TURN key or Cloudflare doesn't answer.
    async fn relays(&self) -> Vec<Relay> {
        // Any left from a call whose end went unheard.
        self.end_relays().await;
        let (Ok(key), Ok(token)) = (
            self.env.secret(TURN_KEY_ID),
            self.env.secret(TURN_KEY_API_TOKEN),
        ) else {
            return Vec::new();
        };
        match self.relayed_lately().await {
            Ok(bytes) if bytes < RELAY_BUDGET => {
                console_log!(
                    "foon-mailbox: {} of TURN traffic in {BUDGET_DAYS} days",
                    gigabytes(bytes)
                );
            }
            Ok(bytes) => {
                console_error!(
                    "foon-mailbox: no relays, {} of TURN traffic in {BUDGET_DAYS} days reaches the budget of {}",
                    gigabytes(bytes),
                    gigabytes(RELAY_BUDGET)
                );
                return Vec::new();
            }
            Err(error) => {
                console_error!(
                    "foon-mailbox: no relays, the TURN traffic so far is unknown: {error}"
                );
                return Vec::new();
            }
        }
        let url = format!("{TURN_API}/{key}/credentials/generate-ice-servers");
        let body = format!(r#"{{"ttl":{RELAY_LIFE}}}"#);
        let servers = match cloudflare(&url, &token.to_string(), Some(&body)).await {
            Ok(mut response) if matches!(response.status_code(), 200 | 201) => {
                response.json::<IceServers>().await
            }
            Ok(response) => {
                console_error!(
                    "foon-mailbox: no relays, Cloudflare said {}",
                    response.status_code()
                );
                return Vec::new();
            }
            Err(error) => Err(error),
        };
        let servers = match servers {
            Ok(servers) => servers,
            Err(error) => {
                console_error!("foon-mailbox: no relays: {error}");
                return Vec::new();
            }
        };
        let relays: Vec<Relay> = servers
            .ice_servers
            .into_iter()
            .filter_map(|server| {
                Some(Relay {
                    urls: server.urls,
                    username: server.username?,
                    credential: server.credential?,
                })
            })
            .collect();
        let usernames: Vec<&str> = relays.iter().map(|relay| relay.username.as_str()).collect();
        if let Err(error) = self.state.storage().put(RELAYS, &usernames).await {
            console_error!("foon-mailbox: could not keep the relays to revoke: {error}");
        }
        relays
    }

    /// The bytes Cloudflare's TURN servers sent this account's clients in the last [`BUDGET_DAYS`], as its analytics count them.
    async fn relayed_lately(&self) -> Result<u64> {
        let account = self.env.secret(ACCOUNT_ID)?.to_string();
        let token = self.env.secret(ANALYTICS_API_TOKEN)?.to_string();
        if account.is_empty() || !account.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err("ACCOUNT_ID isn't an account ID".into());
        }
        let now = js_sys::Date::new_0();
        let from = js_sys::Date::new(&JsValue::from_f64(
            now.get_time() - BUDGET_DAYS * 86_400_000.0,
        ));
        // The analytics filter whole UTC days, so the window starts at the beginning of its first day.
        let day = |date: &js_sys::Date| String::from(date.to_iso_string())[..10].to_owned();
        let (from, to) = (day(&from), day(&now));
        let query = format!(
            r#"{{ viewer {{ accounts(filter: {{ accountTag: "{account}" }}) {{ callsTurnUsageAdaptiveGroups(limit: 1, filter: {{ date_geq: "{from}", date_leq: "{to}" }}) {{ sum {{ egressBytes }} }} }} }} }}"#
        );
        let body = serde_json::json!({ "query": query }).to_string();
        let mut response = cloudflare(GRAPHQL, &token, Some(&body)).await?;
        if response.status_code() != 200 {
            return Err(format!("the analytics said {}", response.status_code()).into());
        }
        let answer: serde_json::Value = response.json().await?;
        if let Some(errors) = answer.get("errors").filter(|errors| !errors.is_null()) {
            return Err(format!("the analytics said {errors}").into());
        }
        let groups = answer
            .pointer("/data/viewer/accounts/0/callsTurnUsageAdaptiveGroups")
            .and_then(serde_json::Value::as_array)
            .ok_or("the analytics gave no TURN traffic for the account")?;
        Ok(groups
            .iter()
            .filter_map(|group| group.pointer("/sum/egressBytes")?.as_u64())
            .sum())
    }

    /// Revokes the relay credentials given for the call that was.
    async fn end_relays(&self) {
        let Ok(Some(usernames)) = self.state.storage().get::<Vec<String>>(RELAYS).await else {
            return;
        };
        let _ = self.state.storage().delete(RELAYS).await;
        let (Ok(key), Ok(token)) = (
            self.env.secret(TURN_KEY_ID),
            self.env.secret(TURN_KEY_API_TOKEN),
        ) else {
            return;
        };
        let token = token.to_string();
        // Cloudflare's usernames are hex, so one goes into the path as it is.
        for username in usernames
            .iter()
            .filter(|username| username.bytes().all(|byte| byte.is_ascii_alphanumeric()))
        {
            let url = format!("{TURN_API}/{key}/credentials/{username}/revoke");
            match cloudflare(&url, &token, None).await {
                Ok(response) if response.status_code() == 204 => {}
                Ok(response) => console_error!(
                    "foon-mailbox: could not revoke a relay, Cloudflare said {}",
                    response.status_code()
                ),
                Err(error) => console_error!("foon-mailbox: could not revoke a relay: {error}"),
            }
        }
    }
}

impl MailboxObject {
    fn wake_key(&self) -> Option<WakeKey> {
        let key = self.env.secret(WAKE_KEY).ok()?;
        let key = WakeKey::parse(&key.to_string());
        if key.is_none() {
            console_error!("foon-mailbox: WAKE_KEY isn't a key, so phones stay asleep");
        }
        key
    }

    fn apple_key(&self) -> Option<AppleKey> {
        let secret = |name| self.env.secret(name).ok().map(|secret| secret.to_string());
        let (key, id, team) = (
            secret(APPLE_KEY)?,
            secret(APPLE_KEY_ID)?,
            secret(APPLE_TEAM_ID)?,
        );
        let key = AppleKey::parse(&key, &id, &team);
        if key.is_none() {
            console_error!("foon-mailbox: APPLE_KEY isn't a key, so iPhones stay asleep");
        }
        key
    }

    /// Wakes the phone `token` names, for `call` if one rings; false once the push service no longer knows it.
    async fn wake(&self, token: &str, call: Option<CallId>) -> bool {
        let apple = token.starts_with(APPLE);
        let knock = if apple {
            self.apple_key()
                .zip(call)
                .and_then(|(key, call)| key.knock(token, call, now()))
        } else {
            self.wake_key().map(|key| key.knock(token, now()))
        };
        let Some(knock) = knock else {
            return true;
        };
        match post(&knock).await {
            Ok((200..300, _)) => true,
            Ok((status, answer)) => {
                let why: String = answer.chars().take(200).collect();
                console_error!(
                    "foon-mailbox: a phone stays asleep, the push service said {status} {why:?}"
                );
                if apple {
                    !is_gone_at_apple(status, &answer)
                } else {
                    !is_gone(status)
                }
            }
            Err(error) => {
                console_error!("foon-mailbox: a phone stays asleep: {error}");
                true
            }
        }
    }
}

/// Posts `knock` to the push service, and gives the status and text it answers with.
async fn post(knock: &Knock) -> Result<(u16, String)> {
    let headers = Headers::new();
    for (name, value) in &knock.headers {
        headers.set(name, value)?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post).with_headers(headers);
    if !knock.body.is_empty() {
        init.with_body(Some(JsValue::from_str(&knock.body)));
    }
    let request = Request::new_with_init(&knock.url, &init)?;
    let signal = AbortSignal::from(worker::web_sys::AbortSignal::timeout_with_u32(WAKE_WAIT));
    let mut answer = Fetch::Request(request).send_with_signal(&signal).await?;
    let text = answer.text().await.unwrap_or_default();
    Ok((answer.status_code(), text))
}

fn gigabytes(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / 1e9)
}

/// Posts to Cloudflare's API, waiting at most [`TURN_WAIT`].
async fn cloudflare(url: &str, token: &str, body: Option<&str>) -> Result<Response> {
    let headers = Headers::new();
    headers.set("Authorization", &format!("Bearer {token}"))?;
    if body.is_some() {
        headers.set("Content-Type", "application/json")?;
    }
    let mut init = RequestInit::new();
    init.with_method(Method::Post)
        .with_headers(headers)
        .with_body(body.map(JsValue::from_str));
    let request = Request::new_with_init(url, &init)?;
    let signal = AbortSignal::from(worker::web_sys::AbortSignal::timeout_with_u32(TURN_WAIT));
    Fetch::Request(request).send_with_signal(&signal).await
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

    #[test]
    fn links_lead_to_the_workers_domain() {
        let wrangler = include_str!("../wrangler.toml");
        let host = call_mailbox::LINK_START
            .trim_start_matches("https://")
            .trim_end_matches('/');
        let route = format!(r#"{{ pattern = "{host}", custom_domain = true }}"#);
        assert!(wrangler.contains(&route), "{wrangler}");
    }

    #[test]
    fn the_link_page_names_what_foon_calls_things() {
        let catalog = include_str!("../../i18n/en/foon.ftl");
        for key in ["home-link-field", "home-link-copy", "home-link-copied"] {
            let words = catalog
                .lines()
                .find_map(|line| line.strip_prefix(&format!("{key} = ")))
                .unwrap_or_else(|| panic!("no {key} in foon's English strings"));
            assert!(super::LINK_PAGE.contains(words), "{key}: {words}");
        }
        assert!(super::LINK_PAGE.contains(r#"<a href="https://foon.run/">"#));
    }

    #[test]
    fn the_link_page_keeps_the_link_in_the_browser() {
        // The secret after # only reaches the clipboard: nothing loads, posts or sends.
        for sending in [
            "fetch(",
            "XMLHttpRequest",
            "sendBeacon",
            "WebSocket",
            "<form",
            "<img",
            "src=",
        ] {
            assert!(!super::LINK_PAGE.contains(sending), "{sending}");
        }
        let headers: std::collections::HashMap<_, _> =
            super::LINK_PAGE_HEADERS.into_iter().collect();
        assert!(headers["Content-Security-Policy"].starts_with("default-src 'none';"));
        assert!(headers["Content-Security-Policy"].contains("form-action 'none'"));
        assert_eq!(headers["Referrer-Policy"], "no-referrer");
    }

    #[test]
    fn iphones_open_call_links_in_foon() {
        let links: serde_json::Value = serde_json::from_str(super::APPLE_LINKS).unwrap();
        let app = links.pointer("/applinks/details/0/appIDs/0").unwrap();
        assert_eq!(app, "8EN7PJ4532.run.foon");
    }
}
