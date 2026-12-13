//! Single instance on Windows: the first `foon` owns a named pipe, and a
//! later launch asks it to show its window, then exits. Pipes can't be
//! half closed, so a request is one byte, and the owner acknowledges with
//! `ok`.

use std::io::{self, Read, Write};

use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Stream, prelude::*};

const ACK: &[u8] = b"ok";
const SHOW: &[u8] = b"s";

pub enum Role {
    /// This process owns the pipe and should serve requests.
    Primary(Listener),
    /// The running foon was asked to show itself.
    Forwarded,
}

pub struct Listener {
    listener: interprocess::local_socket::Listener,
}

/// The pipe's name: one per user, and apart for development builds.
pub fn pipe_name() -> String {
    let app = if crate::paths::PRODUCTION {
        "foon"
    } else {
        "foon-dev"
    };
    let user = std::env::var("USERNAME").unwrap_or_default();
    format!("{app}-{user}-instance")
}

/// Becomes the primary instance, or asks the running one to show itself.
pub fn claim_or_forward(name: &str) -> io::Result<Role> {
    for _ in 0..2 {
        let pipe = name.to_ns_name::<GenericNamespaced>()?;
        match ListenerOptions::new().name(pipe).create_sync() {
            Ok(listener) => return Ok(Role::Primary(Listener { listener })),
            // Windows refuses a second pipe of the same name with "access is denied".
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::AddrInUse | io::ErrorKind::PermissionDenied
                ) =>
            {
                match forward(name) {
                    Ok(()) => return Ok(Role::Forwarded),
                    // The owner may have just quit, so this one takes over.
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(error),
                }
            }
            Err(error) => return Err(error),
        }
    }
    Err(io::Error::other("instance pipe keeps changing hands"))
}

fn forward(name: &str) -> io::Result<()> {
    allow_foreground();
    let mut stream = Stream::connect(name.to_ns_name::<GenericNamespaced>()?)?;
    stream.write_all(SHOW)?;
    stream.flush()?;
    let mut reply = [0; 2];
    stream.read_exact(&mut reply)?;
    if reply == ACK {
        Ok(())
    } else {
        Err(io::Error::other("running instance did not acknowledge"))
    }
}

/// Lets the running foon bring its window to the front, which Windows allows only the program in front, this launch.
#[allow(unsafe_code)]
fn allow_foreground() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{ASFW_ANY, AllowSetForegroundWindow};
    // SAFETY: takes no pointers, and failing only leaves the window behind.
    unsafe {
        AllowSetForegroundWindow(ASFW_ANY);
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
                    let mut request = [0; 1];
                    if stream.read_exact(&mut request).is_err() || request != SHOW {
                        continue;
                    }
                    on_request();
                    let _ = stream.write_all(ACK);
                    let _ = stream.flush();
                }
            })
            .expect("spawn instance listener thread");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;
    use std::time::Duration;

    #[test]
    fn second_launch_asks_the_first_to_show_itself() {
        let name = format!("foon-test-{}", std::process::id());
        let Role::Primary(listener) = claim_or_forward(&name).unwrap() else {
            panic!("first launch must be primary");
        };
        let (sender, receiver) = mpsc::channel();
        listener.spawn(move || sender.send(()).unwrap());
        for _ in 0..2 {
            assert!(matches!(claim_or_forward(&name).unwrap(), Role::Forwarded));
            receiver.recv_timeout(Duration::from_secs(2)).unwrap();
        }
    }
}
