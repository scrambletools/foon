//! Single instance: the first `foon` owns a Unix socket, and a later
//! launch asks it to show its window, then exits. The owner acknowledges
//! with `ok`.

use std::fs;
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::time::Duration;

const ACK: &[u8] = b"ok";
const FORWARD_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_REQUEST: u64 = 4096;

pub const SOCKET_NAME: &str = "instance.sock";

pub enum Role {
    /// This process owns the socket and should serve requests.
    Primary(Listener),
    /// The running foon was asked to show itself.
    Forwarded,
}

pub struct Listener {
    listener: UnixListener,
}

/// Becomes the primary instance, or asks the running one to show itself.
pub fn claim_or_forward(socket: &Path) -> io::Result<Role> {
    if let Some(dir) = socket.parent() {
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(dir)?;
    }
    for _ in 0..2 {
        match UnixListener::bind(socket) {
            Ok(listener) => {
                fs::set_permissions(socket, fs::Permissions::from_mode(0o600))?;
                return Ok(Role::Primary(Listener { listener }));
            }
            Err(error) if error.kind() == io::ErrorKind::AddrInUse => match forward(socket) {
                Ok(()) => return Ok(Role::Forwarded),
                Err(error) if is_stale(&error) => fs::remove_file(socket)?,
                Err(error) => return Err(error),
            },
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("instance socket keeps reappearing"))
}

fn is_stale(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::ConnectionRefused | io::ErrorKind::NotFound
    )
}

fn forward(socket: &Path) -> io::Result<()> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(FORWARD_TIMEOUT))?;
    stream.set_write_timeout(Some(FORWARD_TIMEOUT))?;
    stream.shutdown(std::net::Shutdown::Write)?;
    let mut reply = Vec::new();
    stream.read_to_end(&mut reply)?;
    if reply == ACK {
        Ok(())
    } else {
        Err(io::Error::other("running instance did not acknowledge"))
    }
}

impl Listener {
    /// Serves requests on a background thread, calling `on_request` for each.
    pub fn spawn(self, on_request: impl Fn() + Send + 'static) {
        std::thread::Builder::new()
            .name("foon-instance".into())
            .spawn(move || {
                for stream in self.listener.incoming() {
                    let Ok(mut stream) = stream else { continue };
                    let _ = stream.set_read_timeout(Some(FORWARD_TIMEOUT));
                    let mut request = Vec::new();
                    if (&mut stream)
                        .take(MAX_REQUEST)
                        .read_to_end(&mut request)
                        .is_err()
                    {
                        continue;
                    }
                    on_request();
                    let _ = stream.write_all(ACK);
                }
            })
            .expect("spawn instance listener thread");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::mpsc;

    fn socket_in(dir: &tempfile::TempDir) -> PathBuf {
        dir.path().join("foon").join(SOCKET_NAME)
    }

    #[test]
    fn second_launch_asks_the_first_to_show_itself() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let Role::Primary(listener) = claim_or_forward(&socket).unwrap() else {
            panic!("first launch must be primary");
        };
        let (sender, receiver) = mpsc::channel();
        listener.spawn(move || sender.send(()).unwrap());
        assert!(matches!(
            claim_or_forward(&socket).unwrap(),
            Role::Forwarded
        ));
        receiver.recv_timeout(Duration::from_secs(2)).unwrap();
    }

    #[test]
    fn stale_socket_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        fs::create_dir_all(socket.parent().unwrap()).unwrap();
        drop(UnixListener::bind(&socket).unwrap());
        assert!(socket.exists(), "socket file outlives its listener");
        assert!(matches!(
            claim_or_forward(&socket).unwrap(),
            Role::Primary(_)
        ));
    }

    #[test]
    fn socket_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let socket = socket_in(&dir);
        let _role = claim_or_forward(&socket).unwrap();
        let mode = fs::metadata(&socket).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
        let dir_mode = fs::metadata(socket.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(dir_mode, 0o700);
    }
}
