//! What this computer keeps of its mailboxes: each one's key, and the links it made with their secrets.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

use call_mailbox::{Key, LinkId, MailboxId, Secret};
use serde::{Deserialize, Serialize};

/// The store's file, as JSON.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Store {
    #[serde(default)]
    pub(crate) mailboxes: Vec<Kept>,
}

/// A mailbox on one service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Kept {
    pub(crate) service: String,
    pub(crate) mailbox: MailboxId,
    pub(crate) key: Key,
    #[serde(default)]
    pub(crate) links: Vec<KeptLink>,
}

/// A link this computer made, with its secret, when it expires, if it does, and whether its callers are asked to let a preview run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct KeptLink {
    pub(crate) id: LinkId,
    pub(crate) secret: Secret,
    pub(crate) expires: Option<u64>,
    #[serde(default)]
    pub(crate) previews: bool,
}

impl Store {
    /// The store at `path`, empty if there is none yet.
    pub(crate) fn load(path: &Path) -> io::Result<Store> {
        match fs::read_to_string(path) {
            Ok(text) => serde_json::from_str(&text).map_err(io::Error::other),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Store::default()),
            Err(error) => Err(error),
        }
    }

    /// Writes the store to `path` whole, readable by this user only.
    pub(crate) fn save(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut written = path.as_os_str().to_owned();
        written.push(".new");
        let written = Path::new(&written);
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(written)?;
        file.write_all(
            serde_json::to_string_pretty(self)
                .map_err(io::Error::other)?
                .as_bytes(),
        )?;
        file.sync_all()?;
        fs::rename(written, path)
    }

    /// The mailbox kept for `service`.
    pub(crate) fn kept(&self, service: &str) -> Option<&Kept> {
        self.mailboxes.iter().find(|kept| kept.service == service)
    }

    pub(crate) fn kept_mut(&mut self, service: &str) -> Option<&mut Kept> {
        self.mailboxes
            .iter_mut()
            .find(|kept| kept.service == service)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store() -> Store {
        Store {
            mailboxes: vec![Kept {
                service: "https://calls.foon.run".into(),
                mailbox: MailboxId([1; 10]),
                key: Key([2; 32]),
                links: vec![KeptLink {
                    id: LinkId([3; 10]),
                    secret: Secret([4; 16]),
                    expires: Some(1_800_000_000),
                    previews: true,
                }],
            }],
        }
    }

    #[test]
    fn a_store_goes_round_its_file() {
        let folder =
            std::env::temp_dir().join(format!("internet-calling-store-{}", std::process::id()));
        let path = folder.join("calls.json");
        assert_eq!(Store::load(&path).unwrap(), Store::default());
        store().save(&path).unwrap();
        assert_eq!(Store::load(&path).unwrap(), store());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_mailbox_is_kept_per_service() {
        let mut store = store();
        assert!(store.kept("https://calls.foon.run").is_some());
        assert!(store.kept("http://127.0.0.1:8787").is_none());
        store
            .kept_mut("https://calls.foon.run")
            .unwrap()
            .links
            .clear();
        assert!(store.mailboxes[0].links.is_empty());
    }
}
