//! A development build's call for a test nobody attends: `--call NAME` rings the computer of that name once it takes calls, `--answer NAME` answers that computer's call, and `--hang-up-after SECONDS` ends the call that long after it is answered.

use std::time::{Duration, Instant};

use avb_media::EntityId;
use tslan_av_calling::{Phase, Snapshot};

use super::Foon;

/// How long foon looks for the computer to call, and then for its call to start.
const LOOK_FOR: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TestCall {
    pub name: String,
    /// Whether foon answers the call from `name`, however long it takes to come, in place of ringing it.
    pub answer: bool,
    pub hang_up_after: Option<Duration>,
}

/// Whole seconds, as `--hang-up-after` takes them.
pub fn seconds(text: &str) -> Option<Duration> {
    text.parse().ok().map(Duration::from_secs)
}

/// What the test does next.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Step {
    Wait,
    Ring(EntityId),
    Answer,
    Answered,
    HangUp,
    /// The test is over, and why.
    Done(String),
}

/// A test call's course.
pub(crate) struct Testing {
    call: TestCall,
    since: Instant,
    /// Whether foon has rung the computer or answered its call.
    started: bool,
    answered: Option<Instant>,
    hung_up: bool,
}

impl Testing {
    pub(crate) fn new(call: TestCall, now: Instant) -> Self {
        Self {
            call,
            since: now,
            started: false,
            answered: None,
            hung_up: false,
        }
    }

    /// Whether foon still looks for the computer, which it lists the computers that take calls for.
    pub(crate) fn looking(&self) -> bool {
        !self.started && !self.call.answer
    }

    pub(crate) fn step(&mut self, calls: &Snapshot, now: Instant) -> Step {
        let waited = now.saturating_duration_since(self.since) > LOOK_FOR;
        if !self.started && self.call.answer {
            let ringing = calls.call.as_ref().is_some_and(|call| {
                !call.outgoing && call.phase == Phase::Incoming && call.name == self.call.name
            });
            if ringing {
                self.started = true;
                self.since = now;
                return Step::Answer;
            }
            return Step::Wait;
        }
        if !self.started {
            if let Some(callable) = calls
                .callable
                .iter()
                .find(|callable| callable.name == self.call.name)
            {
                self.started = true;
                self.since = now;
                return Step::Ring(callable.entity);
            }
            if waited {
                let names: Vec<&str> = calls
                    .callable
                    .iter()
                    .map(|callable| callable.name.as_str())
                    .collect();
                return Step::Done(format!(
                    "no computer named {:?} takes calls; those that do: {:?}",
                    self.call.name, names
                ));
            }
            return Step::Wait;
        }
        let Some(call) = &calls.call else {
            return if waited {
                Step::Done("the call did not start".to_owned())
            } else {
                Step::Wait
            };
        };
        match call.phase {
            Phase::Ended(why) => Step::Done(format!("the call ended: {why:?}")),
            Phase::InCall => match self.answered {
                None => {
                    self.answered = Some(now);
                    Step::Answered
                }
                Some(answered) => match self.call.hang_up_after {
                    Some(after)
                        if !self.hung_up && now.saturating_duration_since(answered) >= after =>
                    {
                        self.hung_up = true;
                        Step::HangUp
                    }
                    _ => Step::Wait,
                },
            },
            Phase::Calling | Phase::Ringing | Phase::Incoming => Step::Wait,
        }
    }
}

