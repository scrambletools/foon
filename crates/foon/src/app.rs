//! The iced app: the home window listing the computers to call and the call links, Settings, and a call's window.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use iced::window::{self, settings::PlatformSpecific};
use iced::{Color, Element, Event, Size, Subscription, Task, Theme, event};
use scramble_ui::omarchy;

use crate::External;
use crate::home_view::HomeAction;
use crate::mirror_view::MirrorAction;
use crate::paths::PRODUCTION;
use crate::settings::Settings;
use crate::settings_view::SettingsMessage;
use crate::tray::{Asked, Tray};

pub(crate) mod call;
pub(crate) mod internet;
mod link_test;
pub(crate) mod mirror;
mod network;
pub(crate) mod phone;
pub(crate) mod picture;
#[cfg(target_os = "macos")]
mod send;
mod test_call;
mod timing;
mod waking;

#[cfg(target_os = "ios")]
pub(crate) use waking::listen as listen_for_calls;

pub use link_test::LinkTest;
#[cfg(target_os = "macos")]
pub use send::camera_test;
pub use test_call::{TestCall, seconds};

/// foon's id, reversed domain style: its desktop entry and bus name on Linux, and its bundle ID on a Mac.
#[cfg_attr(
    any(windows, target_os = "android", target_os = "ios"),
    allow(dead_code)
)]
pub const APP_ID: &str = if PRODUCTION {
    "run.foon"
} else {
    "run.foon.dev"
};

/// foon's own color, where the desktop gives no accent and none is picked in Settings.
pub(crate) const FOON_SEED: Color = Color::from_rgb8(0x00, 0x87, 0x7a);

const HOME_WINDOW: Size = Size::new(420.0, 560.0);

/// How often a call's window looks again at whether the other side's pictures still come.
const TICK: Duration = Duration::from_millis(250);

pub(crate) struct Window {
    pub(crate) content: Content,
    pub(crate) size: Size,
}

pub(crate) enum Content {
    Home,
    Call(Box<call::CallMedia>),
    /// This computer's camera, shown to the person here alone.
    Mirror(Box<mirror::Mirror>),
}

#[derive(Debug, Clone)]
pub enum Message {
    External(External),
    Call(call::CallAction),
    Home(HomeAction),
    Mirror(MirrorAction),
    Settings(SettingsMessage),
    WindowClosed(window::Id),
    CloseRequested(window::Id),
    Resized(window::Id, Size),
    /// Escape, where nothing in the window took it: it closes the mirror, or Settings, as in plaa and prev.
    Escape(window::Id),
    Tick,
    /// What a phone's system tells.
    System(scramble_ui::mobile::Event),
    /// A phone's Back.
    Back,
    /// The person answered whether foon may use the camera and microphone, which this waited for.
    Permitted(Box<Message>),
    /// A package AVB calls need was installed or removed.
    AvbHelpers,
    SystemTheme(iced::theme::Mode),
    SystemAccent(Option<(u8, u8, u8)>),
    /// Whether the system lets apps animate, where it says.
    AnimationsEnabled(Option<bool>),
    Interfaces(Vec<avb_media::Interface>),
    Cameras(Vec<crate::camera::Local>),
    InternetCameras(Vec<scramble_media::capture::Camera>),
    Microphones(Vec<scramble_media::record::InputDevice>),
    Speakers(Vec<scramble_media::OutputDevice>),
    /// Cisco's OpenH264 was downloaded, or why not.
    OpenH264(Result<std::path::PathBuf, String>),
}

