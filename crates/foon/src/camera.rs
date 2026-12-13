//! The camera calls send: on Linux avb-endpointd sends it from the entity that takes calls while foon turns it on, and on a Mac foon sends it itself.

/// A camera here, by its /dev/v4l/by-id path on Linux or its capture id on a Mac, and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    pub device: String,
    pub name: String,
    /// The video output calls go out on has it as its camera already.
    pub on_output: bool,
}

/// The cameras calls can send: on Linux those avb-endpointd on `interface` lists, none where it runs without that.
pub fn cameras(interface: &str) -> Vec<Local> {
    #[cfg(target_os = "linux")]
    {
        linux::cameras(interface)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = interface;
        scramble_media::capture::cameras()
            .into_iter()
            .map(|camera| Local {
                device: camera.id,
                name: camera.name,
                on_output: false,
            })
            .collect()
    }
}

#[cfg(target_os = "linux")]
pub use linux::Camera;

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant, SystemTime};

    use avb_endpointd::{config, status};

    use super::Local;

    /// What a daemon's status lists when it sends a camera itself.
    const FEATURE: &str = "video-capture";
    /// What it lists when an app in a call can hold its camera and shared mic off.
    const HELD_OFF: &str = "held-off";
    /// How long a camera chosen waits for the daemon to say it runs.
    const DAEMON_WAIT: Duration = Duration::from_secs(60);
    const LOOK: Duration = Duration::from_secs(1);
    /// The longest the camera stays held off after a call for its other side to let go of it, which takes a Mac about 3 s through a switch.
    const LETTING_GO: Duration = Duration::from_secs(10);
    /// How long after a call ends the daemon's status must be written for its listeners to count, as one written just before may not have the other side yet.
    const FRESH: Duration = Duration::from_millis(100);
    /// How often a call's other side is looked for meanwhile.
    const PARTING_LOOK: Duration = Duration::from_millis(200);

    pub fn cameras(interface: &str) -> Vec<Local> {
        let Some(status) = status::read(interface).filter(|status| lists(status, FEATURE)) else {
            return Vec::new();
        };
        let on_output = config::path(interface)
            .and_then(|path| config::load(&path).ok())
            .and_then(|file| file.default_entity().and_then(output_camera));
        status
            .local_cameras
            .into_iter()
            .map(|camera| Local {
                on_output: on_output.as_ref() == Some(&camera.device),
                device: camera.device,
                name: camera.card,
            })
            .collect()
    }

    /// The camera `entity`'s video output sends, where it has one.
    fn output_camera(entity: &config::EndpointConfig) -> Option<String> {
        entity
            .streams
            .iter()
            .find(|stream| stream.is_video_output())
            .and_then(|stream| stream.capture_device())
            .map(str::to_owned)
    }

    fn lists(status: &status::DaemonStatus, wanted: &str) -> bool {
        status.features.iter().any(|feature| feature == wanted)
    }

    /// The holder avb-endpointd keeps the camera on for, and lets go as foon's bus name goes.
    fn holder() -> String {
        format!("dbus:{}", crate::activation::NAME)
    }

    enum Edit {
        /// Send this camera, or with none the output's own, else the first the daemon lists.
        Capture(Option<String>),
        Unmuted(bool),
        /// Holds the camera and the shared mic off for everyone, or lets them go.
        HeldOff {
            camera: bool,
            mic: bool,
        },
        /// A call came under way, or ended.
        Call(bool),
    }

    /// avb-endpointd's camera on one interface, and the holds a call puts on sharing, edited in order on a thread of its own.
    pub struct Camera {
        edits: Option<Sender<Edit>>,
        worker: Option<JoinHandle<()>>,
        stopping: Arc<AtomicBool>,
        unmuted: bool,
        in_call: bool,
        /// None until first set, so a foon starting lets go of what one before it held.
        held_off: Option<(bool, bool)>,
    }

    impl Camera {
        pub fn start(interface: String) -> Self {
            let (edits, received) = mpsc::channel();
            let stopping = Arc::new(AtomicBool::new(false));
            let stopped = stopping.clone();
            let worker = std::thread::Builder::new()
                .name("foon-camera".into())
                .spawn(move || work(&interface, &received, &stopped))
                .ok();
            Self {
                edits: Some(edits),
                worker,
                stopping,
                unmuted: false,
                in_call: false,
                held_off: None,
            }
        }

        /// Sends `device`'s camera, or with none the one the output has, else the first the daemon lists; on as it was.
        pub fn capture(&mut self, device: Option<String>) {
            self.send(Edit::Capture(device));
            // A new device comes muted.
            if self.unmuted {
                self.send(Edit::Unmuted(true));
            }
        }

        pub fn set_unmuted(&mut self, on: bool) {
            if on != self.unmuted {
                self.unmuted = on;
                self.send(Edit::Unmuted(on));
            }
        }

        /// Holds the camera and the shared mic off for everyone as a call has foon's camera off or its mic muted, and the camera as it ends until its other side lets go.
        pub fn follow_call(&mut self, in_call: bool, camera_off: bool, muted: bool) {
            if in_call != self.in_call {
                self.in_call = in_call;
                self.send(Edit::Call(in_call));
            }
            let held = (in_call && camera_off, in_call && muted);
            if self.held_off != Some(held) {
                self.held_off = Some(held);
                self.send(Edit::HeldOff {
                    camera: held.0,
                    mic: held.1,
                });
            }
        }

        fn send(&self, edit: Edit) {
            if let Some(edits) = &self.edits {
                let _ = edits.send(edit);
            }
        }
    }

    impl Drop for Camera {
        fn drop(&mut self) {
            if self.unmuted {
                self.send(Edit::Unmuted(false));
            }
            self.stopping.store(true, Ordering::Release);
            self.edits = None;
            if let Some(worker) = self.worker.take() {
                let _ = worker.join();
            }
        }
    }

    /// Edits the daemon's camera as asked, and follows the holds meanwhile, letting them go as foon stops.
    fn work(interface: &str, received: &Receiver<Edit>, stopping: &AtomicBool) {
        let mut holds = Holds::default();
        loop {
            let edit = if holds.parting.is_some() {
                match received.recv_timeout(PARTING_LOOK) {
                    Ok(edit) => Some(edit),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            } else {
                match received.recv() {
                    Ok(edit) => Some(edit),
                    Err(_) => break,
                }
            };
            match edit {
                Some(Edit::HeldOff { camera, mic }) => holds.wanted = (camera, mic),
                Some(Edit::Call(true)) => holds.parting = None,
                Some(Edit::Call(false)) => {
                    holds.parting = Some(Parting {
                        since: Instant::now(),
                        after: SystemTime::now() + FRESH,
                        most: 0,
                    });
                }
                Some(edit) => apply(interface, &edit, stopping),
                None => {}
            }
            holds.follow(interface);
        }
        holds.wanted = (false, false);
        holds.parting = None;
        holds.follow(interface);
    }

    /// The holds foon has the daemon keep, and those it asks for.
    #[derive(Default)]
    struct Holds {
        /// The camera and the mic held off as the call asks.
        wanted: (bool, bool),
        /// After a call, until its other side lets go of the camera.
        parting: Option<Parting>,
        /// As the daemon was last told, none before the first.
        told: Option<(bool, bool)>,
    }

    /// A call that ended, its other side still maybe having the camera.
    #[derive(Debug, PartialEq)]
    struct Parting {
        since: Instant,
        /// When the daemon's status is new enough to count.
        after: SystemTime,
        /// The most listeners the camera had since, as the daemon said.
        most: u16,
    }

    /// The listeners ready for the camera, as the daemon's status said, and when it was written.
    #[derive(Clone, Copy)]
    struct Seen {
        ready: u16,
        written: SystemTime,
    }

    impl Holds {
        /// The camera and the mic to hold off, the daemon having said `seen` by `now`, and past a call the camera stays held until a status written since has fewer listeners than it had, or none.
        fn holding(&mut self, seen: Option<Seen>, now: Instant) -> (bool, bool) {
            if let Some(parting) = &mut self.parting {
                if let Some(seen) = seen {
                    parting.most = parting.most.max(seen.ready);
                }
                let gone = seen.is_some_and(|seen| {
                    seen.written >= parting.after && seen.ready < parting.most.max(1)
                });
                if gone || now.saturating_duration_since(parting.since) >= LETTING_GO {
                    self.parting = None;
                }
            }
            (self.wanted.0 || self.parting.is_some(), self.wanted.1)
        }

        fn follow(&mut self, interface: &str) {
            let seen = if self.parting.is_some() {
                camera_listeners(interface)
            } else {
                None
            };
            let holding = self.holding(seen, Instant::now());
            if self.told != Some(holding) && tell_holds(interface, holding) {
                self.told = Some(holding);
            }
        }
    }

    /// How many listeners are ready for the default entity's camera, as the daemon on `interface` says, and when it said so.
    fn camera_listeners(interface: &str) -> Option<Seen> {
        let written = std::fs::metadata(status::status_path(interface)?)
            .and_then(|file| file.modified())
            .ok()?;
        let status = status::read(interface)?;
        let entity = status
            .endpoints
            .iter()
            .find(|endpoint| endpoint.default)
            .or(status.endpoints.first())?;
        entity
            .streams
            .iter()
            .find(|stream| stream.video && stream.direction == config::Direction::Out)?
            .talker
            .as_ref()
            .map(|talker| Seen {
                ready: talker.ready,
                written,
            })
    }

    /// Has the daemon on `interface` hold the camera and the shared mic off, or not, false where it could not be read.
    fn tell_holds(interface: &str, (camera, mic): (bool, bool)) -> bool {
        let Some(status) = status::read(interface) else {
            return false;
        };
        if !lists(&status, HELD_OFF) {
            return true;
        }
        let edited = config::edit(interface, |file| {
            if let Some(entity) = file.default_entity_mut() {
                entity.set_video_held_off(&holder(), camera);
                entity.set_mic_held_off(&holder(), mic);
            }
        });
        if let Err(error) = edited {
            eprintln!("foon: could not hold sharing off on {interface}: {error}");
        }
        true
    }

    fn apply(interface: &str, edit: &Edit, stopping: &AtomicBool) {
        let status = match edit {
            Edit::Capture(_) => running(interface, stopping),
            _ => status::read(interface),
        };
        let Some(status) = status else {
            return;
        };
        if !lists(&status, FEATURE) {
            if matches!(edit, Edit::Capture(_)) {
                eprintln!(
                    "foon: avb-endpointd on {interface} is too old to send a camera; update it"
                );
            }
            return;
        }
        let first = status
            .local_cameras
            .first()
            .map(|camera| camera.device.clone());
        let edited = config::edit(interface, |file| {
            file.ensure_default(config::computer_name);
            let Some(entity) = file.default_entity_mut() else {
                return;
            };
            match edit {
                Edit::Unmuted(on) => {
                    entity.set_video_unmuted(Some(&holder()), *on);
                }
                Edit::HeldOff { .. } | Edit::Call(_) => {}
                // Another camera clears the output's holders, so the one it has stays unless Settings names another.
                Edit::Capture(device) => {
                    if let Some(device) = device.clone().or_else(|| output_camera(entity)).or(first)
                    {
                        entity.set_video_capture(Some(&device));
                    }
                }
            }
        });
        if let Err(error) = edited {
            eprintln!("foon: could not set the camera of avb-endpointd on {interface}: {error}");
        }
    }

    /// What the daemon on `interface` says, waiting a while for it to start.
    fn running(interface: &str, stopping: &AtomicBool) -> Option<status::DaemonStatus> {
        let since = Instant::now();
        loop {
            if let Some(status) = status::read(interface) {
                return Some(status);
            }
            if since.elapsed() > DAEMON_WAIT || stopping.load(Ordering::Acquire) {
                return None;
            }
            std::thread::sleep(LOOK);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn the_camera_stays_held_after_a_call_until_its_other_side_lets_go() {
            let start = Instant::now();
            let ended = SystemTime::now();
            let parting = || Parting {
                since: start,
                after: ended + FRESH,
                most: 0,
            };
            let seen = |ready, after: u64| {
                Some(Seen {
                    ready,
                    written: ended + Duration::from_millis(after),
                })
            };
            let soon = start + Duration::from_secs(1);
            let mut holds = Holds {
                wanted: (false, true),
                ..Holds::default()
            };
            assert_eq!(holds.holding(None, start), (false, true));
            // The call ends with two listeners: the other side and a viewer.
            holds.wanted = (false, false);
            holds.parting = Some(parting());
            assert_eq!(holds.holding(seen(2, 0), soon), (true, false));
            assert_eq!(holds.holding(seen(2, 2000), soon), (true, false));
            assert_eq!(holds.holding(seen(1, 4000), soon), (false, false));
            assert_eq!(holds.parting, None);
            // A status written as the call ended may not have the other side yet.
            holds.parting = Some(parting());
            assert_eq!(holds.holding(seen(0, 50), soon), (true, false));
            assert_eq!(holds.holding(seen(1, 2000), soon), (true, false));
            assert_eq!(holds.holding(seen(0, 4000), soon), (false, false));
            // With no one listening, the first status written since will do.
            holds.parting = Some(parting());
            assert_eq!(holds.holding(seen(0, 2000), soon), (false, false));
            // One that never lets go is waited for only so long, as is a daemon that can't say.
            holds.parting = Some(parting());
            assert_eq!(holds.holding(seen(1, 2000), soon), (true, false));
            assert_eq!(holds.holding(None, soon), (true, false));
            assert_eq!(holds.holding(None, start + LETTING_GO), (false, false));
            // A camera off in the call stays held as it ends.
            holds.wanted = (true, false);
            holds.parting = Some(parting());
            assert_eq!(holds.holding(seen(0, 2000), soon), (true, false));
        }
    }
}