impl Foon {
    /// Takes the test call a step further, with each step in foon's log.
    pub(crate) fn follow_test_call(&mut self) {
        let Some(testing) = &mut self.testing else {
            return;
        };
        let name = testing.call.name.clone();
        match testing.step(&self.calls, Instant::now()) {
            Step::Wait => {}
            Step::Ring(entity) => {
                eprintln!("foon: test call: ringing {name}");
                self.ring_computer(entity);
            }
            Step::Answer => {
                eprintln!("foon: test call: answering {name}");
                if let Some(calling) = &self.calling {
                    calling.answer(true);
                }
            }
            Step::Answered => eprintln!("foon: test call: in the call with {name}"),
            Step::HangUp => {
                eprintln!("foon: test call: hanging up");
                if let Some(calling) = &self.calling {
                    calling.leave();
                }
            }
            Step::Done(why) => {
                eprintln!("foon: test call: {why}");
                self.testing = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tslan_av_calling::{Call, Callable, Ended};

    const DESK: EntityId = EntityId(0x0011_2233_4455_6677);

    fn test(hang_up_after: Option<u64>) -> Testing {
        Testing::new(
            TestCall {
                name: "Desk".to_owned(),
                answer: false,
                hang_up_after: hang_up_after.map(Duration::from_secs),
            },
            Instant::now(),
        )
    }

    fn answering(hang_up_after: Option<u64>) -> Testing {
        let mut testing = test(hang_up_after);
        testing.call.answer = true;
        testing
    }

    fn listing(names: &[&str]) -> Snapshot {
        Snapshot {
            callable: names
                .iter()
                .map(|name| Callable {
                    entity: if *name == "Desk" { DESK } else { EntityId(1) },
                    name: (*name).to_owned(),
                    open: true,
                })
                .collect(),
            call: None,
        }
    }

    fn calls(phase: Phase) -> Snapshot {
        call_with("Desk", true, phase)
    }

    fn call_with(name: &str, outgoing: bool, phase: Phase) -> Snapshot {
        Snapshot {
            callable: Vec::new(),
            call: Some(Call {
                id: 1,
                name: name.to_owned(),
                outgoing,
                phase,
                peer: None,
                quiet: false,
                preview: tslan_av_calling::Preview::Off,
                permits: false,
                may_permit: false,
            }),
        }
    }

    #[test]
    fn it_rings_the_computer_named_once_it_takes_calls() {
        let mut testing = test(None);
        let start = Instant::now();
        assert_eq!(testing.step(&listing(&[]), start), Step::Wait);
        assert!(testing.looking());
        assert_eq!(
            testing.step(&listing(&["Other", "Desk"]), start),
            Step::Ring(DESK)
        );
        assert!(!testing.looking());
        assert_eq!(testing.step(&listing(&["Desk"]), start), Step::Wait);
    }

    #[test]
    fn it_gives_up_on_a_computer_that_never_takes_calls() {
        let mut testing = test(None);
        let later = Instant::now() + LOOK_FOR + Duration::from_secs(1);
        let Step::Done(why) = testing.step(&listing(&["Other"]), later) else {
            panic!("still waiting");
        };
        assert!(
            why.contains("\"Desk\"") && why.contains("\"Other\""),
            "{why}"
        );
    }

    #[test]
    fn it_hangs_up_once_the_time_after_the_answer() {
        let mut testing = test(Some(120));
        let start = Instant::now();
        testing.step(&listing(&["Desk"]), start);
        assert_eq!(testing.step(&calls(Phase::Ringing), start), Step::Wait);
        assert_eq!(testing.step(&calls(Phase::InCall), start), Step::Answered);
        let before = start + Duration::from_secs(119);
        assert_eq!(testing.step(&calls(Phase::InCall), before), Step::Wait);
        let after = start + Duration::from_secs(120);
        assert_eq!(testing.step(&calls(Phase::InCall), after), Step::HangUp);
        assert_eq!(testing.step(&calls(Phase::InCall), after), Step::Wait);
        let ended = calls(Phase::Ended(Ended::Left));
        assert!(matches!(testing.step(&ended, after), Step::Done(_)));
    }

    #[test]
    fn without_a_time_the_call_goes_on() {
        let mut testing = test(None);
        let start = Instant::now();
        testing.step(&listing(&["Desk"]), start);
        testing.step(&calls(Phase::InCall), start);
        let much_later = start + Duration::from_secs(3600);
        assert_eq!(testing.step(&calls(Phase::InCall), much_later), Step::Wait);
    }

    #[test]
    fn it_answers_only_the_computer_named() {
        let mut testing = answering(Some(60));
        assert!(!testing.looking());
        let start = Instant::now();
        let much_later = start + LOOK_FOR * 10;
        assert_eq!(testing.step(&listing(&["Desk"]), much_later), Step::Wait);
        let other = call_with("Other", false, Phase::Incoming);
        assert_eq!(testing.step(&other, much_later), Step::Wait);
        let ours = call_with("Desk", true, Phase::Calling);
        assert_eq!(testing.step(&ours, much_later), Step::Wait);
        let ringing = call_with("Desk", false, Phase::Incoming);
        assert_eq!(testing.step(&ringing, much_later), Step::Answer);
        assert_eq!(testing.step(&ringing, much_later), Step::Wait);
        let in_call = call_with("Desk", false, Phase::InCall);
        assert_eq!(testing.step(&in_call, much_later), Step::Answered);
        let after = much_later + Duration::from_secs(60);
        assert_eq!(testing.step(&in_call, after), Step::HangUp);
    }

    #[test]
    fn hang_up_after_takes_whole_seconds() {
        assert_eq!(seconds("120"), Some(Duration::from_secs(120)));
        assert_eq!(seconds("1.5"), None);
        assert_eq!(seconds("-1"), None);
    }
}
