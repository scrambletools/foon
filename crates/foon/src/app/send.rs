//! A Mac's camera in a call: coded here, through AVFoundation and VideoToolbox, or raw, and sent from avb-media's own entity while the other side takes it.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use avb_media::StreamFormat;
use avb_media::video::send::{Picture, Sending};
use avb_media::video::{Codec, Packing, raw_format, rvf, video_format};
use scramble_media::coded::{Coding, EncodedCamera};
use scramble_media::{LiveCodec, LiveItem, LivePicture, LiveRaw, Matrix, Sampling};

use super::Foon;
use super::timing::{PICTURE_LATENCY, Timing};

/// The most pictures a second sent.
const MOST_RATE: u32 = 30;
/// The size and bits a second of the H.264 foon codes.
const H264_HERE: ((u32, u32), usize) = ((1280, 720), 4_000_000);
/// The MJPEG foon codes at 720p, which every call endpoint takes, and its bits a second; another size gets bits for its area.
const MJPEG_HERE: ((u32, u32), usize) = ((1280, 720), 20_000_000);
/// The RFC 2435 type of the JPEGs foon codes: 1, 4:2:0.
const MJPEG_HERE_KIND: u8 = 1;

/// A camera being sent; the camera closes before the sending stops.
pub(crate) struct VideoSending {
    format: StreamFormat,
    camera: EncodedCamera,
    sending: Sending,
    timing: Arc<Mutex<Timing>>,
    /// The camera's id and the pictures' coding, which the latency they were timed at is kept by.
    timed_as: (String, Coding),
    /// The latency this side's pictures asked to go with.
    latency: Duration,
    /// The latency the camera's pictures need was first timed.
    latency_timed: bool,
}

impl Drop for VideoSending {
    fn drop(&mut self) {
        let [pictures, frames, dropped, late, failed] = self.sending.counts().read();
        let why = self
            .camera
            .ended_because()
            .map(|why| format!(", {why}"))
            .unwrap_or_default();
        eprintln!(
            "foon: sent {pictures} pictures in {frames} frames, \
             {dropped} dropped, {late} late, {failed} frames failed{why}"
        );
        eprintln!("foon: {}", lock(&self.timing).told());
    }
}

fn lock(timing: &Mutex<Timing>) -> std::sync::MutexGuard<'_, Timing> {
    timing.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The camera named `wanted`, or the first there is.
fn camera_named(wanted: Option<&str>) -> Option<scramble_media::capture::Camera> {
    let cameras = scramble_media::capture::cameras();
    let named = wanted.and_then(|id| cameras.iter().find(|camera| camera.id == id));
    named.or(cameras.first()).cloned()
}

/// A development build's `--camera-test SECONDS`: the camera calls send, coded as a call codes it in each format for that long with nothing sent, and how long its pictures took; whether it opened.
pub fn camera_test(seconds: u64) -> bool {
    let wanted = crate::paths::APP
        .config_file()
        .and_then(|path| scramble_system::settings::load::<crate::settings::Settings>(&path).ok())
        .and_then(|settings| settings.camera);
    let Some(camera) = camera_named(wanted.as_deref()) else {
        eprintln!("foon: camera test: no camera");
        return false;
    };
    let formats = [
        avb_media::video::cvf::h264_format(),
        avb_media::video::cvf::mjpeg_format(MJPEG_HERE_KIND, MJPEG_HERE.0.0, MJPEG_HERE.0.1),
    ];
    let raw = rvf::rate_code(30).map(|rate| rvf::basic_format(320, 240, rate));
    for format in formats.into_iter().chain(raw) {
        let Some((coding, size, bits)) = coded_here(format) else {
            continue;
        };
        let timing = Arc::new(Mutex::new(Timing::new(PICTURE_LATENCY)));
        let picture = {
            let timing = timing.clone();
            move |data: Vec<u8>, at| lock(&timing).coded(at, Instant::now(), data.len())
        };
        let shown = {
            let timing = timing.clone();
            move |_| lock(&timing).shown(Instant::now())
        };
        match EncodedCamera::open_showing(&camera, coding, size, MOST_RATE, bits, picture, shown) {
            Ok(opened) => {
                std::thread::sleep(Duration::from_secs(seconds));
                let why = opened.ended_because();
                drop(opened);
                let timing = lock(&timing);
                let latency = timing
                    .picture_latency(coding != Coding::Raw)
                    .map(|latency| format!(", {:.1} ms from capture", latency.as_secs_f64() * 1e3))
                    .unwrap_or_default();
                eprintln!(
                    "foon: camera test, {} as {coding:?} at {}x{}{latency}: {}{}",
                    camera.name,
                    size.0,
                    size.1,
                    timing.told(),
                    why.map(|why| format!("; {why}")).unwrap_or_default()
                );
            }
            Err(error) => {
                eprintln!("foon: camera test: could not open {}: {error}", camera.name);
                return false;
            }
        }
    }
    true
}

