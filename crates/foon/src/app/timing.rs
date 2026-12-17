//! How long after it was taken each picture a Mac's camera sends has left, in stages: to the camera's callback, which shows it here first, then through the coder, then out in its frames. From that, the latency its pictures go with and the video output states.
#![cfg_attr(not(target_os = "macos"), allow(dead_code))]

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// A picture whose last frame leaves later than this after it was taken is late: avb-media's 50 ms transit less its 0.5 ms crossing.
pub(crate) const BUDGET: Duration = Duration::from_micros(49_500);

/// The callback moments kept for pictures not coded yet.
const MOST_SHOWN: usize = 64;

/// Whole milliseconds counted, past which a time counts in the last.
const MOST_MS: usize = 250;

/// The first pictures a camera takes, slower as it starts, left out of what it needs.
const WARMING: u32 = 30;
/// The pictures timed after those before how much later pictures go is known.
const LEARNING: u32 = 120;
/// The share of pictures that leave in time.
const ON_TIME: f64 = 0.98;
/// The octets a picture's frames carry each second, one a quarter millisecond, as Basic Video's reservation counts them.
const SENT_A_SECOND: u64 = 5_850_000;
/// The most later pictures go, whatever a camera needs.
const MOST_LAG: Duration = Duration::from_millis(100);
/// A frame period at the most pictures foon sends a second, 30.
const FRAME: Duration = Duration::from_nanos(33_333_334);
/// The delay from taking a picture to its last frame leaving, stated before any are timed: as long as avb-media gave them before calls stated it.
pub(crate) const PICTURE_LATENCY: Duration = BUDGET;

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

#[derive(Default)]
pub(crate) struct Timing {
    /// When the camera's callback had each picture not coded yet.
    shown: VecDeque<Instant>,
    total: Spread,
    /// The pictures' times after the camera warmed up.
    learned: Spread,
    to_callback: Spread,
    coding: Spread,
    /// What each picture's frames take to leave, by its size.
    sending: Spread,
    over: u32,
}

impl Timing {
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
        let total = now.saturating_duration_since(taken) + sending;
        self.total.add(total);
        if self.total.total() > WARMING {
            self.learned.add(total);
        }
        if total > BUDGET {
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

    /// The delay from taking a picture to its last frame leaving that nearly all keep to, for the video output to state (Basic Video §4, §5), once enough are timed: for `coded` pictures never less than coding one and a frame period (BV-15); for raw ones, timed to when they are ready, the delay to their first line, which goes as they are.
    pub(crate) fn picture_latency(&self, coded: bool) -> Option<Duration> {
        if self.learned.total() < LEARNING {
            return None;
        }
        let ms = |spread: &Spread| u64::try_from(spread.within(ON_TIME)).map(Duration::from_millis);
        let sent = ms(&self.learned).ok()?;
        let least = if coded {
            ms(&self.coding).unwrap_or_default() + FRAME
        } else {
            Duration::ZERO
        };
        Some(sent.max(least).min(PICTURE_LATENCY + MOST_LAG))
    }

    pub(crate) fn told(&self) -> String {
        format!(
            "{} pictures coded, {} sent more than {:.1} ms after they were taken; \
             taken to sent: {}; taken to the camera's callback: {}; callback to coded: {}; \
             sending: {}",
            self.total.total(),
            self.over,
            BUDGET.as_secs_f64() * 1e3,
            self.total.told(),
            self.to_callback.told(),
            self.coding.told(),
            self.sending.told()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: Duration = Duration::from_millis(1);

    #[test]
    fn each_picture_is_timed_by_stage() {
        let start = Instant::now();
        let mut timing = Timing::default();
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
    fn the_latency_stated_covers_nearly_all_pictures_and_a_frame_past_coding() {
        fn timed(count: u32, to_callback: u32, coding: u32) -> Timing {
            let start = Instant::now();
            let mut timing = Timing::default();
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
        // 30 ms to the callback, 20 to code and 5 to send.
        assert_eq!(
            timed(WARMING + LEARNING, 30, 20).picture_latency(true),
            Some(MS * 56)
        );
        // Quick to take and send, but coding and a frame come first.
        assert_eq!(
            timed(WARMING + LEARNING, 1, 10).picture_latency(true),
            Some(MS * 11 + FRAME)
        );
        assert_eq!(
            timed(WARMING + LEARNING, 200, 40).picture_latency(true),
            Some(PICTURE_LATENCY + MOST_LAG)
        );
        // Raw pictures, ready in 11 ms, go as soon as that.
        let start = Instant::now();
        let mut raw = Timing::default();
        for _ in 0..WARMING + LEARNING {
            raw.shown(start + MS);
            raw.coded(start, start + MS * 11, 0);
        }
        assert_eq!(raw.picture_latency(false), Some(MS * 12));
    }

    #[test]
    fn a_picture_the_coder_left_out_is_passed_over() {
        let start = Instant::now();
        let mut timing = Timing::default();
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
        assert!(Timing::default().told().contains("taken to sent: none"));
    }
}
