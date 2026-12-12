//! Where mailboxes are kept between connections: a folder with a file for each, or memory when trying calls.

use std::collections::HashMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use call_mailbox::{MailboxId, Stored};

pub(crate) enum Storage {
    Memory(Mutex<HashMap<MailboxId, Stored>>),
    Files(PathBuf),
}

impl Storage {
    /// Files in `folder`, made if it is missing, or memory without one.
    pub(crate) fn open(folder: Option<PathBuf>) -> io::Result<Storage> {
        match folder {
            Some(folder) => {
                fs::create_dir_all(&folder)?;
                Ok(Storage::Files(folder))
            }
            None => Ok(Storage::Memory(Mutex::default())),
        }
    }

    /// The mailbox as kept, if anyone has claimed it.
    pub(crate) fn load(&self, mailbox: MailboxId) -> io::Result<Option<Stored>> {
        match self {
            Storage::Memory(kept) => Ok(kept
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(&mailbox)
                .cloned()),
            Storage::Files(folder) => match fs::read_to_string(file(folder, mailbox)) {
                Ok(text) => serde_json::from_str(&text)
                    .map(Some)
                    .map_err(io::Error::other),
                Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(error) => Err(error),
            },
        }
    }

    /// Keeps the mailbox whole, its file readable by this user only.
    pub(crate) fn save(&self, mailbox: MailboxId, stored: &Stored) -> io::Result<()> {
        match self {
            Storage::Memory(kept) => {
                kept.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .insert(mailbox, stored.clone());
                Ok(())
            }
            Storage::Files(folder) => {
                let path = file(folder, mailbox);
                let written = path.with_extension("json.new");
                let mut options = fs::OpenOptions::new();
                options.write(true).create(true).truncate(true);
                #[cfg(unix)]
                std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
                let mut file = options.open(&written)?;
                file.write_all(
                    serde_json::to_string(stored)
                        .map_err(io::Error::other)?
                        .as_bytes(),
                )?;
                file.sync_all()?;
                fs::rename(&written, &path)
            }
        }
    }

    /// Every mailbox kept.
    pub(crate) fn mailboxes(&self) -> io::Result<Vec<MailboxId>> {
        match self {
            Storage::Memory(kept) => Ok(kept
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .keys()
                .copied()
                .collect()),
            Storage::Files(folder) => {
                let mut mailboxes = Vec::new();
                for entry in fs::read_dir(folder)? {
                    let path = entry?.path();
                    if path
                        .extension()
                        .is_some_and(|extension| extension == "json")
                        && let Some(mailbox) = path
                            .file_stem()
                            .and_then(|stem| stem.to_str())
                            .and_then(|stem| stem.parse().ok())
                    {
                        mailboxes.push(mailbox);
                    }
                }
                Ok(mailboxes)
            }
        }
    }
}

fn file(folder: &Path, mailbox: MailboxId) -> PathBuf {
    folder.join(format!("{mailbox}.json"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use call_mailbox::{Key, Link, LinkId, Mailbox};

    fn stored() -> Stored {
        let mut stored = Mailbox::new(&Key([7; 32])).stored().clone();
        stored.links.push(Link {
            id: LinkId([3; 10]),
            expires: Some(1_800_000_000),
        });
        stored
    }

    #[test]
    fn mailboxes_go_round_their_files() {
        let folder =
            std::env::temp_dir().join(format!("mailbox-server-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        let storage = Storage::open(Some(folder.clone())).unwrap();
        let mailbox = MailboxId([1; 10]);
        assert_eq!(storage.load(mailbox).unwrap(), None);
        storage.save(mailbox, &stored()).unwrap();
        assert_eq!(storage.load(mailbox).unwrap(), Some(stored()));
        fs::write(folder.join("notes.txt"), "not a mailbox").unwrap();
        assert_eq!(storage.mailboxes().unwrap(), vec![mailbox]);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(file(&folder, mailbox))
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn mailboxes_go_round_memory() {
        let storage = Storage::open(None).unwrap();
        let mailbox = MailboxId([2; 10]);
        assert_eq!(storage.load(mailbox).unwrap(), None);
        storage.save(mailbox, &stored()).unwrap();
        assert_eq!(storage.load(mailbox).unwrap(), Some(stored()));
        assert_eq!(storage.mailboxes().unwrap(), vec![mailbox]);
    }
}