impl Foon {
    /// The camera calls send: the one Settings names, or the first there is.
    fn sent_camera(&self) -> Option<scramble_media::capture::Camera> {
        camera_named(self.settings.camera.as_deref())
    }

    /// Sends the camera while a call is under way or the preview of one rung from here runs, its camera is on and the other side takes it, in the format it chose.
    pub(crate) fn follow_sending(&mut self) {
        if !self.avb_sends() {
            self.sent_format = None;
        }
        let wanted = (self.avb_sends() && !self.call_camera_off)
            .then_some(self.avb_snapshot.video_output.as_ref())
            .flatten()
            .filter(|talker| talker.listeners > 0)
            .map(|talker| talker.format);
        let Some(format) = wanted else {
            self.video_sending = None;
            return;
        };
        if let Some(sending) = &mut self.video_sending
            && sending.format == format
        {
            // What the pictures need is kept for the next call; this one keeps the latency it started with (BV-15).
            let (id, coding) = &sending.timed_as;
            let timed = lock(&sending.timing).picture_latency(*coding != Coding::Raw);
            if let Some(timed) = timed
                && self.picture_latencies.set(id, named(*coding), timed)
            {
                if !sending.latency_timed {
                    sending.latency_timed = true;
                    eprintln!(
                        "foon: this side's pictures need {:.1} ms from capture, sent with {:.1}; the next call goes with what they need",
                        timed.as_secs_f64() * 1e3,
                        sending.latency.as_secs_f64() * 1e3
                    );
                }
                if let Some(path) = crate::paths::picture_latencies()
                    && let Err(error) = self.picture_latencies.save_to(&path)
                {
                    eprintln!("foon: could not keep the pictures' latency: {error}");
                }
            }
            return;
        }
        self.video_sending = None;
        let Some((coding, size, bits)) = coded_here(format) else {
            eprintln!("foon: no coding of {format:?} to send");
            return;
        };
        let Some(camera) = self.sent_camera() else {
            return;
        };
        let sending = match self.avb.as_ref().map(avb_media::Network::send_video) {
            Some(Ok(sending)) => sending,
            Some(Err(error)) => {
                eprintln!("foon: could not send video: {error}");
                return;
            }
            None => return,
        };
        let sink = sending.sink();
        let previews = self.call_previews();
        let codec = match coding {
            Coding::Mjpeg => Some(LiveCodec::Mjpeg),
            Coding::H264 => Some(LiveCodec::H264),
            Coding::Raw => None,
        };
        // The latency this camera's pictures were last timed at, or the usual one, told before the camera starts so its first picture goes with it (BV-15).
        let timed_as = (camera.id.clone(), coding);
        let latency = self.picture_latencies.get(&timed_as.0, named(coding));
        // The call keeps the first it is told while its pictures' stream lasts, the camera turned off and on included; a stream in another format starts over.
        let again = self.sent_format.is_some_and(|sent| sent != format);
        self.sent_format = Some(format);
        if let Some(calling) = &self.calling {
            if again {
                calling.restart_picture_latency(latency);
            } else {
                calling.set_picture_latency(latency);
            }
        }
        // The camera shows its own pictures as it takes them, in place of those it sends, once it does.
        let shows = Arc::new(AtomicBool::new(false));
        let timing = Arc::new(Mutex::new(Timing::new(latency)));
        let picture = {
            let (previews, shows, timing) = (previews.clone(), shows.clone(), timing.clone());
            move |data: Vec<u8>, at| {
                // Raw lines go out across a frame period, not at the reservation's rate.
                let octets = if codec.is_some() { data.len() } else { 0 };
                lock(&timing).coded(at, Instant::now(), octets);
                if !shows.load(Ordering::Relaxed) {
                    let preview = match codec {
                        Some(codec) => LiveItem::Coded(LivePicture {
                            codec,
                            key: codec == LiveCodec::Mjpeg || h264_key(&data),
                            data: data.clone(),
                            at: None,
                        }),
                        None => LiveItem::Raw(uyvy_planes(&data, size)),
                    };
                    let _ = previews.try_send(preview);
                }
                sink.send(Picture::new(data, at));
            }
        };
        let shown = {
            let timing = timing.clone();
            move |frame| {
                lock(&timing).shown(Instant::now());
                shows.store(true, Ordering::Relaxed);
                let _ = previews.try_send(LiveItem::Ready(frame));
            }
        };
        match EncodedCamera::open_showing(&camera, coding, size, MOST_RATE, bits, picture, shown) {
            Ok(opened) => {
                eprintln!(
                    "foon: sending {} as {coding:?} at {}x{}, {MOST_RATE} a second, {:.1} ms from capture",
                    camera.name,
                    size.0,
                    size.1,
                    latency.as_secs_f64() * 1e3
                );
                self.video_sending = Some(VideoSending {
                    format,
                    camera: opened,
                    sending,
                    timing,
                    timed_as,
                    latency,
                    latency_timed: false,
                });
                self.follow_call_media();
            }
            Err(error) => eprintln!("foon: could not open {} to send it: {error}", camera.name),
        }
    }