pub struct Foon {
    pub(crate) settings: Settings,
    settings_path: Option<PathBuf>,
    pub(crate) settings_error: Option<String>,
    pub(crate) windows: BTreeMap<window::Id, Window>,
    theme: Theme,
    omarchy_dir: Option<PathBuf>,
    pub(crate) omarchy: Option<omarchy::Palette>,
    system_mode: iced::theme::Mode,
    pub(crate) system_accent: Option<Color>,
    /// Whether the system lets apps animate; Settings' Animations need it too.
    pub(crate) system_animations: bool,
    /// Started for a ring or at login: foon goes once its windows close.
    background: bool,
    /// Whether Settings shows over the home window, and which of its tabs.
    pub(crate) settings_open: bool,
    pub(crate) settings_tab: crate::settings_view::SettingsTab,
    /// Checks for, downloads and installs foon's releases, from Settings.
    pub(crate) updater: scramble_ui::update::Updater,
    /// Whether Update and Restart waits for a call, as last told to the updater.
    updates_held: bool,
    pub(crate) avb: Option<avb_media::Network>,
    pub(crate) calling: Option<tslan_av_calling::Calling>,
    pub(crate) avb_error: Option<String>,
    /// The packages AVB calls need that are not installed, without which they are off.
    pub(crate) avb_missing: Vec<&'static str>,
    pub(crate) avb_snapshot: Arc<avb_media::Snapshot>,
    pub(crate) calls: tslan_av_calling::Snapshot,
    pub(crate) interfaces: Vec<avb_media::Interface>,
    pub(crate) call_name_applied: Option<String>,
    pub(crate) call_listing: bool,
    /// The interface avb-endpointd was last asked to take calls on for foon.
    #[cfg_attr(not(target_os = "linux"), allow(dead_code))]
    pub(crate) offered_on: Option<String>,
    pub(crate) ringer: Option<scramble_media::ring::Ringer>,
    /// The ring tone playing once from Settings, so it can be heard.
    pub(crate) ring_sample: Option<scramble_media::ring::Ringer>,
    /// Whether the ring volume slider moved since it was last let go.
    pub(crate) ring_volume_moved: bool,
    /// The sound outputs calls can ring and play on.
    pub(crate) speakers: Vec<scramble_media::OutputDevice>,
    pub(crate) call_muted: bool,
    pub(crate) call_camera_off: bool,
    /// The next AVB call rung from here lets its callee see and hear this side while it rings.
    pub(crate) avb_preview: bool,
    pub(crate) call_ended: Option<u64>,
    pub(crate) call_preview: Option<std::sync::mpsc::Receiver<scramble_media::LiveItem>>,
    pub(crate) tray: Option<Tray>,
    #[cfg(target_os = "macos")]
    in_dock: bool,
    /// The cameras avb-endpointd lists on the interface calls are taken on.
    pub(crate) cameras: Vec<crate::camera::Local>,
    #[cfg(target_os = "linux")]
    pub(crate) camera: Option<crate::camera::Camera>,
    /// This side's own picture in a call, from avb-endpointd, and when foon last looked for it.
    #[cfg(target_os = "linux")]
    pub(crate) self_view: Option<crate::self_view::SelfView>,
    #[cfg(target_os = "linux")]
    pub(crate) self_view_looked: Option<std::time::Instant>,
    #[cfg(target_os = "macos")]
    pub(crate) video_sending: Option<send::VideoSending>,
    /// The latency each camera's pictures were last timed at, coded or raw, for the next call to start from, kept between runs.
    #[cfg(target_os = "macos")]
    pub(crate) picture_latencies: timing::Latencies,
    /// The format the call's pictures last went in, while it lasts.
    #[cfg(target_os = "macos")]
    pub(crate) sent_format: Option<avb_media::StreamFormat>,
    /// A development build's test call, until it is over.
    pub(crate) testing: Option<test_call::Testing>,
    /// Calls over the internet, while Settings have them on, or why they couldn't start.
    pub(crate) internet: Option<internet::Internet>,
    pub(crate) internet_error: Option<String>,
    pub(crate) link_form: internet::LinkForm,
    /// The cameras and microphones an internet call can send.
    pub(crate) internet_cameras: Vec<scramble_media::capture::Camera>,
    pub(crate) microphones: Vec<scramble_media::record::InputDevice>,
    /// Cisco's OpenH264, as Settings turn it on and foon downloads it.
    pub(crate) openh264: crate::openh264::State,
    /// A development build's internet test call, until it is over.
    pub(crate) link_testing: Option<link_test::LinkTesting>,
    pub(crate) phone: phone::Phone,
}

