//! How long after it was taken each picture a Mac's camera sends has left, in stages: to the camera's callback, which shows it here first, then through the coder, then out in its frames. From that, the latency its pictures go with in the next call, which the video output states (Basic Video §4).
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::collections::{BTreeMap, VecDeque};
use std::path::Path;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

/// The callback moments kept for pictures not coded yet.
const MOST_SHOWN: usize = 64;

/// Whole milliseconds counted, past which a time counts in the last.
const MOST_MS: usize = 250;

/// The first pictures a camera takes, slower as it starts, left out of what it needs.
const WARMING: u32 = 30;
/// The pictures timed after those before the latency they need is known.
const LEARNING: u32 = 120;
/// The octets a picture's frames carry each second, one a quarter millisecond, as Basic Video's reservation counts them.
const SENT_A_SECOND: u64 = 5_850_000;
/// The most latency foon allows its pictures, whatever a camera needs; a picture slower than its call's latency is late, and the sender drops it (BV-40).
const MOST_LATENCY: Duration = Duration::from_millis(200);
/// A frame period at the most pictures foon sends a second, 30, the time a picture's frames take to leave (BV-15).
const FRAME: Duration = Duration::from_nanos(33_333_334);
/// The latency a camera's pictures go with before any of its pictures were timed: a frame past the 80 ms the Mac mini's C270 took at most from capture to coded at 720p.
pub(crate) const PICTURE_LATENCY: Duration = Duration::from_millis(120);

/// Times counted by the millisecond, with the longest.
struct Spread {
    counts: Vec<u32>,
    longest: Duration,
}

impl Default for Spread {
    fn default() -> Self {
        Self {
            counts: vec![0; MOST_MS + 1],
            longest: Duration::ZERO,
        }
    }
}

impl Spread {
    fn add(&mut self, time: Duration) {
        let ms = usize::try_from(time.as_millis()).unwrap_or(usize::MAX);
        self.counts[ms.min(MOST_MS)] += 1;
        self.longest = self.longest.max(time);
    }

    fn total(&self) -> u32 {
        self.counts.iter().sum()
    }

    /// The whole millisecond `share` of the times are under.
    fn within(&self, share: f64) -> usize {
        let wanted = (f64::from(self.total()) * share).ceil();
        let mut seen = 0.0;
        for (ms, count) in self.counts.iter().enumerate() {
            seen += f64::from(*count);
            if seen >= wanted {
                return ms + 1;
            }
        }
        MOST_MS + 1
    }

    fn told(&self) -> String {
        if self.total() == 0 {
            return "none".to_owned();
        }
        format!(
            "half under {} ms, 90% under {}, 99% under {}, longest {:.1}",
            self.within(0.5),
            self.within(0.9),
            self.within(0.99),
            self.longest.as_secs_f64() * 1e3
        )
    }
}

pub(crate) struct Timing {
    /// The latency the pictures go with, which those sent later are over.
    allowed: Duration,
    /// When the camera's callback had each picture not coded yet.
    shown: VecDeque<Instant>,
    total: Spread,
    /// From taking each picture to its coding, after the camera warmed up.
    learned: Spread,
    to_callback: Spread,
    coding: Spread,
    /// What each picture's frames take to leave, by its size.
    sending: Spread,
    over: u32,
}

impl Timing {
    /// Timing pictures that go with the latency `allowed`.
    pub(crate) fn new(allowed: Duration) -> Self {
        Self {
            allowed,
            shown: VecDeque::new(),
            total: Spread::default(),
            learned: Spread::default(),
            to_callback: Spread::default(),
            coding: Spread::default(),
            sending: Spread::default(),
            over: 0,
        }
    }

    /// The camera's callback has a picture now.
    pub(crate) fn shown(&mut self, now: Instant) {
        if self.shown.len() == MOST_SHOWN {
            self.shown.pop_front();
        }
        self.shown.push_back(now);
    }

