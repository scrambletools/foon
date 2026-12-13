//! This side's own picture in a call on Linux: avb-endpointd lists the pictures its video output sends as a PipeWire camera, which foon opens, since only the daemon opens the camera itself.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::thread::JoinHandle;
use std::time::Duration;

use pipewire as pw;
use pw::spa;
use scramble_media::{LiveCodec, LiveItem, LivePicture};

/// How long the stream gets to connect.
const OPENING: Duration = Duration::from_secs(5);

/// The PipeWire node of the pictures the default entity's video output sends, as the daemon on `interface` names it.
pub fn node(interface: &str) -> Option<String> {
    node_of(&avb_endpointd::status::read(interface)?)
}

/// The node in a daemon's status, from its video output's `capture.self_view`.
fn node_of(status: &avb_endpointd::status::DaemonStatus) -> Option<String> {
    let entity = status
        .endpoints
        .iter()
        .find(|endpoint| endpoint.default)
        .or(status.endpoints.first())?;
    entity
        .streams
        .iter()
        .find_map(|stream| stream.capture.as_ref()?.self_view.clone())
}

/// The pictures of a self view node, handed on as they come, until dropped.
pub struct SelfView {
    node: String,
    quit: pw::channel::Sender<()>,
    thread: Option<JoinHandle<()>>,
    /// The pictures that came, and those handed on.
    counts: Arc<[AtomicU64; 2]>,
}

impl SelfView {
    pub fn open(node: &str, pictures: SyncSender<LiveItem>) -> Result<Self, String> {
        let (quit, quitting) = pw::channel::channel::<()>();
        let (ready, readied) = mpsc::channel();
        let counts = Arc::new([AtomicU64::new(0), AtomicU64::new(0)]);
        let thread = {
            let (node, counts) = (node.to_owned(), counts.clone());
            std::thread::Builder::new()
                .name("foon-self-view".into())
                .spawn(move || {
                    if let Err(error) = run(&node, pictures, &counts, quitting, &ready) {
                        let _ = ready.send(Err(error));
                    }
                })
                .map_err(|error| error.to_string())?
        };
        readied
            .recv_timeout(OPENING)
            .map_err(|_| "its stream did not open".to_owned())??;
        Ok(Self {
            node: node.to_owned(),
            quit,
            thread: Some(thread),
            counts,
        })
    }
}

impl Drop for SelfView {
    fn drop(&mut self) {
        let _ = self.quit.send(());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
        let [came, shown] = &*self.counts;
        eprintln!(
            "foon: this side's own picture: {} pictures came from {}, {} handed on",
            came.load(Ordering::Relaxed),
            self.node,
            shown.load(Ordering::Relaxed)
        );
    }
}