impl Foon {
    /// foon as it starts; `background` when started for a ring or at login, with no window of its own.
    pub fn boot(
        omarchy_dir: Option<PathBuf>,
        background: bool,
        test_call: Option<TestCall>,
        link_test: Option<(
            LinkTest,
            Option<Duration>,
            internet_calling::Routing,
            Option<Duration>,
        )>,
    ) -> (Foon, Task<Message>) {
        crate::i18n::label_components();
        let settings_path = crate::paths::config_file();
        let (mut settings, mut settings_error) = match &settings_path {
            Some(path) => match Settings::load(path) {
                Ok(settings) => (settings, None),
                Err(error) => (Settings::default(), Some(error.to_string())),
            },
            None => (Settings::default(), None),
        };
        let plaa =
            crate::paths::plaa_config_file().and_then(|path| std::fs::read_to_string(path).ok());
        if settings_error.is_none()
            && settings.take_from_plaa(plaa.as_deref())
            && let Some(path) = &settings_path
            && let Err(error) = settings.save_to(path)
        {
            settings_error = Some(error.to_string());
        }
        let offered_on = settings.interface.clone();
        let mut foon = Foon {
            settings,
            settings_path,
            settings_error,
            windows: BTreeMap::new(),
            theme: Theme::Dark,
            omarchy_dir,
            omarchy: None,
            system_mode: iced::theme::Mode::Dark,
            system_accent: None,
            system_animations: true,
            background,
            settings_open: false,
            settings_tab: crate::settings_view::SettingsTab::default(),
            updater: scramble_ui::update::Updater::new(crate::update::app()),
            updates_held: false,
            avb: None,
            calling: None,
            avb_error: None,
            avb_missing: Vec::new(),
            avb_snapshot: Arc::new(avb_media::Snapshot::default()),
            calls: tslan_av_calling::Snapshot::default(),
            interfaces: Vec::new(),
            call_name_applied: None,
            call_listing: false,
            offered_on,
            ringer: None,
            ring_sample: None,
            ring_volume_moved: false,
            speakers: Vec::new(),
            call_muted: false,
            call_camera_off: false,
            avb_preview: false,
            call_ended: None,
            call_preview: None,
            tray: None,
            #[cfg(target_os = "macos")]
            in_dock: true,
            cameras: Vec::new(),
            #[cfg(target_os = "linux")]
            camera: None,
            #[cfg(target_os = "linux")]
            self_view: None,
            #[cfg(target_os = "linux")]
            self_view_looked: None,
            #[cfg(target_os = "macos")]
            video_sending: None,
            #[cfg(target_os = "macos")]
            picture_latencies: crate::paths::picture_latencies()
                .map(|path| timing::Latencies::load(&path))
                .unwrap_or_default(),
            #[cfg(target_os = "macos")]
            sent_format: None,
            testing: test_call.map(|call| test_call::Testing::new(call, std::time::Instant::now())),
            internet: None,
            internet_error: None,
            link_form: internet::LinkForm::default(),
            internet_cameras: Vec::new(),
            microphones: Vec::new(),
            openh264: crate::openh264::State::Off,
            link_testing: link_test.map(|(test, hang_up_after, routing, preview)| {
                link_test::LinkTesting::new(test, hang_up_after, routing, preview)
            }),
            phone: phone::Phone::default(),
        };
        foon.apply_looks();
        foon.reload_omarchy();
        foon.apply_avb();
        foon.apply_internet();
        let system = iced::system::theme().map(Message::SystemTheme);
        let accent = Task::perform(scramble_ui::desktop::accent_color(), Message::SystemAccent);
        let motion = Task::perform(
            scramble_ui::desktop::animations_enabled(),
            Message::AnimationsEnabled,
        );
        let mut tasks = vec![
            system,
            accent,
            motion,
            crate::redraws(),
            refresh_interfaces(),
            foon.follow_openh264(),
        ];
        if !background {
            tasks.push(foon.show_home());
        } else if !foon.keeps_running() {
            // Started at login on a Mac with calls or its menu bar item turned off since.
            #[cfg(target_os = "macos")]
            crate::post(External::WokenIdle);
        }
        #[cfg(target_os = "macos")]
        foon.follow_dock();
        tasks.push(foon.show_picture());
        (foon, Task::batch(tasks))
    }

