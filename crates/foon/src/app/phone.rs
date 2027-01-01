//! foon on a phone: one window for everything, clear of the system's bars, with its permissions, Back, and calls that go on behind other apps.

use std::sync::OnceLock;

use iced::{Padding, Size, Task, window};
use scramble_system::awake::{self, Awake, Hold};
use scramble_system::permissions::{self, Permission};
use scramble_ui::mobile::{self, Event, Screen};
use tslan_av_calling::Phase;

use super::call::CallAction;
use super::internet::LinkAction;
use super::{Content, Foon, Message};
use crate::home_view::HomeAction;

#[cfg(target_os = "android")]
#[path = "phone_android.rs"]
mod platform;
#[cfg(target_os = "ios")]
#[path = "phone_ios.rs"]
mod platform;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod platform {
    pub fn device_name() -> Option<String> {
        None
    }

    pub fn is_computer() -> bool {
        false
    }

    pub fn keep_call(_name: Option<&str>) {}

    pub fn set_turned(_quarters: u8) {}
}

#[cfg(target_os = "ios")]
pub(crate) use platform::front_cameras;

const PHONE: bool = cfg!(any(target_os = "android", target_os = "ios"));

/// Android asks before an app shows notifications, which ring there; an iPhone's call screen needs no asking.
const ASKS_TO_NOTIFY: bool = !cfg!(target_os = "ios");

#[derive(Default)]
pub(crate) struct Phone {
    /// The one real window; the others only show in it.
    pub(crate) window: Option<window::Id>,
    pub(crate) insets: Padding,
    pub(crate) dark: bool,
    awake: Option<Hold>,
    /// The call the system was last told of, by its caller.
    kept: Option<String>,
    /// The person was just asked, whatever they answered.
    asked: bool,
}

/// `FOON_ONE_WINDOW` asks a development build for the phone's one window on a computer.
pub(crate) fn one_window() -> bool {
    static ASKED: OnceLock<bool> = OnceLock::new();
    PHONE
        || *ASKED.get_or_init(|| {
            !crate::paths::PRODUCTION && std::env::var_os("FOON_ONE_WINDOW").is_some()
        })
}

/// Whether foon reads as on a phone: on Android's laptops everything is in one window too, yet they are computers.
pub(crate) fn on_phone() -> bool {
    static COMPUTER: OnceLock<bool> = OnceLock::new();
    one_window() && !*COMPUTER.get_or_init(platform::is_computer)
}

/// `padding`, further in where the system's bars are.
pub(crate) fn beyond(insets: Padding, padding: impl Into<Padding>) -> Padding {
    let padding = padding.into();
    Padding {
        top: insets.top + padding.top,
        right: insets.right + padding.right,
        bottom: insets.bottom + padding.bottom,
        left: insets.left + padding.left,
    }
}

/// The name of this phone or computer, which calls show until Settings name another.
pub(crate) fn device_name() -> String {
    static NAME: OnceLock<String> = OnceLock::new();
    NAME.get_or_init(|| platform::device_name().unwrap_or_else(avb_media::computer_name))
        .clone()
}

/// The link another app opened foon by, also where `foon:` stands in for its `https:`.
fn call_link(file: &mobile::File) -> Option<String> {
    let address = file.address();
    match address.strip_prefix("foon:") {
        Some(rest) => Some(format!("https:{rest}")),
        None => file.is_link().then(|| address.into_owned()),
    }
}

/// What needs permissions, and which.
fn needs(message: &Message) -> &'static [Permission] {
    match message {
        Message::Call(CallAction::Accept) | Message::Home(HomeAction::Link(LinkAction::Open)) => {
            &[Permission::Camera, Permission::Microphone]
        }
        Message::Home(HomeAction::OpenMirror) => &[Permission::Camera],
        Message::Home(HomeAction::Link(LinkAction::Make)) if ASKS_TO_NOTIFY => {
            &[Permission::Notifications]
        }
        _ => &[],
    }
}

impl Foon {
    /// The size of the one window, once it is there and must show everything.
    pub(super) fn phone_size(&self) -> Option<Size> {
        let window = self.phone.window.filter(|_| one_window())?;
        self.windows.get(&window).map(|window| window.size)
    }

    pub(super) fn close_window(&self, id: window::Id) -> Task<Message> {
        if one_window() && self.phone.window != Some(id) {
            return Task::done(Message::WindowClosed(id));
        }
        window::close(id)
    }