    /// The coder gave back the picture `taken` then, now, `octets` long; its last frame leaves once all its frames have.
    pub(crate) fn coded(&mut self, taken: Instant, now: Instant, octets: usize) {
        let sending = Duration::from_nanos(
            u64::try_from(octets)
                .unwrap_or(u64::MAX)
                .saturating_mul(1_000_000_000)
                / SENT_A_SECOND,
        );
        self.sending.add(sending);
        let to_coded = now.saturating_duration_since(taken);
        let total = to_coded + sending;
        self.total.add(total);
        if self.total.total() > WARMING {
            self.learned.add(to_coded);
        }
        if total > self.allowed {
            self.over += 1;
        }
        // Its callback came after it was taken; those before were of pictures the coder left out.
        while self.shown.front().is_some_and(|shown| *shown < taken) {
            self.shown.pop_front();
        }
        if let Some(shown) = self.shown.pop_front() {
            self.to_callback.add(shown.saturating_duration_since(taken));
            self.coding.add(now.saturating_duration_since(shown));
        }
    }

    /// The latency from capture these pictures need, for the next call to send with and its video output to state, once enough are timed: for `coded` pictures the longest any took to be coded and a frame period for its frames to leave (BV-15); for raw ones, whose lines go out across a frame period from the first, the longest any took to be ready. At most what foon allows.
    pub(crate) fn picture_latency(&self, coded: bool) -> Option<Duration> {
        if self.learned.total() < LEARNING {
            return None;
        }
        let sending = if coded { FRAME } else { Duration::ZERO };
        Some((self.learned.longest + sending).min(MOST_LATENCY))
    }

    pub(crate) fn told(&self) -> String {
        format!(
            "{} pictures coded, {} sent more than {:.1} ms after they were taken; \
             taken to sent: {}; taken to the camera's callback: {}; callback to coded: {}; \
             sending: {}",
            self.total.total(),
            self.over,
            self.allowed.as_secs_f64() * 1e3,
            self.total.told(),
            self.to_callback.told(),
            self.coding.told(),
            self.sending.told()
        )
    }
}

/// The latency each camera's pictures were last timed at in each coding, by the coding's name, then the camera's id, in whole milliseconds; kept between runs for each call to start from.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct Latencies(BTreeMap<String, BTreeMap<String, u64>>);

