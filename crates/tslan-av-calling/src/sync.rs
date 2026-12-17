//! A call's sound and pictures lined up at this end, once each call, as
//! the sound's playout has settled (AV Calling §2.4). The other side's
//! sound and pictures are each due a delay after capture that it states
//! in the `path_latency` of its outputs' clusters, and the stream's
//! transit after that: the sound SR class B's, the pictures plaa's video
//! transit. Here the sound plays its playout after it is due, and a
//! picture shows about a frame of the display after. Whichever comes
//! sooner waits for the other: the pictures are held back, or the sound
//! plays later, at least the delay that matches them. The sound is given
//! that least once the other side's delays are read, so its device
//! settles on it at once rather than moving to it after.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use atdecc::stream_format::StreamFormat;

/// How long after capture a call's sound is due: SR class B's transit,
/// as avb-endpointd's Call output and plaa's on a Mac declare.
pub(crate) const SOUND_TRANSIT: Duration = Duration::from_millis(12);

/// How long after capture a call's pictures are due, as plaa sends them:
/// avb-endpointd's video transit, and plaa's own on a Mac.
pub(crate) const PICTURE_TRANSIT: Duration = Duration::from_millis(50);

/// How long after it is due a picture shows: about a frame of a 60 Hz
/// display, as it waits for the next.
pub(crate) const SHOWING: Duration = Duration::from_micros(16_667);

/// How long into a call its sound's playout has settled, as avb-stream
/// chooses it in its first two seconds.
const SETTLING: Duration = Duration::from_secs(3);

/// The delays from capture the other side states for its sound and its
/// pictures, before their transit: none from a side that states none, as
/// before Basic Video 1.1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Stated {
    pub(crate) sound: Duration,
    pub(crate) pictures: Duration,
}

/// How long after it is due a picture in `format` shows here: about a
/// frame of the display, and for raw video as long again as its lines
/// after the first take to come, as it shows whole once its last is due.
pub(crate) fn showing(format: StreamFormat) -> Duration {
    let lines = avb_media::raw_format(format).and_then(|raw| {
        let period = raw.frame_period_ns()?;
        let height = u64::from(raw.height).max(1);
        Some(Duration::from_nanos(period * (height - 1) / height))
    });
    SHOWING + lines.unwrap_or_default()
}

/// The least the sound plays after it is due from the moment the other
/// side's delays are read: as late as the pictures show, so a device
/// quicker than that settles there at once. One slower holds the
/// pictures back once it has settled.
fn early_least(stated: Stated, showing: Duration) -> Duration {
    (PICTURE_TRANSIT + stated.pictures + showing).saturating_sub(SOUND_TRANSIT + stated.sound)
}

/// How the call's sound and pictures line up here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Lined {
    /// How much later than due the pictures show.
    pub(crate) pictures_held: Duration,
    /// The least the sound plays after it is due, where it must wait for
    /// the pictures; none where they wait for it.
    pub(crate) sound_least: Option<Duration>,
}

/// Lines a call's sound, which plays `playout` after it is due, up with
/// its pictures, which show `showing` after, as the other side `stated`
/// its delays: both leave here max(Ts + Ls + A, Tp + Lp + V) after
/// capture.
pub(crate) fn line_up(playout: Duration, stated: Stated, showing: Duration) -> Lined {
    let sound = SOUND_TRANSIT + stated.sound + playout;
    let pictures = PICTURE_TRANSIT + stated.pictures + showing;
    match sound.checked_sub(pictures) {
        Some(held) => Lined {
            pictures_held: held,
            sound_least: None,
        },
        None => Lined {
            pictures_held: Duration::ZERO,
            sound_least: Some(early_least(stated, showing)),
        },
    }
}

/// A call followed at this end: once the other side's delays are read
/// and the sound here has settled, how the pictures and sound here wait
/// for each other.
#[derive(Debug, Default)]
pub(crate) struct Lining {
    /// How much later than due the call's pictures show here, in
    /// nanoseconds, shared with what watches them.
    hold: Arc<AtomicU64>,
    /// When the call came under way.
    since: Option<Duration>,
    /// What it lines up by: the other side's delays and how late its
    /// pictures show here, once read.
    basis: Option<(Stated, Duration)>,
    /// How it lined up, once for each basis.
    lined: Option<Lined>,
    /// The sound was given the least that matches the pictures, as the
    /// call started.
    early: bool,
}