    /// Where the pictures sent go for the call's window to show this side's own, which it shows from now on.
    fn call_previews(&mut self) -> SyncSender<LiveItem> {
        let (previews, taken) = sync_channel(2);
        self.show_own(taken);
        previews
    }
}

/// The name a coding's latencies are kept by.
fn named(coding: Coding) -> &'static str {
    match coding {
        Coding::H264 => "h264",
        Coding::Mjpeg => "mjpeg",
        Coding::Raw => "raw",
    }
}

/// How foon codes `format`: H.264 at [`H264_HERE`], MJPEG of its own type at the format's size with bits for its area, or raw 4:2:2 at the format's size; none for another.
fn coded_here(format: StreamFormat) -> Option<(Coding, (u32, u32), usize)> {
    if let Some(raw) = raw_format(format) {
        let size = (u32::from(raw.width), u32::from(raw.height));
        return (raw.packing() == Some(Packing::Uyvy)).then_some((Coding::Raw, size, 0));
    }
    let video = video_format(format)?;
    match (video.codec, video.size) {
        (Codec::H264, _) => Some((Coding::H264, H264_HERE.0, H264_HERE.1)),
        (Codec::Mjpeg, Some(size)) if mjpeg_kind(format) == MJPEG_HERE_KIND => {
            let ((width, height), bits) = MJPEG_HERE;
            let area = |(width, height): (u32, u32)| u64::from(width) * u64::from(height);
            let bits = u64::try_from(bits).ok()? * area(size) / area((width, height));
            Some((Coding::Mjpeg, size, usize::try_from(bits).ok()?))
        }
        _ => None,
    }
}

/// A raw picture's UYVY lines as planes, for this side's own view: 4:2:2 in BT.709 at video range, as scramble-media makes them.
fn uyvy_planes(data: &[u8], (width, height): (u32, u32)) -> LiveRaw {
    let mut y = Vec::with_capacity(data.len() / 2);
    let (mut cb, mut cr) = (
        Vec::with_capacity(data.len() / 4),
        Vec::with_capacity(data.len() / 4),
    );
    for &[blue, left, red, right] in data.as_chunks::<4>().0 {
        y.extend_from_slice(&[left, right]);
        cb.push(blue);
        cr.push(red);
    }
    LiveRaw {
        width,
        height,
        sampling: Sampling::Yuv422,
        y,
        cb,
        cr,
        matrix: Matrix::Bt709,
        full_range: false,
        at: None,
    }
}

/// An MJPEG format's RFC 2435 type, its sixth octet.
fn mjpeg_kind(format: StreamFormat) -> u8 {
    format.0.to_be_bytes()[5]
}

/// Whether an H.264 access unit in Annex B holds an IDR picture, or the parameter sets before one.
fn h264_key(data: &[u8]) -> bool {
    data.windows(4)
        .any(|window| window[..3] == [0, 0, 1] && matches!(window[3] & 0x1f, 5 | 7))
}

#[cfg(test)]
mod tests {
    use super::*;
    use avb_media::video::cvf;

    #[test]
    fn idr_pictures_and_parameter_sets_are_keys() {
        assert!(h264_key(&[0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3]));
        assert!(h264_key(&[0, 0, 1, 0x65, 9, 9]));
        assert!(!h264_key(&[0, 0, 0, 1, 0x41, 9, 9, 9]));
    }

    #[test]
    fn foon_codes_h264_and_its_own_type_of_mjpeg() {
        assert_eq!(
            coded_here(cvf::h264_format()),
            Some((Coding::H264, (1280, 720), 4_000_000))
        );
        assert_eq!(
            coded_here(cvf::mjpeg_format(1, 1280, 720)),
            Some((Coding::Mjpeg, (1280, 720), 20_000_000))
        );
        assert_eq!(
            coded_here(cvf::mjpeg_format(1, 1920, 1080)),
            Some((Coding::Mjpeg, (1920, 1080), 45_000_000))
        );
        assert_eq!(coded_here(cvf::mjpeg_format(0, 1280, 720)), None);
        assert_eq!(
            coded_here(rvf::basic_format(
                320,
                240,
                rvf::rate_code(30).expect("30 a second has a code")
            )),
            Some((Coding::Raw, (320, 240), 0))
        );
        assert_eq!(mjpeg_kind(cvf::mjpeg_format(0, 1280, 720)), 0);
    }

    #[test]
    fn raw_lines_come_apart_into_planes() {
        let raw = uyvy_planes(&[10, 20, 30, 40, 11, 21, 31, 41], (4, 1));
        assert_eq!(
            (raw.y, raw.cb, raw.cr),
            (vec![20, 40, 21, 41], vec![10, 11], vec![30, 31])
        );
        assert_eq!(
            (raw.width, raw.height, raw.sampling),
            (4, 1, Sampling::Yuv422)
        );
    }
}