impl Latencies {
    /// Those kept at `path`, or none where it cannot be read.
    pub(crate) fn load(path: &Path) -> Self {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|text| toml::from_str(&text).ok())
            .unwrap_or_default()
    }

    pub(crate) fn save_to(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string(self).map_err(std::io::Error::other)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, text)
    }

    /// The latency camera `id`'s pictures were last timed at in `coding`, or the usual one, never more than foon allows.
    pub(crate) fn get(&self, id: &str, coding: &str) -> Duration {
        self.0
            .get(coding)
            .and_then(|cameras| cameras.get(id))
            .map_or(PICTURE_LATENCY, |ms| Duration::from_millis(*ms))
            .min(MOST_LATENCY)
    }

    /// Keeps `latency` for camera `id` in `coding`, in place of what it was timed at before; whether that changed what is kept.
    pub(crate) fn set(&mut self, id: &str, coding: &str, latency: Duration) -> bool {
        let ms = u64::try_from(latency.as_micros().div_ceil(1000)).unwrap_or(u64::MAX);
        self.0
            .entry(coding.to_owned())
            .or_default()
            .insert(id.to_owned(), ms)
            != Some(ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn each_picture_is_timed_by_stage() {
        let start = Instant::now();
        let mut timing = Timing::new(MS * 49 + MS / 2);
        for index in 0..10u32 {
            let taken = start + MS * (index * 33);
            timing.shown(taken + MS * 20);
            timing.coded(taken, taken + MS * (20 + 25 + index), 0);
        }
        assert_eq!(timing.total.total(), 10);
        assert_eq!(timing.over, 5);
        assert_eq!(timing.to_callback.within(0.5), 21);
        assert_eq!(timing.coding.within(0.99), 35);
        assert_eq!(timing.total.longest, MS * 54);
    }

    #[test]
    fn the_latency_covers_the_slowest_picture_from_capture_and_a_frame() {
        fn timed(count: u32, to_callback: u32, coding: u32) -> Timing {
            let start = Instant::now();
            let mut timing = Timing::new(PICTURE_LATENCY);
            for _ in 0..count {
                timing.shown(start + MS * to_callback);
                timing.coded(start, start + MS * (to_callback + coding), 29_250);
            }
            timing
        }
        assert_eq!(
            timed(WARMING + LEARNING - 1, 30, 20).picture_latency(true),
            None
        );
        // 30 ms to the callback and 20 to code, from capture, then a frame to send.
        assert_eq!(
            timed(WARMING + LEARNING, 30, 20).picture_latency(true),
            Some(MS * 50 + FRAME)
        );
        assert_eq!(
            timed(WARMING + LEARNING, 200, 40).picture_latency(true),
            Some(MOST_LATENCY)
        );
        // The slowest picture after the camera warmed up counts, not the slow ones as it starts.
        let start = Instant::now();
        let mut timing = Timing::new(PICTURE_LATENCY);
        for index in 0..WARMING + LEARNING {
            let took = match index {
                0..WARMING => 150,
                77 => 64,
                _ => 40,
            };
            timing.coded(start, start + MS * took, 0);
        }
        assert_eq!(timing.picture_latency(true), Some(MS * 64 + FRAME));
        // Raw pictures, ready in 11 ms, go as soon as that.
        let mut raw = Timing::new(PICTURE_LATENCY);
        for _ in 0..WARMING + LEARNING {
            raw.shown(start + MS);
            raw.coded(start, start + MS * 11, 0);
        }
        assert_eq!(raw.picture_latency(false), Some(MS * 11));
    }

    #[test]
    fn each_camera_keeps_the_latency_it_was_last_timed_at() {
        let mut kept = Latencies::default();
        assert_eq!(kept.get("cam", "h264"), PICTURE_LATENCY);
        assert!(kept.set("cam", "h264", MS * 90 + Duration::from_micros(200)));
        assert!(!kept.set("cam", "h264", MS * 91));
        assert_eq!(kept.get("cam", "h264"), MS * 91);
        // Each coding takes its own time.
        assert_eq!(kept.get("cam", "mjpeg"), PICTURE_LATENCY);
        // Lower when the last call's pictures were quicker, and never past what foon allows.
        kept.set("cam", "h264", MS * 70);
        assert_eq!(kept.get("cam", "h264"), MS * 70);
        kept.set("slow", "raw", MS * 900);
        assert_eq!(kept.get("slow", "raw"), MOST_LATENCY);
        let text = toml::to_string(&kept).expect("written");
        assert!(text.contains("[h264]"), "{text}");
        assert_eq!(toml::from_str::<Latencies>(&text).expect("read"), kept);
        assert_eq!(
            toml::from_str::<Latencies>("").expect("read"),
            Latencies::default()
        );
    }

    #[test]
    fn a_picture_the_coder_left_out_is_passed_over() {
        let start = Instant::now();
        let mut timing = Timing::new(PICTURE_LATENCY);
        timing.shown(start + MS * 10);
        let taken = start + MS * 33;
        timing.shown(taken + MS * 10);
        timing.coded(taken, taken + MS * 30, 0);
        assert_eq!(timing.to_callback.within(1.0), 11);
        assert_eq!(timing.coding.within(1.0), 21);
        assert!(timing.shown.is_empty());
    }

    #[test]
    fn with_nothing_timed_it_says_so() {
        assert!(
            Timing::new(PICTURE_LATENCY)
                .told()
                .contains("taken to sent: none")
        );
    }
}
