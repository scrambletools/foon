//! The mirror: a window that shows this computer's camera to the person here alone, to check how they look, with no call and nothing sent.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, SyncSender, channel, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use iced::{Size, Task, window};
use scramble_media::capture::Camera;
use scramble_media::coded::{Coding, EncodedCamera};
use scramble_media::{LiveCodec, LiveItem, LivePicture, LiveVideo};
use tslan_av_calling::Phase;

use super::call::Shown;
use super::{Content, Foon, Message, bring_forward};
use crate::External;

/// The size the mirror opens at, as wide for its height as most cameras' pictures.
const MIRROR_WINDOW: Size = Size::new(800.0, 450.0);
/// The pictures where the camera's own can't be shown as they are: their size, the most a second, and their bits a second, plenty as none leave this computer.
const PICTURES: ((u32, u32), u32, usize) = ((1280, 720), 30, 40_000_000);
/// The pictures that wait to be shown at most; the mirror passes over the rest.
const WAITING: usize = 2;
/// How often the camera is looked at, whether it still sends.
const LOOK: Duration = Duration::from_millis(250);
/// How long a call waits for the mirror to let go of the camera.
const LETTING_GO: Duration = Duration::from_secs(2);

/// How the mirror's camera stands.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) enum Standing {
    #[default]
    Opening,
    Showing,
    /// No camera is there.
    Missing,
    /// It didn't open, or stopped, and why.
    Failed(String),
}

/// What the mirror's window shows.
pub(crate) struct Mirror {
    pub(crate) shown: Shown,
    /// None once a call took the camera.
    camera: Option<MirrorCamera>,
    /// Whether a phone is held upright, and its camera's pictures with it.
    upright: Arc<AtomicBool>,
}

impl Mirror {
    pub(crate) fn standing(&self) -> Standing {
        self.camera
            .as_ref()
            .map(MirrorCamera::standing)
            .unwrap_or_default()
    }
}

/// The camera, opened, kept and closed on a thread of its own, as opening one can take seconds; closed once this drops.
struct MirrorCamera {
    standing: Arc<Mutex<Standing>>,
    keep: Sender<()>,
    closed: Receiver<()>,
}

impl MirrorCamera {
    /// Opens the camera `pick` finds, handing its pictures to `pictures`.
    fn open(
        pick: impl FnOnce() -> Option<Camera> + Send + 'static,
        pictures: SyncSender<LiveItem>,
        upright: Arc<AtomicBool>,
    ) -> Self {
        let standing = Arc::new(Mutex::new(Standing::Opening));
        let (keep, kept) = channel();
        let (closing, closed) = channel::<()>();
        let told = standing.clone();
        let spawned = std::thread::Builder::new()
            .name("foon-mirror".into())
            .spawn(move || {
                keep_open(pick, pictures, &told, &kept, &upright);
                // The camera is closed by now.
                drop(closing);
            });
        if let Err(error) = spawned {
            tell(&standing, Standing::Failed(error.to_string()));
        }
        Self {
            standing,
            keep,
            closed,
        }
    }

