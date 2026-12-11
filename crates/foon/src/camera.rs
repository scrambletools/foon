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
        plaa_media::capture::cameras()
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
    use std::sync::mpsc::{self, Sender};
    use std::thread::JoinHandle;
    use std::time::{Duration, Instant};

    use avb_endpointd::{config, status};

    use super::Local;

    /// What a daemon's status lists when it sends a camera itself.
    const FEATURE: &str = "video-capture";
    /// What it lists when an app in a call can hold its camera and shared mic off.
    const HELD_OFF: &str = "held-off";
    /// How long a camera chosen waits for the daemon to say it runs.
    const DAEMON_WAIT: Duration = Duration::from_secs(60);
    const LOOK: Duration = Duration::from_secs(1);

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
    }

    /// avb-endpointd's camera on one interface, and the holds a call puts on sharing, edited in order on a thread of its own.
    pub struct Camera {
        edits: Option<Sender<Edit>>,
        worker: Option<JoinHandle<()>>,
        stopping: Arc<AtomicBool>,
        unmuted: bool,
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

        /// Holds the camera and the shared mic off for everyone, as foon's camera is off or its mic muted in a call.
        pub fn hold_off(&mut self, camera: bool, mic: bool) {
            if self.held_off != Some((camera, mic)) {
                self.held_off = Some((camera, mic));
                self.send(Edit::HeldOff { camera, mic });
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
            if self.held_off.is_some_and(|(camera, mic)| camera || mic) {
                self.send(Edit::HeldOff {
                    camera: false,
                    mic: false,
                });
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
            Edit::Unmuted(_) | Edit::HeldOff { .. } => status::read(interface),
        };
        let Some(status) = status else {
            return;
        };
        let needs = match edit {
            Edit::HeldOff { .. } => HELD_OFF,
            _ => FEATURE,
        };
        if !lists(&status, needs) {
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
                Edit::HeldOff { camera, mic } => {
                    entity.set_video_held_off(&holder(), *camera);
                    entity.set_mic_held_off(&holder(), *mic);
                }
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
}
