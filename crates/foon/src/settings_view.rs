//! The Settings window, a tab at a time: the name calls show and the tray icon, the ring and call sound, AVB calls on the network, internet calls, and how foon looks.

use iced::widget::space;
use iced::{Center, Color, Element, Fill, Size, Task};
use scramble_ui::appearance::Appearance;
use scramble_ui::component::{self, Backdrop};
use scramble_ui::following::{Accent, Wanted};
use scramble_ui::settings::{
    self, Amount, Dialog, accent_row, appearance_row, error, field_row, footnote, note, slider_row,
    switch_row, switch_row_maybe, titled,
};
use scramble_ui::{Icon, column, dropdown, row};

use scramble_media::ring::Tone;

use crate::app::{FOON_SEED, Foon, Message};
use crate::paths::PRODUCTION;
use crate::settings::Settings;

/// The largest Settings grows over the home window, the size its own window had.
const DIALOG: Size = Size::new(520.0, 600.0);

/// The area under the tabs that scrolls, sent back to its top when another tab opens.
const SETTINGS_SCROLL: iced::advanced::widget::Id =
    iced::advanced::widget::Id::new("settings-scroll");

/// The tabs Settings shows one at a time, as plaa's do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    /// The name calls show, the tray icon and updates.
    #[default]
    General,
    /// The ring, and where call sound plays and comes from.
    Sound,
    /// AVB calls on this network; Windows has none yet.
    Network,
    Internet,
    Appearance,
}

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    Tab(SettingsTab),
    RingTone(Tone),
    /// How loud calls ring, in percent.
    RingVolume(f32),
    /// Plays the ring tone once, as calls would ring.
    PlayRing,
    /// The speaker's id, empty for the system's default.
    Speaker(String),
    Calls(bool),
    CallName(String),
    CallNameDone,
    Interface(Option<String>),
    Camera(String),
    Tray(bool),
    InternetCalls(bool),
    InternetCamera(String),
    InternetService(String),
    InternetServiceDone,
    OpenH264(bool),
    /// The microphone's id, empty for the system's default.
    Microphone(String),
    Close,
    /// What the updater's row asks or hears.
    Update(scramble_ui::update::Event),
    Appearance(Appearance),
    SystemAccent(bool),
    /// A color picked for the scheme, as "#RRGGBB".
    Accent(String),
    Overlay(bool),
    OverlayDelay(f32),
    OverlayTransparency(f32),
    CornerRadius(f32),
    Animations(bool),
    /// A slider was let go, so its value is saved.
    SliderReleased,
}

/// The color picked in Settings, else foon's own.
fn chosen_accent(settings: &Settings) -> Color {
    settings
        .accent_color
        .as_deref()
        .and_then(scramble_ui::appearance::hex_to_color)
        .unwrap_or(FOON_SEED)
}

/// What foon's settings say of its colors and of what moves.
pub(crate) fn wanted(settings: &Settings) -> Wanted {
    Wanted {
        appearance: settings.appearance,
        system_accent: settings.system_accent,
        accent: chosen_accent(settings),
        animations: settings.animations,
    }
}