    pub(crate) fn new_window(
        &mut self,
        size: Size,
        content: Content,
    ) -> (window::Id, Task<Message>) {
        if let Some(size) = self.phone_size() {
            let id = window::Id::unique();
            self.windows.insert(id, Window { content, size });
            return (id, Task::none());
        }
        let (id, opened) = window::open(window::Settings {
            size,
            min_size: Some(Size::new(320.0, 240.0)),
            icon: window_icon(),
            platform_specific: platform_settings(),
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        self.windows.insert(id, Window { content, size });
        self.phone.window.get_or_insert(id);
        (id, opened.discard())
    }

    /// Closes the window showing what `wanted` picks, as its own close button asks.
    pub(crate) fn close_showing(&self, wanted: impl Fn(&Content) -> bool) -> Task<Message> {
        self.window_showing(wanted)
            .map_or_else(Task::none, |id| self.close_window(id))
    }

    fn window_showing(&self, wanted: impl Fn(&Content) -> bool) -> Option<window::Id> {
        self.windows
            .iter()
            .find(|(_, window)| wanted(&window.content))
            .map(|(id, _)| *id)
    }

    /// Opens the home window, or brings it forward.
    fn show_home(&mut self) -> Task<Message> {
        if let Some(id) = self.window_showing(|content| matches!(content, Content::Home)) {
            return bring_forward(id);
        }
        let (id, opened) = self.new_window(HOME_WINDOW, Content::Home);
        Task::batch([opened, window::gain_focus(id)])
    }

    /// Opens Settings over the home window, which opens or comes forward for it, as plaa's Settings show over its window.
    fn show_settings(&mut self) -> Task<Message> {
        self.background = false;
        self.settings_open = true;
        Task::batch([
            self.show_home(),
            refresh_interfaces(),
            self.refresh_cameras(),
            refresh_internet_cameras(),
            refresh_microphones(),
            refresh_speakers(),
        ])
    }

    /// Closes Settings, and what was typed there is saved and takes effect.
    pub(crate) fn close_settings(&mut self) {
        if std::mem::take(&mut self.settings_open) {
            self.save_settings();
            self.apply_call_name();
            self.apply_internet_changes();
        }
    }

    /// Reads again the cameras avb-endpointd lists on the interface calls are taken on.
    pub(crate) fn refresh_cameras(&self) -> Task<Message> {
        let Some(interface) = self.settings.interface.clone() else {
            return Task::done(Message::Cameras(Vec::new()));
        };
        Task::perform(
            async move {
                let (sender, receiver) = iced::futures::channel::oneshot::channel();
                std::thread::spawn(move || {
                    let _ = sender.send(crate::camera::cameras(&interface));
                });
                receiver.await.unwrap_or_default()
            },
            Message::Cameras,
        )
    }

    /// Whether foon stays running with no window: in the tray or menu bar while Settings say so, and never on Windows, which has no tray icon yet.
    pub(crate) fn keeps_running(&self) -> bool {
        !cfg!(windows) && !phone::one_window() && self.settings.tray
    }

    /// Keeps Update and Restart from quitting foon while a call rings or lasts.
    fn hold_updates(&mut self) {
        let held = !self.call_free();
        if held != self.updates_held {
            self.updates_held = held;
            self.updater
                .hold(held.then(|| crate::fl!("settings-update-held")));
        }
    }

    /// Ends a call under way, leaves the network and quits.
    pub(crate) fn quit(&mut self) -> Task<Message> {
        if let Some(calling) = &self.calling {
            calling.leave();
        }
        // Leaves an internet call too, so the other side hears it end.
        self.internet = None;
        waking::release();
        self.ringer = None;
        #[cfg(target_os = "linux")]
        {
            self.camera = None;
        }
        #[cfg(target_os = "macos")]
        {
            self.video_sending = None;
        }
        self.calling = None;
        self.avb = None;
        // iced can't leave iOS's loop.
        #[cfg(target_os = "ios")]
        std::process::exit(0);
        #[cfg(not(target_os = "ios"))]
        iced::exit()
    }

    fn quit_if_unseen(&mut self) -> Task<Message> {
        if self.windows.is_empty() && !self.keeps_running() {
            self.quit()
        } else {
            Task::none()
        }
    }

    /// Shows the tray icon or menu bar item, with the computers to call, while foon keeps running.
    fn refresh_tray(&mut self) {
        if !self.keeps_running() {
            self.tray = None;
            return;
        }
        let menu = crate::tray::Menu {
            computers: self
                .calls
                .callable
                .iter()
                .map(|callable| (callable.entity, callable.name.clone()))
                .collect(),
            free: self.call_free(),
        };
        match &mut self.tray {
            Some(tray) => tray.show(menu),
            None => self.tray = Some(Tray::start(menu)),
        }
    }

    /// Keeps foon in the Dock while it has a window, or no menu bar item to reach it by.
    #[cfg(target_os = "macos")]
    fn follow_dock(&mut self) {
        let shown = !self.windows.is_empty() || !self.keeps_running();
        if shown != self.in_dock {
            self.in_dock = shown;
            crate::dock_macos::show(shown);
        }
    }

    /// Hands the settings that change how components look to scramble-ui.
    pub(crate) fn apply_looks(&self) {
        scramble_ui::component::set_floating_bars(self.settings.overlay);
        scramble_ui::component::set_floating_transparency(self.settings.overlay_transparency);
        scramble_ui::shape::set_surface(self.settings.corner_radius);
        scramble_ui::motion::set_reduced(!self.settings.animations || !self.system_animations);
    }

    fn reload_omarchy(&mut self) {
        self.omarchy = self.omarchy_dir.as_deref().and_then(omarchy::load);
        self.refresh_theme();
    }

    /// Rebuilds the scheme after a setting, the system's mode or accent, or the Omarchy theme changed.
    pub(crate) fn refresh_theme(&mut self) {
        let (seed, dark) = scramble_ui::appearance::choose(scramble_ui::appearance::Inputs {
            appearance: self.settings.appearance,
            system_accent: self.settings.system_accent,
            omarchy: self.omarchy.as_ref(),
            system_accent_color: self.system_accent,
            system_dark: self.system_mode == iced::theme::Mode::Dark,
            chosen_accent: crate::settings_view::chosen_accent(&self.settings),
        });
        self.phone.dark = dark;
        self.theme = scramble_ui::scheme::theme("foon".to_owned(), seed, dark);
    }

    pub(crate) fn save_settings(&mut self) {
        if let Some(path) = &self.settings_path {
            self.settings_error = self
                .settings
                .save_to(path)
                .err()
                .map(|error| error.to_string());
        }
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        let task = self.handle(message);
        // Before a call's camera opens below.
        let mirror = self.follow_mirror();
        self.hold_updates();
        self.refresh_tray();
        self.follow_test_call();
        self.follow_link_test();
        self.list_callable();
        self.follow_phone();
        #[cfg(target_os = "linux")]
        {
            let in_call = self.avb_sends();
            let on = in_call && !self.call_camera_off;
            if let Some(camera) = &mut self.camera {
                // In a call foon wins, so its camera off and mute hold sharing off too, held first so the camera never opens between.
                camera.follow_call(in_call, self.call_camera_off, self.call_muted);
                camera.set_unmuted(on);
            }
            self.follow_self_view(on);
        }
        #[cfg(target_os = "macos")]
        {
            self.follow_sending();
            self.follow_dock();
        }
        Task::batch([task, mirror])
    }

    fn handle(&mut self, message: Message) -> Task<Message> {
        if let Some(ask) = self.ask_first(&message) {
            return ask;
        }
        match message {
            Message::External(External::OmarchyThemeChanged) => {
                self.reload_omarchy();
                Task::none()
            }
            Message::External(External::Avb) => {
                self.avb_changed();
                self.follow_call()
            }
            Message::External(External::Internet) => self.internet_changed(),
            Message::External(External::InternetRate(bits)) => {
                self.internet_rate(bits);
                Task::none()
            }
            Message::External(External::InternetKeyframe) => {
                self.internet_keyframe();
                Task::none()
            }
            Message::External(External::NextToken) => {
                self.next_token();
                Task::none()
            }
            Message::External(External::Call(parameter, flags)) => {
                self.rung(&parameter, flags);
                Task::none()
            }
            Message::External(External::CallEndedShown(id)) => self.call_ended_shown(id),
            // The call's pictures need nothing but drawing, and the mirror's window says how its camera stands as it is drawn.
            Message::External(External::CallPlayer(_) | External::Mirror) => Task::none(),
            Message::External(External::Activate) => {
                self.background = false;
                self.show_home()
            }
            #[cfg(unix)]
            Message::External(External::Terminate) => self.quit(),
            #[cfg(target_os = "macos")]
            Message::External(External::Settings) => self.show_settings(),
            Message::External(External::Tray(Asked::Open)) => {
                self.background = false;
                self.show_home()
            }
            Message::External(External::Tray(Asked::Call(entity))) => {
                self.ring_computer(entity);
                Task::none()
            }
            Message::External(External::Tray(Asked::Quit)) => self.quit(),
            Message::External(External::WokenIdle) => {
                if self.calls.call.is_some() {
                    Task::none()
                } else {
                    self.quit_if_unseen()
                }
            }
            Message::Call(action) => self.call_action(action),
            Message::Home(HomeAction::Ring(entity)) => {
                self.ring_computer(entity);
                Task::none()
            }
            Message::Home(HomeAction::Preview(on)) => {
                self.avb_preview = on;
                Task::none()
            }
            Message::Home(HomeAction::PreviewFrom(entity, on)) => {
                self.settings.preview_from(entity.0, on);
                self.save_settings();
                if let Some(calling) = &self.calling {
                    calling.preview_from(self.previewed_computers());
                }
                Task::none()
            }
            Message::Home(HomeAction::OpenMirror) => self.show_mirror(),
            Message::Home(HomeAction::OpenSettings) => self.show_settings(),
            Message::Home(HomeAction::Close) => {
                self.close_showing(|content| matches!(content, Content::Home))
            }
            Message::Home(HomeAction::Link(action)) => self.link_action(action),
            Message::Mirror(MirrorAction::Close) => {
                self.close_showing(|content| matches!(content, Content::Mirror(_)))
            }
            Message::Settings(message) => self.settings_update(message),
            Message::CloseRequested(id) => self.close_window(id),
            Message::WindowClosed(id) => {
                let Some(closed) = self.windows.remove(&id) else {
                    return Task::none();
                };
                match closed.content {
                    Content::Call(_) => self.call_window_closed(),
                    Content::Home => self.close_settings(),
                    // Its camera closes as it drops.
                    Content::Mirror(_) => {}
                }
                if self.phone.window == Some(id) && phone::one_window() {
                    return self.quit();
                }
                self.quit_if_unseen()
            }
            Message::Escape(id) => {
                let id = self.on_screen(id);
                let mirror = self
                    .windows
                    .get(&id)
                    .is_some_and(|window| matches!(window.content, Content::Mirror(_)));
                if mirror {
                    return self.close_window(id);
                }
                self.close_settings();
                Task::none()
            }
            Message::Resized(_, size) if phone::one_window() => {
                for window in self.windows.values_mut() {
                    window.size = size;
                }
                self.turn_mirror();
                Task::none()
            }
            Message::Resized(id, size) => {
                if let Some(window) = self.windows.get_mut(&id) {
                    window.size = size;
                }
                Task::none()
            }
            Message::System(event) => self.system_said(event),
            Message::Back => self.back(),
            Message::Permitted(then) => self.permitted(*then),
            #[cfg(target_os = "android")]
            Message::External(External::Removed) => self.call_action(call::CallAction::Leave),
            #[cfg(target_os = "ios")]
            Message::External(External::Muted(muted)) => {
                if self.on_internet() && self.call_muted != muted {
                    self.internet_call_action(call::CallAction::ToggleMute);
                }
                Task::none()
            }
            Message::Tick => {
                if let Some(media) = self.call_media_mut() {
                    media.start_resting();
                }
                Task::none()
            }
            Message::AvbHelpers => {
                self.apply_avb();
                Task::batch([refresh_interfaces(), self.refresh_cameras()])
            }
            Message::SystemTheme(mode) => {
                self.system_mode = mode;
                self.refresh_theme();
                Task::none()
            }
            Message::SystemAccent(accent) => {
                self.system_accent =
                    accent.map(|(red, green, blue)| Color::from_rgb8(red, green, blue));
                self.refresh_theme();
                Task::none()
            }
            Message::AnimationsEnabled(enabled) => {
                self.system_animations = enabled.unwrap_or(true);
                self.apply_looks();
                Task::none()
            }
            Message::Interfaces(interfaces) => {
                self.interfaces = interfaces;
                Task::none()
            }
            Message::Cameras(cameras) => {
                self.cameras = cameras;
                Task::none()
            }
            Message::InternetCameras(cameras) => {
                self.internet_cameras = cameras;
                Task::none()
            }
            Message::Microphones(microphones) => {
                self.microphones = microphones;
                Task::none()
            }
            Message::Speakers(speakers) => {
                self.speakers = speakers;
                Task::none()
            }
            Message::OpenH264(result) => {
                if self.settings.openh264 {
                    self.openh264 = match result {
                        Ok(path) => crate::openh264::State::Ready(path),
                        Err(error) => crate::openh264::State::Failed(error),
                    };
                }
                Task::none()
            }
        }
    }

    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        let id = self.on_screen(id);
        let Some(window) = self.windows.get(&id) else {
            return iced::widget::space().into();
        };
        match &window.content {
            Content::Home => {
                let home = crate::home_view::view(self).map(Message::Home);
                if self.settings_open {
                    iced::widget::stack![
                        home,
                        self.settings_dialog(window.size).map(Message::Settings)
                    ]
                    .into()
                } else {
                    home
                }
            }
            Content::Call(media) => crate::call_view::view(
                self.shown_call().as_ref(),
                media,
                (self.call_muted, self.call_camera_off),
                self.shown_preview(),
                self.call_sound_notices(),
                window.size,
                crate::call_view::Controls {
                    floating: self.settings.overlay,
                    shown: media.controls_shown(self.settings.overlay_delay()),
                    transparency: self.settings.overlay_transparency,
                },
                self.phone.insets,
            )
            .map(Message::Call),
            Content::Mirror(mirror) => crate::mirror_view::view(
                mirror,
                phone::one_window() || !scramble_ui::desktop::draws_title_bars(),
                self.phone.insets,
            )
            .map(Message::Mirror),
        }
    }

    pub fn title(&self, id: window::Id) -> String {
        let base = match self.windows.get(&id).map(|window| &window.content) {
            Some(Content::Call(_)) => self
                .shown_call()
                .map_or_else(|| crate::fl!("action-call"), |call| call.name),
            Some(Content::Mirror(_)) => crate::fl!("mirror-title"),
            _ => crate::fl!("app-name"),
        };
        if PRODUCTION || picture::asked().is_some() {
            base
        } else {
            format!("{base} (dev)")
        }
    }

    pub fn theme(&self, _id: window::Id) -> Option<Theme> {
        Some(self.theme.clone())
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let ticking = self.windows.values().any(
            |window| matches!(&window.content, Content::Call(media) if media.shows_pictures()),
        );
        let timer = if ticking {
            Subscription::run(ticks).map(|()| Message::Tick)
        } else {
            Subscription::none()
        };
        let helpers = if self.avb_missing.is_empty() {
            Subscription::none()
        } else {
            Subscription::run(crate::avb_helpers::changes).map(|()| Message::AvbHelpers)
        };
        Subscription::batch([
            timer,
            helpers,
            scramble_ui::mobile::events().map(Message::System),
            iced::system::theme_changes().map(Message::SystemTheme),
            Subscription::run(scramble_ui::desktop::accent_changes).map(Message::SystemAccent),
            Subscription::run(crate::external_events).map(Message::External),
            window::close_events().map(Message::WindowClosed),
            window::close_requests().map(Message::CloseRequested),
            event::listen_with(|event, status, id| match event {
                Event::Window(window::Event::Resized(size)) => Some(Message::Resized(id, size)),
                Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape),
                    ..
                }) if status == event::Status::Ignored => Some(Message::Escape(id)),
                Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key: iced::keyboard::Key::Named(iced::keyboard::key::Named::BrowserBack),
                    ..
                }) if phone::one_window() => Some(Message::Back),
                _ => None,
            }),
        ])
    }
}

