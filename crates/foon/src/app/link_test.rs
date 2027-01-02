//! A development build's internet call for a test nobody attends: `--make-link FILE` makes a call link, writes it to FILE and answers the first call on it, `--call-link LINK` calls that link, and `--hang-up-after SECONDS` ends the call that long after it is answered. With `--preview SECONDS` the call lets a preview run and the maker asks for one, answering once it has run that long.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use internet_calling::{CallLink, LinkId, Phase, Preview};

use super::Foon;

/// How long the test's link lasts.
const LINK_LASTS: Duration = Duration::from_secs(60 * 60);

/// How long the maker waits for a preview to start before it answers without one.
const PREVIEW_WAIT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkTest {
    /// Makes a link, writes it to this file, and answers its call.
    Make(PathBuf),
    /// Calls this link.
    Call(String),
}

/// An internet test call's course.
pub(crate) struct LinkTesting {
    test: LinkTest,
    hang_up_after: Option<Duration>,
    /// Which ways the call offers the other side, as only a relay does to test relays.
    pub(crate) routing: internet_calling::Routing,
    /// How long the preview runs before the maker answers, for a test of previews.
    preview: Option<Duration>,
    /// When the call rang here, and when its preview last started.
    rung: Option<Instant>,
    previewing: Option<Instant>,
    /// Whether the link was asked for, or called.
    started: bool,
    /// The link made, once written, which is withdrawn when the call ends.
    made: Option<LinkId>,
    answering: bool,
    answered: Option<Instant>,
    hung_up: bool,
}

impl LinkTesting {
    pub(crate) fn new(
        test: LinkTest,
        hang_up_after: Option<Duration>,
        routing: internet_calling::Routing,
        preview: Option<Duration>,
    ) -> Self {
        Self {
            test,
            hang_up_after,
            routing,
            preview,
            rung: None,
            previewing: None,
            started: false,
            made: None,
            answering: false,
            answered: None,
            hung_up: false,
        }
    }
}

impl Foon {
    /// Takes the internet test call a step further, with each step in foon's log.
    pub(crate) fn follow_link_test(&mut self) {
        let (Some(testing), Some(internet)) = (&mut self.link_testing, &self.internet) else {
            return;
        };
        if !testing.started {
            testing.started = true;
            // Nobody attends the test, so it sends only a microphone Settings names, never the room's.
            let microphone = self.settings.microphone.clone();
            let present = microphone.as_ref().is_some_and(|id| {
                scramble_media::record::input_devices()
                    .iter()
                    .any(|input| &input.id == id)
            });
            // A simulator names no microphone it has.
            if !present && !cfg!(target_abi = "sim") && super::picture::asked().is_none() {
                eprintln!(
                    "foon: link test: no microphone {microphone:?} to send, and the test never sends the default one"
                );
                self.link_testing = None;
                return;
            }
            match &testing.test {
                LinkTest::Make(_) => {
                    eprintln!("foon: link test: making a link");
                    internet.calling.make_link(Some(LINK_LASTS));
                }
                LinkTest::Call(text) => {
                    let Some(link) = CallLink::parse(text) else {
                        eprintln!("foon: link test: {text:?} is no call link");
                        self.link_testing = None;
                        return;
                    };
                    eprintln!("foon: link test: calling the link");
                    internet.calling.open(link, testing.preview.is_some());
                }
            }
            return;
        }
        if let LinkTest::Make(path) = &testing.test
            && testing.made.is_none()
            && let Some(made) = internet.snapshot.links.last()
        {
            testing.made = Some(made.link.link);
            if testing.preview.is_some() {
                internet.calling.previews(made.link.link, true);
            }
            match std::fs::write(path, made.link.to_string()) {
                Ok(()) => eprintln!("foon: link test: wrote the link to {}", path.display()),
                Err(error) => eprintln!("foon: link test: could not write the link: {error}"),
            }
        }
        let Some(call) = &internet.snapshot.call else {
            return;
        };
        let now = Instant::now();
        let running = call.preview == Preview::Running
            && matches!(call.phase, Phase::Ringing | Phase::Incoming);
        match (running, testing.previewing) {
            (true, None) => {
                eprintln!("foon: link test: the preview runs");
                testing.previewing = Some(now);
            }
            (false, Some(_)) => {
                eprintln!("foon: link test: the preview stopped");
                testing.previewing = None;
            }
            _ => {}
        }
        match call.phase {
            Phase::Incoming if matches!(testing.test, LinkTest::Make(_)) && !testing.answering => {
                let rung = *testing.rung.get_or_insert(now);
                // A test of previews answers once the preview has run its time, or without one once it's clear none comes.
                if let Some(lasts) = testing.preview {
                    let ran = testing
                        .previewing
                        .is_some_and(|since| now.saturating_duration_since(since) >= lasts);
                    if !ran && now.saturating_duration_since(rung) < PREVIEW_WAIT + lasts {
                        return;
                    }
                    let (sounds, pictures) = self.preview_carried();
                    eprintln!(
                        "foon: link test: before answering, the preview brought {sounds} sound frames and {pictures} pictures"
                    );
                }
                let Some(testing) = &mut self.link_testing else {
                    return;
                };
                let Some(internet) = &self.internet else {
                    return;
                };
                testing.answering = true;
                eprintln!("foon: link test: answering {}", call.name);
                internet.calling.answer(true);
            }
            Phase::InCall => {
                let now = Instant::now();
                let answered = *testing.answered.get_or_insert_with(|| {
                    eprintln!("foon: link test: in the call with {}", call.name);
                    now
                });
                if let Some(after) = testing.hang_up_after
                    && !testing.hung_up
                    && now.saturating_duration_since(answered) >= after
                {
                    testing.hung_up = true;
                    eprintln!("foon: link test: hanging up");
                    internet.calling.leave();
                }
            }
            Phase::Ended(why) => {
                eprintln!("foon: link test: the call ended: {why:?}");
                if let Some(link) = testing.made {
                    eprintln!("foon: link test: withdrawing the link");
                    internet.calling.withdraw(link);
                }
                self.link_testing = None;
            }
            Phase::Calling | Phase::Ringing | Phase::Incoming => {}
        }
    }
}