    fn standing(&self) -> Standing {
        self.standing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Closes the camera, and waits until another may open it.
    fn close(self) {
        let Self { keep, closed, .. } = self;
        drop(keep);
        if closed.recv_timeout(LETTING_GO) == Err(RecvTimeoutError::Timeout) {
            eprintln!("foon: the mirror's camera is slow to close");
        }
    }
}

/// Notes how the camera stands, and has the window say so.
fn tell(standing: &Mutex<Standing>, now: Standing) {
    *standing.lock().unwrap_or_else(PoisonError::into_inner) = now;
    crate::post(External::Mirror);
}

/// Keeps the camera `pick` finds open until `kept`'s other end goes, or the camera does, and opens it anew when pictures coded here must turn with the phone.
fn keep_open(
    pick: impl FnOnce() -> Option<Camera>,
    pictures: SyncSender<LiveItem>,
    standing: &Arc<Mutex<Standing>>,
    kept: &Receiver<()>,
    upright: &AtomicBool,
) {
    let Some(camera) = pick() else {
        return tell(standing, Standing::Missing);
    };
    let first = {
        let (standing, came) = (standing.clone(), AtomicBool::new(false));
        move || {
            if !came.swap(true, Ordering::Relaxed) {
                tell(&standing, Standing::Showing);
            }
        }
    };
    let first = Arc::new(first);
    // A Mac's camera shows its pictures as it takes them, in place of those coded here, once it does.
    let as_taken = Arc::new(AtomicBool::new(false));
    let ((width, height), rate, bits) = PICTURES;
    loop {
        let coded = {
            let (pictures, first, as_taken) = (pictures.clone(), first.clone(), as_taken.clone());
            move |data: Vec<u8>, _| {
                if !as_taken.load(Ordering::Relaxed) {
                    let _ = pictures.try_send(LiveItem::Coded(LivePicture {
                        codec: LiveCodec::Mjpeg,
                        data,
                        key: true,
                        at: None,
                    }));
                    first();
                }
            }
        };
        let taken = {
            let (pictures, first, as_taken) = (pictures.clone(), first.clone(), as_taken.clone());
            move |frame| {
                as_taken.store(true, Ordering::Relaxed);
                let _ = pictures.try_send(LiveItem::Ready(frame));
                first();
            }
        };
        let stands = upright.load(Ordering::Relaxed);
        let size = if stands {
            (height, width)
        } else {
            (width, height)
        };
        let opened =
            EncodedCamera::open_showing(&camera, Coding::Mjpeg, size, rate, bits, coded, taken);
        let opened = match opened {
            Ok(opened) => opened,
            Err(error) => {
                eprintln!(
                    "foon: could not open {} for the mirror: {error}",
                    camera.name
                );
                return tell(standing, Standing::Failed(error));
            }
        };
        loop {
            if kept.recv_timeout(LOOK) != Err(RecvTimeoutError::Timeout) {
                return;
            }
            if let Some(why) = opened.ended_because() {
                return tell(standing, Standing::Failed(why));
            }
            if upright.load(Ordering::Relaxed) != stands && !as_taken.load(Ordering::Relaxed) {
                break;
            }
        }
    }
}

/// The first of `wanted` that is there, by its capture id or a path that leads to it as Settings name AVB calls' camera on Linux, else the first camera there is.
fn chosen(wanted: &[String], cameras: Vec<Camera>) -> Option<Camera> {
    let is = |camera: &Camera, id: &str| {
        camera.id == id
            || std::fs::canonicalize(id)
                .is_ok_and(|path| std::fs::canonicalize(&camera.id).is_ok_and(|own| own == path))
    };
    let named = wanted
        .iter()
        .find_map(|id| cameras.iter().find(|camera| is(camera, id)))
        .cloned();
    named.or_else(|| cameras.into_iter().next())
}

impl Foon {
    /// Whether the mirror may have the camera: no call has it, though one may ring here, as that is a time to check how one looks.
    pub(crate) fn mirror_free(&self) -> bool {
        self.shown_call()
            .is_none_or(|call| matches!(call.phase, Phase::Incoming | Phase::Ended(_)))
    }

    /// Opens the mirror, or brings it forward, trying the camera again where it failed.
    pub(crate) fn show_mirror(&mut self) -> Task<Message> {
        if !self.mirror_free() {
            return Task::none();
        }
        let showing = self.window_showing(|content| matches!(content, Content::Mirror(_)));
        if let Some(id) = showing
            && let Some(Content::Mirror(mirror)) =
                self.windows.get(&id).map(|window| &window.content)
            && matches!(mirror.standing(), Standing::Opening | Standing::Showing)
        {
            return bring_forward(id);
        }
        let mirror = Content::Mirror(Box::new(self.open_mirror()));
        if let Some(id) = showing {
            if let Some(window) = self.windows.get_mut(&id) {
                window.content = mirror;
            }
            return bring_forward(id);
        }
        let (id, opened) = self.new_window(MIRROR_WINDOW, mirror);
        Task::batch([opened, window::gain_focus(id)])
    }

    fn open_mirror(&mut self) -> Mirror {
        // The camera of the calls that are on, an internet call's first.
        let internet = self
            .settings
            .internet_camera
            .clone()
            .filter(|_| self.settings.internet_calls);
        let wanted: Vec<String> = internet
            .into_iter()
            .chain(self.settings.camera.clone())
            .collect();
        let (pictures, waiting) = sync_channel(WAITING);
        let upright = Arc::new(AtomicBool::new(self.held_upright()));
        let camera = MirrorCamera::open(
            move || chosen(&wanted, super::internet::cameras()),
            pictures,
            upright.clone(),
        );
        let pictures = LiveVideo::new(Box::new(move |timeout| {
            let picture = waiting.recv_timeout(timeout);
            if matches!(picture, Err(RecvTimeoutError::Disconnected)) {
                // The camera is gone for good: the player asks again at its own pace.
                std::thread::sleep(timeout);
            }
            picture.ok()
        }));
        let shown = self.call_player("mirror".into(), crate::fl!("mirror-title"), pictures);
        Mirror {
            shown,
            camera: Some(camera),
            upright,
        }
    }