impl Lining {
    /// A call to follow, its pictures held back through `hold`.
    pub(crate) fn new(hold: Arc<AtomicU64>) -> Self {
        Lining {
            hold,
            ..Lining::default()
        }
    }

    /// Follows the call at `since`: whether one is `in_call`, how long
    /// after it is due the call's sound plays here, the delays the other side `stated`, once
    /// read, and how long after they are due its pictures show here. The
    /// least delay to give the sound here, where it changes: to set, or
    /// none to clear.
    pub(crate) fn turn(
        &mut self,
        since: Duration,
        in_call: bool,
        playout: Option<Duration>,
        stated: Option<Stated>,
        showing: Duration,
    ) -> Option<Option<Duration>> {
        if !in_call {
            self.since = None;
            self.basis = None;
            self.hold.store(0, Ordering::Relaxed);
            let early = std::mem::take(&mut self.early);
            let least = self.lined.take().and_then(|lined| lined.sound_least);
            return (early || least.is_some()).then_some(None);
        }
        let started = *self.since.get_or_insert(since);
        // The other side's delays are read before the call lines up, and again where they change.
        let basis = (stated?, showing);
        if self.basis != Some(basis) {
            self.basis = Some(basis);
            self.lined = None;
            self.early = false;
        }
        if !self.early {
            self.early = true;
            return Some(Some(early_least(basis.0, basis.1)));
        }
        if self.lined.is_some() || since < started + SETTLING {
            return None;
        }
        let lined = line_up(playout?, basis.0, basis.1);
        let held = u64::try_from(lined.pictures_held.as_nanos()).unwrap_or(u64::MAX);
        self.hold.store(held, Ordering::Relaxed);
        self.lined = Some(lined);
        eprintln!(
            "tslan-av-calling: call lined up: the other side states its sound {:.1} ms and its \
             pictures {:.1} ms from capture, its sound plays {:.1} ms after it is due here, its pictures \
             show {:.1} ms after and are held {:.1} ms, its sound at least {:.1} ms after it is due",
            basis.0.sound.as_secs_f64() * 1e3,
            basis.0.pictures.as_secs_f64() * 1e3,
            playout.unwrap_or_default().as_secs_f64() * 1e3,
            basis.1.as_secs_f64() * 1e3,
            lined.pictures_held.as_secs_f64() * 1e3,
            lined.sound_least.unwrap_or_default().as_secs_f64() * 1e3,
        );
        lined.sound_least.map(Some)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NONE: Stated = Stated {
        sound: Duration::ZERO,
        pictures: Duration::ZERO,
    };
    const MS: Duration = Duration::from_millis(1);
    /// What foon on a Mac states: its sound's 8 ms and its pictures' 50.
    const MAC: Stated = Stated {
        sound: Duration::from_millis(8),
        pictures: Duration::from_millis(50),
    };

    #[test]
    fn sound_sooner_than_the_pictures_waits_for_them() {
        // A Mac's 28 ms: due at 12 ms and played at 40 ms after capture,
        // where the pictures show at 50 ms and a frame.
        let lined = line_up(MS * 28, NONE, SHOWING);
        assert_eq!(lined.pictures_held, Duration::ZERO);
        let least = lined.sound_least.expect("the sound waits");
        assert_eq!(SOUND_TRANSIT + least, PICTURE_TRANSIT + SHOWING);
    }

    #[test]
    fn pictures_sooner_than_the_sound_are_held_back() {
        let lined = line_up(MS * 80, NONE, SHOWING);
        assert_eq!(lined.sound_least, None);
        assert_eq!(
            PICTURE_TRANSIT + SHOWING + lined.pictures_held,
            SOUND_TRANSIT + MS * 80
        );
    }

    #[test]
    fn the_delays_the_other_side_states_count_from_capture() {
        // Sound due 8 + 12 ms after capture, pictures 50 + 50.
        let lined = line_up(MS * 28, MAC, SHOWING);
        assert_eq!(lined.pictures_held, Duration::ZERO);
        let least = lined.sound_least.expect("the sound waits");
        assert_eq!(
            SOUND_TRANSIT + MAC.sound + least,
            PICTURE_TRANSIT + MAC.pictures + SHOWING
        );
        // A slow speaker holds the pictures back by what is left over.
        let lined = line_up(MS * 150, MAC, SHOWING);
        assert_eq!(
            PICTURE_TRANSIT + MAC.pictures + SHOWING + lined.pictures_held,
            SOUND_TRANSIT + MAC.sound + MS * 150
        );
    }

    #[test]
    fn raw_pictures_show_once_their_last_line_is_due() {
        use avb_media::video::{cvf, rvf};
        assert_eq!(showing(cvf::mjpeg_format(1, 1280, 720)), SHOWING);
        // 239 of 240 lines of a 30th of a second come after the first.
        let raw = showing(rvf::basic_format(
            320,
            240,
            rvf::rate_code(30).expect("30 a second has a code"),
        )) - SHOWING;
        assert!(
            (raw.as_secs_f64() - 239.0 / 240.0 / 30.0).abs() < 1e-6,
            "{raw:?}"
        );
    }

    #[test]
    fn the_sound_waits_for_the_pictures_from_the_start_until_the_call_ends() {
        let hold = Arc::new(AtomicU64::new(0));
        let mut lining = Lining::new(hold.clone());
        let at = Duration::from_secs;
        let mac = Some(MS * 28);
        let early = early_least(NONE, SHOWING);
        // At once, the least that matches the pictures.
        assert_eq!(
            lining.turn(at(1), true, None, Some(NONE), SHOWING),
            Some(Some(early))
        );
        assert_eq!(lining.turn(at(2), true, mac, Some(NONE), SHOWING), None);
        // Settled at that least, it changes nothing more.
        assert_eq!(
            lining.turn(at(5), true, Some(early), Some(NONE), SHOWING),
            None
        );
        assert_eq!(hold.load(Ordering::Relaxed), 0);
        // A device slower than the pictures holds them back.
        let mut slow = Lining::new(hold.clone());
        assert_eq!(
            slow.turn(at(1), true, None, Some(NONE), SHOWING),
            Some(Some(early))
        );
        let later = early + MS * 10;
        assert_eq!(
            slow.turn(at(5), true, Some(later), Some(NONE), SHOWING),
            None
        );
        assert_eq!(hold.load(Ordering::Relaxed), 10_000_000);
        // Over, the least goes.
        assert_eq!(lining.turn(at(9), false, None, None, SHOWING), Some(None));
        assert_eq!(lining.turn(at(10), false, None, None, SHOWING), None);
    }

    #[test]
    fn nothing_lines_up_until_the_other_side_s_delays_are_read_and_again_as_they_change() {
        let hold = Arc::new(AtomicU64::new(0));
        let mut lining = Lining::new(hold.clone());
        let at = Duration::from_secs;
        assert_eq!(lining.turn(at(1), true, None, None, SHOWING), None);
        assert_eq!(lining.turn(at(2), true, Some(MS * 28), None, SHOWING), None);
        // Read: the least that matches its pictures, at once.
        assert_eq!(
            lining.turn(at(2), true, Some(MS * 28), Some(MAC), SHOWING),
            Some(Some(early_least(MAC, SHOWING)))
        );
        let settled = Some(early_least(MAC, SHOWING));
        assert_eq!(lining.turn(at(5), true, settled, Some(MAC), SHOWING), None);
        // It states its pictures later: lined up again.
        let later = Stated {
            pictures: MAC.pictures + MS * 20,
            ..MAC
        };
        assert_eq!(
            lining.turn(at(7), true, settled, Some(later), SHOWING),
            Some(Some(early_least(later, SHOWING)))
        );
        assert_eq!(
            early_least(later, SHOWING),
            early_least(MAC, SHOWING) + MS * 20
        );
    }

    #[test]
    fn sound_and_pictures_together_change_nothing() {
        let playout = PICTURE_TRANSIT + SHOWING - SOUND_TRANSIT;
        assert_eq!(
            line_up(playout, NONE, SHOWING),
            Lined {
                pictures_held: Duration::ZERO,
                sound_least: None,
            }
        );
    }
}