impl Foon {
    /// Settings, a card over the home window of `size` with its own title and close button, dimmed around it, where a click closes it too, as plaa's Settings are.
    pub(crate) fn settings_dialog(&self) -> Element<'_, SettingsMessage> {
        // Icons, named in their tooltips, as five names don't fit foon's narrow window.
        let tab = |icon: Icon, label: String, which: SettingsTab| component::Tab {
            label: scramble_system::words::lasting(label),
            icon: Some(icon),
            selected: self.settings_tab == which,
            on_press: SettingsMessage::Tab(which),
        };
        let mut tabs = vec![
            tab(
                Icon::Tune,
                crate::fl!("settings-tab-general"),
                SettingsTab::General,
            ),
            tab(
                Icon::VolumeUp,
                crate::fl!("settings-tab-sound"),
                SettingsTab::Sound,
            ),
        ];
        if crate::paths::AVB {
            tabs.push(tab(
                Icon::Lan,
                crate::fl!("settings-tab-network"),
                SettingsTab::Network,
            ));
        }
        tabs.extend([
            tab(
                Icon::Language,
                crate::fl!("settings-tab-internet"),
                SettingsTab::Internet,
            ),
            tab(
                Icon::DarkMode,
                crate::fl!("settings-tab-appearance"),
                SettingsTab::Appearance,
            ),
        ]);
        let mut content = match self.settings_tab {
            SettingsTab::General => self.general_settings(),
            SettingsTab::Sound => self.sound_settings(),
            SettingsTab::Network => self.network_settings(),
            SettingsTab::Internet => self.internet_settings(),
            SettingsTab::Appearance => self.appearance_settings(),
        };
        if let Some(said) = &self.settings_error {
            content = content.push(error(said.clone()));
        }
        let build = env!("FOON_COMMIT").to_owned();
        let version = env!("CARGO_PKG_VERSION").to_owned();
        let version = if PRODUCTION {
            crate::fl!("settings-version", version = version, build = build)
        } else {
            crate::fl!(
                "settings-version-development",
                version = version,
                build = build
            )
        };
        settings::dialog(Dialog {
            title: crate::fl!("settings-title"),
            tabs,
            content: content.into(),
            footer: footnote(version),
            on_close: SettingsMessage::Close,
            size: DIALOG,
            scroll: Some(SETTINGS_SCROLL),
        })
    }

    /// The name calls show, the tray icon, and foon's updates.
    fn general_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let mac = cfg!(target_os = "macos");
        let mut content = column![self.call_name_row()].spacing(16);
        // Windows has no tray icon yet.
        if !cfg!(windows) {
            content = content.push(switch_row(
                if mac {
                    crate::fl!("settings-tray-mac")
                } else {
                    crate::fl!("settings-tray")
                },
                if mac {
                    crate::fl!("settings-tray-note-mac")
                } else {
                    crate::fl!("settings-tray-note")
                },
                self.settings.tray,
                SettingsMessage::Tray,
            ));
        }
        // Production builds only: a dev build would install the release over itself.
        if self.updater.shown() {
            content = content.push(
                column![
                    component::section(self.updater.title()),
                    self.updater.view(SettingsMessage::Update),
                ]
                .spacing(12),
            );
        }
        content
    }

    /// The ring's tone and volume, the speaker calls play on, and the microphone internet calls send.
    fn sound_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let volume = self.settings.ring_volume() * 100.0;
        let mut content = column![
            self.ring_tone_row(),
            slider_row(
                Amount {
                    title: crate::fl!("settings-ring-volume"),
                    note: crate::fl!("settings-ring-volume-note"),
                    shown: crate::fl!("settings-percent", percent = format!("{volume:.0}")),
                    value: volume,
                    range: 0.0..=100.0,
                    step: 5.0,
                },
                SettingsMessage::RingVolume,
                SettingsMessage::SliderReleased,
            ),
            self.speaker_row(),
        ]
        .spacing(16);
        if self.settings.internet_calls {
            content = content.push(self.microphone_row());
        }
        content
    }

    fn ring_tone_row(&self) -> Element<'_, SettingsMessage> {
        let tones: Vec<(Tone, String)> = Tone::ALL
            .into_iter()
            .map(|tone| (tone, tone_name(tone)))
            .collect();
        let labels: Vec<String> = tones.iter().map(|(_, label)| label.clone()).collect();
        let pick = dropdown::pick(
            labels,
            Some(tone_name(self.settings.ring_tone())),
            move |picked| {
                SettingsMessage::RingTone(
                    tones
                        .iter()
                        .find(|(_, label)| *label == picked)
                        .map_or_else(Tone::default, |(tone, _)| *tone),
                )
            },
        )
        .width(Fill);
        column![
            titled(crate::fl!("settings-ring-tone"), ""),
            row![
                pick,
                component::tip(
                    scramble_ui::icon_button(Icon::PlayArrow).on_press(SettingsMessage::PlayRing),
                    crate::fl!("settings-ring-play")
                ),
            ]
            .spacing(8)
            .align_y(Center),
        ]
        .spacing(8)
        .into()
    }

    fn speaker_row(&self) -> Element<'_, SettingsMessage> {
        let default = crate::fl!("settings-microphone-default");
        let mut names = vec![default.clone()];
        names.extend(self.speakers.iter().map(|output| output.name.clone()));
        let selected = self.settings.audio_device.as_ref().map_or(default, |id| {
            self.speakers
                .iter()
                .find(|output| &output.id == id)
                .map_or_else(|| id.clone(), |output| output.name.clone())
        });
        let speakers = self.speakers.clone();
        let pick = dropdown::pick(names, Some(selected), move |picked| {
            SettingsMessage::Speaker(
                speakers
                    .iter()
                    .find(|output| output.name == picked)
                    .map(|output| output.id.clone())
                    .unwrap_or_default(),
            )
        })
        .width(Fill);
        field_row(
            crate::fl!("settings-speaker"),
            crate::fl!("settings-speaker-note"),
            pick,
        )
    }

    /// The AVB calls switch, their interface and camera, and what keeps them from sound.
    fn network_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        if let Some(said) = self.avb_unavailable() {
            return column![switch_row_maybe(
                crate::fl!("settings-avb-calls"),
                said,
                false,
                None::<fn(bool) -> SettingsMessage>
            )];
        }
        let mut content = column![switch_row(
            crate::fl!("settings-avb-calls"),
            if cfg!(target_os = "macos") {
                crate::fl!("settings-avb-calls-note-mac")
            } else {
                crate::fl!("settings-avb-calls-note")
            },
            self.settings.calls,
            SettingsMessage::Calls,
        )]
        .spacing(16);
        content = content.push(self.interface_row());
        if self.settings.calls && self.settings.interface.is_some() {
            content = content.push(self.camera_row());
        }
        if let Some(said) = &self.avb_error {
            content = content.push(error(said.clone()));
        }
        let snapshot = &self.avb_snapshot;
        for kept in snapshot.audio_errors.iter().filter(|kept| kept.call) {
            let (stream, said) = (kept.stream.clone(), kept.error.clone());
            content = content.push(error(if kept.output {
                crate::fl!(
                    "settings-avb-audio-error-output",
                    stream = stream,
                    error = said
                )
            } else {
                crate::fl!(
                    "settings-avb-audio-error-input",
                    stream = stream,
                    error = said
                )
            }));
        }
        if !snapshot.audio_errors.is_empty() && snapshot.pipewire_alsa_missing {
            content = content.push(note(crate::fl!("avb-pipewire-alsa")));
        }
        content
    }

    /// The internet calls switch, their camera and codec, and the service they ring through.
    fn internet_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let mut content = column![switch_row(
            crate::fl!("settings-internet-calls"),
            crate::fl!("settings-internet-calls-note"),
            self.settings.internet_calls,
            SettingsMessage::InternetCalls,
        )]
        .spacing(16);
        if let Some(said) = &self.internet_error {
            content = content.push(error(said.clone()));
        }
        if !self.settings.internet_calls {
            return content;
        }
        content = content.push(self.internet_camera_row());
        if crate::openh264::offered() {
            content = content.push(switch_row(
                crate::fl!("settings-openh264"),
                crate::fl!("settings-openh264-note"),
                self.settings.openh264,
                SettingsMessage::OpenH264,
            ));
            match &self.openh264 {
                crate::openh264::State::Downloading => {
                    content = content.push(note(crate::fl!("settings-openh264-downloading")));
                }
                crate::openh264::State::Failed(why) => {
                    content = content.push(error(crate::fl!(
                        "settings-openh264-failed",
                        error = why.clone()
                    )));
                }
                crate::openh264::State::Off | crate::openh264::State::Ready(_) => {}
            }
        }
        content.push(self.internet_service_row())
    }

    fn internet_service_row(&self) -> Element<'_, SettingsMessage> {
        // foon's own service shows while the field is empty, as that's the one it stands for.
        let field = component::text_field(
            crate::settings::INTERNET_SERVICE,
            &self.settings.internet_service,
            Backdrop::Surface,
            |input| {
                input
                    .on_input(SettingsMessage::InternetService)
                    .on_submit(SettingsMessage::InternetServiceDone)
            },
        );
        field_row(
            crate::fl!("settings-internet-service"),
            crate::fl!("settings-internet-service-note"),
            field,
        )
    }

    fn microphone_row(&self) -> Element<'_, SettingsMessage> {
        let default = crate::fl!("settings-microphone-default");
        let mut names = vec![default.clone()];
        names.extend(self.microphones.iter().map(|input| input.name.clone()));
        let selected = self.settings.microphone.as_ref().map_or(default, |id| {
            self.microphones
                .iter()
                .find(|input| &input.id == id)
                .map_or_else(|| id.clone(), |input| input.name.clone())
        });
        let microphones = self.microphones.clone();
        let pick = dropdown::pick(names, Some(selected), move |picked| {
            SettingsMessage::Microphone(
                microphones
                    .iter()
                    .find(|input| input.name == picked)
                    .map(|input| input.id.clone())
                    .unwrap_or_default(),
            )
        })
        .width(Fill);
        field_row(crate::fl!("settings-internet-microphone"), "", pick)
    }

    fn internet_camera_row(&self) -> Element<'_, SettingsMessage> {
        let row = column![titled(crate::fl!("settings-internet-camera"), "")].spacing(8);
        if self.internet_cameras.is_empty() {
            return row
                .push(note(crate::fl!("settings-internet-camera-none")))
                .into();
        }
        let names: Vec<String> = self
            .internet_cameras
            .iter()
            .map(|camera| camera.name.clone())
            .collect();
        let selected = self
            .settings
            .internet_camera
            .as_ref()
            .and_then(|id| self.internet_cameras.iter().find(|camera| &camera.id == id))
            .or(self.internet_cameras.first())
            .map(|camera| camera.name.clone());
        let cameras = self.internet_cameras.clone();
        let pick = dropdown::pick(names, selected, move |picked| {
            SettingsMessage::InternetCamera(
                cameras
                    .iter()
                    .find(|camera| camera.name == picked)
                    .map(|camera| camera.id.clone())
                    .unwrap_or_default(),
            )
        })
        .width(Fill);
        row.push(pick).into()
    }

    fn call_name_row(&self) -> Element<'_, SettingsMessage> {
        let computer = avb_media::computer_name();
        // The computer's name shows while the field is empty, as that's the name it stands for.
        let field = component::text_field(
            computer.clone(),
            &self.settings.call_name,
            Backdrop::Surface,
            |input| {
                input
                    .on_input(SettingsMessage::CallName)
                    .on_submit(SettingsMessage::CallNameDone)
            },
        );
        field_row(
            crate::fl!("settings-avb-call-name"),
            crate::fl!("settings-avb-call-name-note", name = computer),
            field,
        )
    }

    fn interface_row(&self) -> Element<'_, SettingsMessage> {
        let off = crate::fl!("settings-avb-off");
        let label = |interface: &avb_media::Interface| {
            if interface.can_send {
                interface.name.clone()
            } else if cfg!(target_os = "macos") {
                crate::fl!("settings-avb-off-mac", interface = interface.name.clone())
            } else {
                crate::fl!("settings-avb-no-clock", interface = interface.name.clone())
            }
        };
        let mut options = vec![off.clone()];
        options.extend(self.interfaces.iter().map(label));
        let selected = self.settings.interface.as_ref().map_or(off, |name| {
            self.interfaces
                .iter()
                .find(|interface| &interface.name == name)
                .map_or_else(|| name.clone(), label)
        });
        let interfaces = self.interfaces.clone();
        let pick = dropdown::pick(options, Some(selected), move |picked| {
            SettingsMessage::Interface(
                interfaces
                    .iter()
                    .find(|interface| label(interface) == picked)
                    .map(|interface| interface.name.clone()),
            )
        })
        .width(Fill);
        field_row(
            crate::fl!("settings-avb-interface"),
            if cfg!(target_os = "macos") {
                crate::fl!("settings-call-interface-note-mac")
            } else {
                crate::fl!("settings-call-interface-note")
            },
            pick,
        )
    }

    fn camera_row(&self) -> Element<'_, SettingsMessage> {
        let mut row = column![
            titled(crate::fl!("settings-camera"), ""),
            note(if cfg!(target_os = "macos") {
                crate::fl!("settings-camera-note-mac")
            } else {
                crate::fl!("settings-camera-note")
            }),
        ]
        .spacing(8);
        if self.cameras.is_empty() {
            return row
                .push(note(if cfg!(target_os = "macos") {
                    crate::fl!("settings-camera-none-mac")
                } else {
                    crate::fl!("settings-camera-none")
                }))
                .into();
        }
        let names: Vec<String> = self
            .cameras
            .iter()
            .map(|camera| camera.name.clone())
            .collect();
        let selected = self
            .settings
            .camera
            .as_ref()
            .and_then(|device| self.cameras.iter().find(|camera| &camera.device == device))
            .or_else(|| self.cameras.iter().find(|camera| camera.on_output))
            .or(self.cameras.first())
            .map(|camera| camera.name.clone());
        let cameras = self.cameras.clone();
        let pick = dropdown::pick(names, selected, move |picked| {
            SettingsMessage::Camera(
                cameras
                    .iter()
                    .find(|camera| camera.name == picked)
                    .map(|camera| camera.device.clone())
                    .unwrap_or_default(),
            )
        })
        .width(Fill);
        row = row.push(pick);
        row.into()
    }

    /// Light or dark, colors, and how a call's buttons float and move, as plaa's Appearance are.
    fn appearance_settings(&self) -> iced::widget::Column<'_, SettingsMessage> {
        let wanted = wanted(&self.settings);
        let accent = self.system.accent(&wanted);
        let accent_note = match accent {
            Accent::Picked => crate::fl!("settings-accent-chosen-note"),
            Accent::Omarchy(theme) => crate::fl!("settings-omarchy-note", theme = theme),
            Accent::System => crate::fl!("settings-system-accent-note"),
            Accent::Missing => crate::fl!("settings-system-accent-none"),
        };
        let accents = accent
            .is_picked()
            .then(|| accent_row(&[FOON_SEED], wanted.accent, SettingsMessage::Accent));
        let animations_note = if self.system.look.animations == Some(false) {
            crate::fl!("settings-animations-reduced")
        } else {
            crate::fl!("settings-animations-note")
        };
        column![
            component::section(crate::fl!("settings-appearance")),
            appearance_row(
                self.settings.appearance,
                [
                    crate::fl!("settings-appearance-system"),
                    crate::fl!("settings-appearance-light"),
                    crate::fl!("settings-appearance-dark"),
                ],
                SettingsMessage::Appearance,
            ),
            component::section(crate::fl!("settings-colors")),
            switch_row(
                crate::fl!("settings-system-accent"),
                accent_note,
                self.settings.system_accent,
                SettingsMessage::SystemAccent,
            ),
            accents.unwrap_or_else(|| space().into()),
            component::section(crate::fl!("settings-controls")),
            switch_row(
                crate::fl!("settings-overlay"),
                crate::fl!("settings-overlay-note"),
                self.settings.overlay,
                SettingsMessage::Overlay,
            ),
            slider_row(
                Amount {
                    title: crate::fl!("settings-overlay-delay"),
                    note: crate::fl!("settings-overlay-delay-note"),
                    shown: crate::fl!(
                        "settings-seconds",
                        seconds = format!("{:.1}", self.settings.overlay_delay().as_secs_f32())
                    ),
                    value: self.settings.overlay_delay().as_secs_f32(),
                    range: 1.0..=10.0,
                    step: 0.5,
                },
                SettingsMessage::OverlayDelay,
                SettingsMessage::SliderReleased,
            ),
            slider_row(
                Amount {
                    title: crate::fl!("settings-transparency"),
                    note: crate::fl!("settings-transparency-note"),
                    shown: crate::fl!(
                        "settings-percent",
                        percent = format!("{:.0}", self.settings.overlay_transparency)
                    ),
                    value: self.settings.overlay_transparency,
                    range: 0.0..=90.0,
                    step: 5.0,
                },
                SettingsMessage::OverlayTransparency,
                SettingsMessage::SliderReleased,
            ),
            slider_row(
                Amount {
                    title: crate::fl!("settings-corner-radius"),
                    note: crate::fl!("settings-corner-radius-note"),
                    shown: crate::fl!(
                        "settings-pixels",
                        pixels = format!("{:.0}", self.settings.corner_radius)
                    ),
                    value: self.settings.corner_radius,
                    range: 0.0..=32.0,
                    step: 1.0,
                },
                SettingsMessage::CornerRadius,
                SettingsMessage::SliderReleased,
            ),
            switch_row(
                crate::fl!("settings-animations"),
                animations_note,
                self.settings.animations,
                SettingsMessage::Animations,
            ),
        ]
        .spacing(12)
    }

    pub(crate) fn settings_update(&mut self, message: SettingsMessage) -> Task<Message> {
        match message {
            SettingsMessage::Close => self.close_settings(),
            SettingsMessage::Tab(tab) => {
                self.settings_tab = tab;
                // The area keeps its place otherwise, so a tab could open partway down.
                return iced_runtime::widget::operation::snap_to(
                    SETTINGS_SCROLL,
                    iced_runtime::widget::operation::RelativeOffset::START,
                );
            }
            SettingsMessage::RingTone(tone) => {
                self.settings.ring_tone = tone.id().to_owned();
                self.save_settings();
                self.play_ring_once();
            }
            // Saved, and heard, once the slider is let go.
            SettingsMessage::RingVolume(percent) => {
                self.settings.ring_volume = Some(percent / 100.0);
                self.ring_volume_moved = true;
            }
            SettingsMessage::PlayRing => self.play_ring_once(),
            SettingsMessage::Speaker(id) => {
                self.settings.audio_device = Some(id).filter(|id| !id.is_empty());
                self.save_settings();
                self.play_ring_once();
            }
            SettingsMessage::Update(event) => {
                return match self.updater.update(event) {
                    scramble_ui::update::Effect::Task(task) => {
                        task.map(|event| Message::Settings(SettingsMessage::Update(event)))
                    }
                    scramble_ui::update::Effect::Quit => self.quit(),
                };
            }
            SettingsMessage::Calls(on) => {
                self.settings.calls = on;
                self.save_settings();
                self.apply_avb();
                return self.refresh_cameras();
            }
            SettingsMessage::CallName(name) => self.settings.call_name = name,
            SettingsMessage::CallNameDone => {
                self.save_settings();
                self.apply_call_name();
                self.apply_internet_changes();
            }
            SettingsMessage::Interface(interface) => {
                self.settings.interface = interface;
                self.save_settings();
                self.apply_avb();
                return self.refresh_cameras();
            }
            SettingsMessage::Camera(device) => {
                self.settings.camera = Some(device).filter(|device| !device.is_empty());
                self.save_settings();
                #[cfg(target_os = "linux")]
                if let Some(camera) = &mut self.camera {
                    camera.capture(self.settings.camera.clone());
                }
                // A call under way sends the camera chosen from now on.
                #[cfg(target_os = "macos")]
                {
                    self.video_sending = None;
                }
            }
            SettingsMessage::Tray(on) => {
                self.settings.tray = on;
                self.save_settings();
                #[cfg(target_os = "macos")]
                crate::login_macos::follow(self.settings.calls && self.keeps_running());
            }
            SettingsMessage::InternetCalls(on) => {
                self.settings.internet_calls = on;
                self.save_settings();
                self.apply_internet();
            }
            SettingsMessage::OpenH264(on) => {
                self.settings.openh264 = on;
                self.save_settings();
                return self.follow_openh264();
            }
            SettingsMessage::InternetService(service) => self.settings.internet_service = service,
            SettingsMessage::InternetServiceDone => {
                self.save_settings();
                self.apply_internet_changes();
            }
            SettingsMessage::InternetCamera(id) => {
                self.settings.internet_camera = Some(id).filter(|id| !id.is_empty());
                self.save_settings();
            }
            SettingsMessage::Microphone(id) => {
                self.settings.microphone = Some(id).filter(|id| !id.is_empty());
                self.save_settings();
            }
            SettingsMessage::Appearance(appearance) => {
                self.settings.appearance = appearance;
                self.save_settings();
                self.refresh_theme();
            }
            SettingsMessage::SystemAccent(on) => {
                self.settings.system_accent = on;
                self.save_settings();
                self.refresh_theme();
            }
            SettingsMessage::Accent(hex) => {
                self.settings.accent_color = Some(hex);
                self.save_settings();
                self.refresh_theme();
            }
            SettingsMessage::Overlay(on) => {
                self.settings.overlay = on;
                self.save_settings();
                self.apply_looks();
            }
            SettingsMessage::Animations(on) => {
                self.settings.animations = on;
                self.save_settings();
                self.refresh_theme();
            }
            // Sliders save once let go, not at every step.
            SettingsMessage::OverlayDelay(seconds) => self.settings.overlay_delay = seconds,
            SettingsMessage::OverlayTransparency(percent) => {
                self.settings.overlay_transparency = percent;
                self.apply_looks();
            }
            SettingsMessage::CornerRadius(radius) => {
                self.settings.corner_radius = radius;
                self.apply_looks();
            }
            SettingsMessage::SliderReleased => {
                self.save_settings();
                if std::mem::take(&mut self.ring_volume_moved) {
                    self.play_ring_once();
                }
            }
        }
        Task::none()
    }

    /// Plays the ring tone once, where and as loud as calls ring, unless a call already rings.
    fn play_ring_once(&mut self) {
        self.ring_sample = None;
        if self.ringer.is_none() {
            self.ring_sample = Some(scramble_media::ring::Ringer::once(
                self.settings.audio_device.clone(),
                self.settings.ring_volume(),
                self.settings.ring_tone(),
            ));
        }
    }
}

/// A ring tone's name in Settings.
fn tone_name(tone: Tone) -> String {
    match tone {
        Tone::Chime => crate::fl!("settings-ring-tone-chime"),
        Tone::Bell => crate::fl!("settings-ring-tone-bell"),
        Tone::Marimba => crate::fl!("settings-ring-tone-marimba"),
        Tone::Beeps => crate::fl!("settings-ring-tone-beeps"),
        Tone::Soft => crate::fl!("settings-ring-tone-soft"),
    }
}