    fn held_upright(&self) -> bool {
        self.phone_size()
            .filter(|_| super::phone::on_phone())
            .is_some_and(|size| size.height > size.width)
    }

    pub(crate) fn turn_mirror(&self) {
        let upright = self.held_upright();
        for window in self.windows.values() {
            if let Content::Mirror(mirror) = &window.content {
                mirror.upright.store(upright, Ordering::Relaxed);
            }
        }
    }

    /// Has the mirror let go of the camera, for a call to open it.
    pub(crate) fn release_mirror(&mut self) {
        for window in self.windows.values_mut() {
            if let Content::Mirror(mirror) = &mut window.content
                && let Some(camera) = mirror.camera.take()
            {
                camera.close();
            }
        }
    }

    /// Closes the mirror once a call takes the camera.
    pub(crate) fn follow_mirror(&mut self) -> Task<Message> {
        if self.mirror_free() {
            return Task::none();
        }
        self.release_mirror();
        self.close_showing(|content| matches!(content, Content::Mirror(_)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn camera(id: &str) -> Camera {
        Camera {
            input: "v4l2".to_owned(),
            id: id.to_owned(),
            name: id.to_owned(),
        }
    }

    /// FFmpeg's test picture as a camera.
    fn test_picture() -> Option<Camera> {
        Some(Camera {
            input: "lavfi".to_owned(),
            id: "testsrc2=s=640x480:r=30,realtime".to_owned(),
            name: "test".to_owned(),
        })
    }

    #[test]
    fn the_camera_settings_name_is_chosen_else_the_first() {
        let cameras = || vec![camera("a"), camera("b"), camera("c")];
        let id = |wanted: &[&str]| {
            let wanted: Vec<String> = wanted.iter().map(ToString::to_string).collect();
            chosen(&wanted, cameras()).map(|camera| camera.id)
        };
        assert_eq!(id(&[]).as_deref(), Some("a"));
        assert_eq!(id(&["c", "b"]).as_deref(), Some("c"));
        assert_eq!(id(&["gone", "b"]).as_deref(), Some("b"));
        assert_eq!(id(&["gone"]).as_deref(), Some("a"));
        assert_eq!(chosen(&["a".to_owned()], Vec::new()), None);
    }

    /// Settings name AVB calls' camera on Linux by a link to its device.
    #[cfg(unix)]
    #[test]
    fn a_camera_is_found_through_a_link_to_it() {
        let dir = std::env::temp_dir().join(format!("foon-mirror-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (device, link) = (dir.join("video2"), dir.join("by-id"));
        std::fs::write(&device, "").unwrap();
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&device, &link).unwrap();
        let device = device.to_string_lossy().into_owned();
        let found = chosen(
            &[link.to_string_lossy().into_owned()],
            vec![camera("a"), camera(&device)],
        );
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found.map(|camera| camera.id), Some(device));
    }

    #[test]
    fn the_camera_shows_until_it_is_closed() {
        let (pictures, waiting) = sync_channel(WAITING);
        let camera = MirrorCamera::open(test_picture, pictures, Arc::default());
        for _ in 0..5 {
            let picture = waiting.recv_timeout(Duration::from_secs(10)).unwrap();
            assert!(matches!(picture, LiveItem::Coded(picture) if picture.key));
        }
        assert_eq!(camera.standing(), Standing::Showing);
        camera.close();
        // Closed, not left to close: its end of the pictures is gone, past any still waiting.
        assert!(waiting.try_iter().count() <= WAITING);
        assert!(matches!(
            waiting.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        ));
    }

    #[test]
    fn no_camera_and_one_that_fails_are_told_apart() {
        let stands = |pick: fn() -> Option<Camera>| {
            let (pictures, _waiting) = sync_channel(WAITING);
            let camera = MirrorCamera::open(pick, pictures, Arc::default());
            let _ = camera.closed.recv_timeout(Duration::from_secs(10));
            camera.standing()
        };
        assert_eq!(stands(|| None), Standing::Missing);
        assert!(matches!(
            stands(|| Some(camera("/nowhere/video0"))),
            Standing::Failed(_)
        ));
    }
}