/// Brings an open window forward, restoring it first, as Windows focuses no minimized window.
fn bring_forward(id: window::Id) -> Task<Message> {
    Task::batch([window::minimize(id, false), window::gain_focus(id)])
}

/// The cameras an internet call can send, found off the interface's thread.
fn refresh_internet_cameras() -> Task<Message> {
    Task::perform(
        async {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(internet::cameras());
            });
            receiver.await.unwrap_or_default()
        },
        Message::InternetCameras,
    )
}

/// The microphones an internet call can send, found off the interface's thread: the system's inputs, not what its outputs play.
fn refresh_microphones() -> Task<Message> {
    Task::perform(
        async {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let inputs = scramble_media::record::input_devices()
                    .into_iter()
                    .filter(|input| !input.id.ends_with(".monitor"))
                    .collect();
                let _ = sender.send(inputs);
            });
            receiver.await.unwrap_or_default()
        },
        Message::Microphones,
    )
}

/// The sound outputs calls can ring and play on, found off the interface's thread.
fn refresh_speakers() -> Task<Message> {
    Task::perform(
        async {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(scramble_media::output_devices());
            });
            receiver.await.unwrap_or_default()
        },
        Message::Speakers,
    )
}

/// The wired interfaces, found off the interface's thread.
fn refresh_interfaces() -> Task<Message> {
    Task::perform(
        async {
            let (sender, receiver) = iced::futures::channel::oneshot::channel();
            std::thread::spawn(move || {
                let _ = sender.send(avb_media::interfaces());
            });
            receiver.await.unwrap_or_default()
        },
        Message::Interfaces,
    )
}

#[cfg(target_os = "linux")]
fn platform_settings() -> PlatformSpecific {
    PlatformSpecific {
        application_id: APP_ID.to_owned(),
        ..PlatformSpecific::default()
    }
}

#[cfg(not(target_os = "linux"))]
fn platform_settings() -> PlatformSpecific {
    #[cfg_attr(target_os = "ios", allow(clippy::default_constructed_unit_structs))]
    PlatformSpecific::default()
}

/// foon's icon for its windows, the raw 64-pixel RGBA scripts/make-icons.sh writes.
fn window_icon() -> Option<window::Icon> {
    let pixels = include_bytes!("../../../data/icons/window-64.rgba");
    window::icon::from_rgba(pixels.to_vec(), 64, 64).ok()
}

/// A tick every `TICK` from a thread of its own, as iced's executor has no timers.
fn ticks() -> impl iced::futures::Stream<Item = ()> {
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    let _ = std::thread::Builder::new()
        .name("foon-tick".into())
        .spawn(move || {
            loop {
                std::thread::sleep(TICK);
                if sender.unbounded_send(()).is_err() {
                    return;
                }
            }
        });
    receiver
}
