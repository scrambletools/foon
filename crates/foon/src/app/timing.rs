//! How long after it was taken each picture a Mac's camera sends has left, in stages: to the camera's callback, which shows it here first, then through the coder, then out in its frames. From that, how much later than the transit its pictures go.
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

    /// How much later than the transit pictures must be due for nearly all to leave in time, once enough are timed.
    pub(crate) fn camera_lag(&self) -> Option<Duration> {
        if self.learned.total() < LEARNING {
            return None;
        }
        let sent = Duration::from_millis(u64::try_from(self.learned.within(ON_TIME)).ok()?);
        Some(sent.saturating_sub(BUDGET).min(MOST_LAG))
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
    fn a_slow_camera_sends_as_late_as_it_needs_once_it_warmed_up() {
        // Pictures each 5 ms of frames.
        fn timed(pictures: &[(u32, u64)]) -> Timing {
            let start = Instant::now();
            let mut timing = Timing::default();
            for (count, ms) in pictures {
                for _ in 0..*count {
                    timing.coded(start, start + MS * u32::try_from(*ms).unwrap(), 29_250);
                }
            }
            timing
        }
        let warmed = (WARMING, 300);
        assert_eq!(timed(&[warmed, (LEARNING - 1, 70)]).camera_lag(), None);
        // 70 ms coded and 5 to send, past the 49.5 the transit leaves.
        assert_eq!(
            timed(&[warmed, (LEARNING, 70)]).camera_lag(),
            Some(Duration::from_micros(26_500))
        );
        assert_eq!(
            timed(&[(WARMING + LEARNING, 240)]).camera_lag(),
            Some(MOST_LAG)
        );
        assert_eq!(
            timed(&[(WARMING + LEARNING, 20)]).camera_lag(),
            Some(Duration::ZERO)
        );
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