    /// The window whose content shows in the real window `id`: a call over the mirror, over home.
    pub(super) fn on_screen(&self, id: window::Id) -> window::Id {
        if !one_window() {
            return id;
        }
        self.window_showing(|content| matches!(content, Content::Call(_)))
            .or_else(|| self.window_showing(|content| matches!(content, Content::Mirror(_))))
            .unwrap_or(id)
    }

    /// Asks for the permissions `message` needs, which then goes on whatever the answer: the call says what it lacks.
    pub(super) fn ask_first(&mut self, message: &Message) -> Option<Task<Message>> {
        let needed = needs(message);
        if !PHONE || self.phone.asked || needed.is_empty() || permissions::allowed(needed) {
            return None;
        }
        let mut asked = needed.to_vec();
        if ASKS_TO_NOTIFY && !asked.contains(&Permission::Notifications) {
            asked.push(Permission::Notifications);
        }
        let then = message.clone();
        Some(Task::perform(
            async move { permissions::ask(&asked).await },
            move |_| Message::Permitted(Box::new(then.clone())),
        ))
    }

    pub(super) fn permitted(&mut self, then: Message) -> Task<Message> {
        self.phone.asked = true;
        let task = self.handle(then);
        self.phone.asked = false;
        task
    }

    pub(super) fn system_said(&mut self, event: Event) -> Task<Message> {
        match event {
            Event::Insets(insets) => {
                let grew = insets.bottom > self.phone.insets.bottom;
                self.phone.insets = insets;
                if grew {
                    return mobile::scroll_to_focused();
                }
            }
            Event::Turned(quarters) => platform::set_turned(quarters),
            Event::Opened(files) => {
                // The link waits for a press of Call, as any web page can open it.
                if let Some(link) = files.iter().rev().find_map(call_link) {
                    self.close_settings();
                    let typed = self.link_action(LinkAction::Typed(link));
                    let mirror =
                        self.close_showing(|content| matches!(content, Content::Mirror(_)));
                    return Task::batch([typed, mirror]);
                }
            }
            Event::Leaving => self.save_settings(),
        }
        Task::none()
    }

    /// Back closes what shows over home; a call goes on behind the home screen, and never ends by it.
    pub(super) fn back(&mut self) -> Task<Message> {
        if let Some(call) = self.shown_call() {
            if matches!(call.phase, Phase::Ended(_)) {
                return self.call_action(CallAction::Close);
            }
        } else if self
            .window_showing(|content| matches!(content, Content::Mirror(_)))
            .is_some()
        {
            return self.close_showing(|content| matches!(content, Content::Mirror(_)));
        } else if self.settings_open {
            self.close_settings();
            return Task::none();
        }
        mobile::move_to_background();
        Task::none()
    }

    /// Keeps the screen on and the call going behind other apps while there is one, and the system's bars readable.
    pub(super) fn follow_phone(&mut self) {
        if !one_window() {
            return;
        }
        let pictures = self
            .call_media_mut()
            .is_some_and(|media| media.shows_pictures());
        mobile::dress(Screen {
            dark: self.phone.dark || pictures,
            ..Screen::default()
        });
        let call = self
            .shown_call()
            .filter(|call| !matches!(call.phase, Phase::Ended(_)));
        if call.is_none() {
            if self.phone.awake.take().is_some() || super::waking::rang_for_nothing() {
                super::waking::behind_lock();
            }
        } else if PHONE && self.phone.awake.is_none() {
            self.phone.awake = awake::hold(Awake::Screen, "run.foon", "").ok();
        }
        let kept = call
            .filter(|call| call.outgoing || call.phase == Phase::InCall)
            .map(|call| call.name);
        if kept != self.phone.kept {
            platform::keep_call(kept.as_deref());
            self.phone.kept = kept;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_opens_the_camera_or_microphone_asks_for_them() {
        assert_eq!(needs(&Message::Call(CallAction::Accept)).len(), 2);
        assert_eq!(needs(&Message::Home(HomeAction::OpenMirror)).len(), 1);
        assert_eq!(
            needs(&Message::Home(HomeAction::Link(LinkAction::Make))),
            [Permission::Notifications]
        );
        assert!(needs(&Message::Call(CallAction::Decline)).is_empty());
        assert!(needs(&Message::Back).is_empty());
    }
}
