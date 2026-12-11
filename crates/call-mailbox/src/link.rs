//! Call links, and the paths the service answers at.

use std::fmt;

use crate::id::{Key, LinkId, MailboxId, Secret};

/// How every call link starts.
pub const LINK_START: &str = "https://foon.run/call/";

/// A call link: `https://foon.run/call/<mailbox>.<link>#<secret>`, the secret after `#` staying in the app or browser.
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct CallLink {
    pub mailbox: MailboxId,
    pub link: LinkId,
    pub secret: Secret,
}

impl CallLink {
    /// A link as pasted, with any space around it, or `None` if it is not one.
    pub fn parse(text: &str) -> Option<CallLink> {
        let text = text.trim();
        let (start, rest) = text.split_at_checked(LINK_START.len())?;
        if !start.eq_ignore_ascii_case(LINK_START) {
            return None;
        }
        let (path, secret) = rest.split_once('#')?;
        let path = path.split('?').next().unwrap_or(path).trim_end_matches('/');
        let (mailbox, link) = path.split_once('.')?;
        Some(CallLink {
            mailbox: mailbox.parse().ok()?,
            link: link.parse().ok()?,
            secret: secret.parse().ok()?,
        })
    }

    /// The path that rings the link's maker, without the secret.
    pub fn caller_path(&self) -> String {
        format!("/call/{}.{}", self.mailbox, self.link)
    }
}

impl fmt::Display for CallLink {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{LINK_START}{}.{}#{}",
            self.mailbox, self.link, self.secret
        )
    }
}

impl fmt::Debug for CallLink {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "CallLink({}.{}#..)", self.mailbox, self.link)
    }
}

/// The path a POST makes a new mailbox at, answered with a [`NewMailbox`](crate::NewMailbox).
pub const NEW_MAILBOX_PATH: &str = "/mailbox";

/// The path of the WebSocket that opens a mailbox to its owner, with the key as a bearer.
pub fn owner_path(mailbox: MailboxId) -> String {
    format!("{NEW_MAILBOX_PATH}/{mailbox}")
}

/// What a request to the service asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// A POST that makes a mailbox.
    NewMailbox,
    /// The owner's WebSocket to its mailbox.
    Owner(MailboxId),
    /// A caller's WebSocket, which rings the maker of the link.
    Caller(MailboxId, LinkId),
}

impl Route {
    /// The route for a request's method and path, or `None` for one the service does not answer.
    pub fn of(post: bool, path: &str) -> Option<Route> {
        if post {
            return (path == NEW_MAILBOX_PATH).then_some(Route::NewMailbox);
        }
        if let Some(mailbox) = path.strip_prefix("/mailbox/") {
            return mailbox.parse().ok().map(Route::Owner);
        }
        let (mailbox, link) = path.strip_prefix("/call/")?.split_once('.')?;
        Some(Route::Caller(mailbox.parse().ok()?, link.parse().ok()?))
    }

    /// The mailbox a request goes to, once made.
    pub fn mailbox(&self) -> Option<MailboxId> {
        match self {
            Route::NewMailbox => None,
            Route::Owner(mailbox) | Route::Caller(mailbox, _) => Some(*mailbox),
        }
    }
}

/// What the service answers a new mailbox's POST with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct NewMailbox {
    pub mailbox: MailboxId,
    pub key: Key,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn link() -> CallLink {
        CallLink {
            mailbox: MailboxId([1; 10]),
            link: LinkId([2; 10]),
            secret: Secret([3; 16]),
        }
    }

    #[test]
    fn links_go_round() {
        let text = link().to_string();
        assert!(text.starts_with(LINK_START));
        assert_eq!(text.len(), LINK_START.len() + 16 + 1 + 16 + 1 + 26);
        assert_eq!(CallLink::parse(&text), Some(link()));
    }

    #[test]
    fn links_take_space_case_a_slash_and_a_query() {
        let text = link().to_string();
        assert_eq!(CallLink::parse(&format!("  {text}\n")), Some(link()));
        assert_eq!(
            CallLink::parse(&text.replacen("https://foon.run", "HTTPS://FOON.RUN", 1)),
            Some(link())
        );
        let (path, secret) = text.split_once('#').unwrap();
        assert_eq!(
            CallLink::parse(&format!("{path}/?from=chat#{secret}")),
            Some(link())
        );
    }

    #[test]
    fn other_text_is_no_link() {
        let text = link().to_string();
        assert_eq!(CallLink::parse(text.split('#').next().unwrap()), None);
        assert_eq!(CallLink::parse(&text.replace("foon.run", "plaa.run")), None);
        assert_eq!(CallLink::parse(&text.replace("https:", "http:")), None);
        assert_eq!(CallLink::parse(""), None);
        assert_eq!(CallLink::parse("https://foon.run/call/"), None);
    }

    #[test]
    fn the_secret_stays_out_of_paths_and_debug() {
        let secret = link().secret.to_string();
        assert!(!link().caller_path().contains(&secret));
        assert!(!format!("{:?}", link()).contains(&secret));
    }

    #[test]
    fn routes() {
        let link = link();
        assert_eq!(Route::of(true, NEW_MAILBOX_PATH), Some(Route::NewMailbox));
        assert_eq!(Route::of(false, NEW_MAILBOX_PATH), None);
        assert_eq!(
            Route::of(false, &owner_path(link.mailbox)),
            Some(Route::Owner(link.mailbox))
        );
        assert_eq!(
            Route::of(false, &link.caller_path()),
            Some(Route::Caller(link.mailbox, link.link))
        );
        assert_eq!(Route::of(true, &link.caller_path()), None);
        assert_eq!(Route::of(false, "/call/nothing"), None);
        assert_eq!(Route::of(false, "/"), None);
    }
}
