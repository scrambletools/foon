//! The camera calls send, which avb-endpointd on Linux sends from the entity that takes them while foon turns it on.

/// A camera here, by its /dev/v4l/by-id path and the name its driver gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    pub device: String,
    pub name: String,
}

/// The cameras avb-endpointd on `interface` can send, none where it runs without that.
pub fn cameras(interface: &str) -> Vec<Local> {
    #[cfg(target_os = "linux")]
    {
        linux::cameras(interface)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = interface;
        Vec::new()
    }
}

#[cfg(target_os = "linux")]
pub use linux::Camera;

#[cfg(target_os = "linux")]
mod linux {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::{self, Sender};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use avb_endpointd::{config, status};

    use super::Local;

    /// What a daemon's status lists when it sends a camera itself.
    const FEATURE: &str = "video-capture";
    /// How long a camera chosen waits for the daemon to say it runs.
    const DAEMON_WAIT: Duration = Duration::from_secs(60);
    const LOOK: Duration = Duration::from_secs(1);

    pub fn cameras(interface: &str) -> Vec<Local> {
        status::read(interface)
            .filter(knows)
            .map(|status| {
                status
                    .local_cameras
                    .into_iter()
                    .map(|camera| Local {
                        device: camera.device,
                        name: camera.card,
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    fn knows(status: &status::DaemonStatus) -> bool {
        status.features.iter().any(|feature| feature == FEATURE)
    }

    /// The holder avb-endpointd keeps the camera on for, and lets go as foon's bus name goes.
    fn holder() -> String {
        format!("dbus:{}", crate::activation::NAME)
    }

    enum Edit {
        /// Send this camera, or the first the daemon lists.
        Capture(Option<String>),
        /// Take the camera off the video output.
        Remove,
        Unmuted(bool),
    }

    /// avb-endpointd's camera on one interface, edited in order on a thread of its own.
    pub struct Camera {
        edits: Option<Sender<Edit>>,
        worker: Option<JoinHandle<()>>,
        stopping: Arc<AtomicBool>,
        unmuted: bool,
    }

    impl Camera {
        pub fn start(interface: String) -> Self {
            let (edits, received) = mpsc::channel();
            let stopping = Arc::new(AtomicBool::new(false));
            let stopped = stopping.clone();
            let worker = std::thread::Builder::new()
                .name("foon-camera".into())
                .spawn(move || {
                    for edit in received {
                        apply(&interface, &edit, &stopped);
                    }
                })
                .ok();
            Self {
                edits: Some(edits),
                worker,
                stopping,
                unmuted: false,
            }
        }

        /// Sends `device`'s camera, or the first the daemon lists with none, on as it was.
        pub fn capture(&mut self, device: Option<String>) {
            self.send(Edit::Capture(device));
            // A new device comes muted.
            if self.unmuted {
                self.send(Edit::Unmuted(true));
            }
        }

        /// Takes the camera off the video output, as foon stops taking calls there.
        pub fn remove(&mut self) {
            self.send(Edit::Remove);
            self.unmuted = false;
        }

        pub fn set_unmuted(&mut self, on: bool) {
            if on != self.unmuted {
                self.unmuted = on;
                self.send(Edit::Unmuted(on));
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

    fn apply(interface: &str, edit: &Edit, stopping: &AtomicBool) {
        let status = match edit {
            Edit::Capture(_) => running(interface, stopping),
            Edit::Remove | Edit::Unmuted(_) => status::read(interface),
        };
        let Some(status) = status else {
            return;
        };
        if !knows(&status) {
            if matches!(edit, Edit::Capture(_)) {
                eprintln!(
                    "foon: avb-endpointd on {interface} is too old to send a camera; update it"
                );
            }
            return;
        }
        let device = match edit {
            Edit::Capture(Some(device)) => Some(device.clone()),
            Edit::Capture(None) => match status.local_cameras.first() {
                Some(camera) => Some(camera.device.clone()),
                None => return,
            },
            Edit::Remove | Edit::Unmuted(_) => None,
        };
        let edited = config::edit(interface, |file| {
            file.ensure_default(config::computer_name);
            let Some(entity) = file.default_entity_mut() else {
                return;
            };
            match edit {
                Edit::Unmuted(on) => entity.set_video_unmuted(Some(&holder()), *on),
                Edit::Capture(_) | Edit::Remove => entity.set_video_capture(device.as_deref()),
            };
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
}