fn run(
    node: &str,
    pictures: SyncSender<LiveItem>,
    counts: &Arc<[AtomicU64; 2]>,
    quitting: pw::channel::Receiver<()>,
    ready: &mpsc::Sender<Result<(), String>>,
) -> Result<(), String> {
    pw::init();
    let failed = |error: pw::Error| error.to_string();
    let mainloop = pw::main_loop::MainLoopRc::new(None).map_err(failed)?;
    let context = pw::context::ContextRc::new(&mainloop, None).map_err(failed)?;
    let core = context.connect_rc(None).map_err(failed)?;
    let stream = pw::stream::StreamBox::new(
        &core,
        "foon-self-view",
        pw::properties::properties! {
            *pw::keys::MEDIA_TYPE => "Video",
            *pw::keys::MEDIA_CATEGORY => "Capture",
            *pw::keys::MEDIA_ROLE => "Camera",
            "target.object" => node,
            // Never another camera in its place, as the one avb-endpointd holds.
            "node.dont-fallback" => "true",
            *pw::keys::NODE_DONT_RECONNECT => "true",
        },
    )
    .map_err(failed)?;
    let counts = counts.clone();
    let _listener = stream
        .add_local_listener()
        .process(move |stream, ()| {
            let Some(mut buffer) = stream.dequeue_buffer() else {
                return;
            };
            let Some(data) = buffer.datas_mut().first_mut() else {
                return;
            };
            let (offset, size) = (data.chunk().offset() as usize, data.chunk().size() as usize);
            let Some(jpeg) = data
                .data()
                .and_then(|bytes| bytes.get(offset..offset + size))
            else {
                return;
            };
            if jpeg.is_empty() {
                return;
            }
            counts[0].fetch_add(1, Ordering::Relaxed);
            // A window behind passes pictures over.
            let handed = pictures.try_send(LiveItem::Coded(LivePicture {
                codec: LiveCodec::Mjpeg,
                data: jpeg.to_vec(),
                key: true,
                at: None,
            }));
            if handed.is_ok() {
                counts[1].fetch_add(1, Ordering::Relaxed);
            }
        })
        .register()
        .map_err(failed)?;
    let format = spa::pod::object!(
        spa::utils::SpaTypes::ObjectParamFormat,
        spa::param::ParamType::EnumFormat,
        spa::pod::property!(
            spa::param::format::FormatProperties::MediaType,
            Id,
            spa::param::format::MediaType::Video
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::MediaSubtype,
            Id,
            spa::param::format::MediaSubtype::Mjpg
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::VideoSize,
            Choice,
            Range,
            Rectangle,
            spa::utils::Rectangle {
                width: 1280,
                height: 720
            },
            spa::utils::Rectangle {
                width: 1,
                height: 1
            },
            spa::utils::Rectangle {
                width: 8192,
                height: 8192
            }
        ),
        spa::pod::property!(
            spa::param::format::FormatProperties::VideoFramerate,
            Choice,
            Range,
            Fraction,
            spa::utils::Fraction { num: 30, denom: 1 },
            spa::utils::Fraction { num: 0, denom: 1 },
            spa::utils::Fraction { num: 240, denom: 1 }
        ),
    );
    let values: Vec<u8> = spa::pod::serialize::PodSerializer::serialize(
        std::io::Cursor::new(Vec::new()),
        &spa::pod::Value::Object(format),
    )
    .map_err(|error| format!("{error:?}"))?
    .0
    .into_inner();
    let mut params = [spa::pod::Pod::from_bytes(&values).ok_or_else(|| "its format".to_owned())?];
    stream
        .connect(
            spa::utils::Direction::Input,
            None,
            pw::stream::StreamFlags::AUTOCONNECT | pw::stream::StreamFlags::MAP_BUFFERS,
            &mut params,
        )
        .map_err(failed)?;
    let looping = mainloop.clone();
    let _quit = quitting.attach(mainloop.loop_(), move |()| looping.quit());
    let _ = ready.send(Ok(()));
    mainloop.run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const STATUS: &str = r#"
pid = 1
version = "0.5.0"
features = ["video-capture", "video-self-view"]
interface = "eth0"
gptp = "grandmaster"

[[endpoint]]
entity_id = "0x0000000000000001"
name = "other"
state = "streaming"

[[endpoint.stream]]
direction = "out"
video = true
name = "Video"
channels = 0
audio = "none"
state = "streaming"

[endpoint.stream.capture]
device = "/dev/v4l/by-id/other"
state = "sending"
pictures = 1
dropped = 0
self_view = "avb-0000000000000001-self-1"

[[endpoint]]
entity_id = "0xa010a3ff70a8113f"
name = "desk"
default = true
state = "streaming"

[[endpoint.stream]]
direction = "in"
video = true
name = "Video"
channels = 0
audio = "none"
state = "unbound"

[[endpoint.stream]]
direction = "out"
video = true
name = "Video"
channels = 0
audio = "none"
state = "streaming"

[endpoint.stream.capture]
device = "/dev/v4l/by-id/desk"
state = "sending"
pictures = 258
dropped = 0
self_view = "avb-a010a3ff70a8113f-self-7"
"#;

    fn status(text: &str) -> avb_endpointd::status::DaemonStatus {
        toml::from_str(text).expect("a daemon status")
    }

    #[test]
    fn the_default_entitys_self_view_is_found() {
        assert_eq!(
            node_of(&status(STATUS)).as_deref(),
            Some("avb-a010a3ff70a8113f-self-7")
        );
    }

    #[test]
    fn a_daemon_without_self_views_has_none() {
        let older = STATUS
            .lines()
            .filter(|line| !line.starts_with("self_view"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(node_of(&status(&older)), None);
    }
}
