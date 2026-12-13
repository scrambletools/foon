//! A development build's internet call for a test nobody attends: `--make-link FILE` makes a call link, writes it to FILE and answers the first call on it, `--call-link LINK` calls that link, and `--hang-up-after SECONDS` ends the call that long after it is answered.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use internet_calling::{CallLink, LinkId, Phase};

use super::Foon;

/// How long the test's link lasts.
const LINK_LASTS: Duration = Duration::from_secs(60 * 60);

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
    ) -> Self {
        Self {
            test,
            hang_up_after,
            routing,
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
            if !present {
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
                    internet.calling.open(link);
                }
            }
            return;
        }
        if let LinkTest::Make(path) = &testing.test
            && testing.made.is_none()
            && let Some(made) = internet.snapshot.links.last()
        {
            testing.made = Some(made.link.link);
            match std::fs::write(path, made.link.to_string()) {
                Ok(()) => eprintln!("foon: link test: wrote the link to {}", path.display()),
                Err(error) => eprintln!("foon: link test: could not write the link: {error}"),
            }
        }
        let Some(call) = &internet.snapshot.call else {
            return;
        };
        match call.phase {
            Phase::Incoming if matches!(testing.test, LinkTest::Make(_)) && !testing.answering => {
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
