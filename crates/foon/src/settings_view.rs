//! The Settings window: calls on or off, the name they show, the interface, internet calls and their camera, and the tray icon.

use iced::widget::{scrollable, toggler};
use iced::{Center, Element, Fill, Task};
use scramble_ui::component::{self, Backdrop};
use scramble_ui::{Type, column, dropdown, row, style};

use crate::app::{Foon, Message};
use crate::paths::PRODUCTION;

#[derive(Debug, Clone)]
pub enum SettingsMessage {
    Calls(bool),
    CallName(String),
    CallNameDone,
    Interface(Option<String>),
    Camera(String),
    Tray(bool),
    InternetCalls(bool),
    InternetCamera(String),
    OpenH264(bool),
    /// The microphone's id, empty for the system's default.
    Microphone(String),
}

fn note<'a>(text: String) -> Element<'a, SettingsMessage> {
    scramble_ui::aligned(
        scramble_ui::styled(text, Type::BodyMedium).style(style::on_surface_variant),
    )
}

fn error<'a>(text: String) -> Element<'a, SettingsMessage> {
    scramble_ui::aligned(scramble_ui::styled(text, Type::BodyMedium).style(style::error_text))
}

fn switch_row<'a>(
    title: String,
    explanation: String,
    on: bool,
    toggled: fn(bool) -> SettingsMessage,
) -> Element<'a, SettingsMessage> {
    row![
        column![
            scramble_ui::styled(title, Type::BodyLarge),
            note(explanation)
        ]
        .spacing(2)
        .width(Fill),
        toggler(on).on_toggle(toggled).size(28).style(style::switch),
    ]
    .spacing(16)
    .align_y(Center)
    .into()
}

impl Foon {
    pub(crate) fn settings_view(&self) -> Element<'_, SettingsMessage> {
        let mut content = column![scramble_ui::aligned(scramble_ui::styled(
            crate::fl!("settings-title"),
            Type::HeadlineSmall
        ))]
        .spacing(16);
        // Windows has no AVB and no tray icon yet.
        if !cfg!(windows) {
            content = self.avb_settings(content);
        }
        content = self.internet_settings(content);
        if let Some(said) = &self.settings_error {
            content = content.push(error(said.clone()));
        }
        let build = env!("FOON_COMMIT").to_owned();
        let version = env!("CARGO_PKG_VERSION").to_owned();
        content = content.push(note(if PRODUCTION {
            crate::fl!("settings-version", version = version, build = build)
        } else {
            crate::fl!(
                "settings-version-development",
                version = version,
                build = build
            )
        }));
        scrollable(content.padding(24)).height(Fill).into()
    }

    /// The calls switch, their name, interface and camera, what keeps them from sound, and the tray icon.
    fn avb_settings<'a>(
        &'a self,
        mut content: iced::widget::Column<'a, SettingsMessage>,
    ) -> iced::widget::Column<'a, SettingsMessage> {
        let mac = cfg!(target_os = "macos");
        content = content.push(switch_row(
            crate::fl!("settings-avb-calls"),
            if mac {
                crate::fl!("settings-avb-calls-note-mac")
            } else {
                crate::fl!("settings-avb-calls-note")
            },
            self.settings.calls,
            SettingsMessage::Calls,
        ));
        if self.settings.calls {
            content = content.push(self.call_name_row());
        }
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
        content.push(switch_row(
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
        ))
    }

    /// The internet calls switch, the name they show where the AVB calls don't already, and their camera.
    fn internet_settings<'a>(
        &'a self,
        mut content: iced::widget::Column<'a, SettingsMessage>,
    ) -> iced::widget::Column<'a, SettingsMessage> {
        content = content.push(switch_row(
            crate::fl!("settings-internet-calls"),
            crate::fl!("settings-internet-calls-note"),
            self.settings.internet_calls,
            SettingsMessage::InternetCalls,
        ));
        if let Some(said) = &self.internet_error {
            content = content.push(error(said.clone()));
        }
        if !self.settings.internet_calls {
            return content;
        }
        if cfg!(windows) || !self.settings.calls {
            content = content.push(self.call_name_row());
        }
        content = content
            .push(self.internet_camera_row())
            .push(self.microphone_row());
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
        content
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
        column![
            scramble_ui::styled(crate::fl!("settings-internet-microphone"), Type::BodyLarge),
            pick,
        ]
        .spacing(8)
        .into()
    }

    fn internet_camera_row(&self) -> Element<'_, SettingsMessage> {
        let row = column![scramble_ui::styled(
            crate::fl!("settings-internet-camera"),
            Type::BodyLarge
        )]
        .spacing(8);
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
        let field = component::text_field(
            crate::fl!("settings-avb-call-name"),
            &self.settings.call_name,
            Backdrop::Surface,
            |input| {
                input
                    .on_input(SettingsMessage::CallName)
                    .on_submit(SettingsMessage::CallNameDone)
            },
        );
        column![
            note(crate::fl!(
                "settings-avb-call-name-note",
                name = avb_media::computer_name()
            )),
            field,
        ]
        .spacing(8)
        .into()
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
        column![
            scramble_ui::styled(crate::fl!("settings-avb-interface"), Type::BodyLarge),
            note(if cfg!(target_os = "macos") {
                crate::fl!("settings-call-interface-note-mac")
            } else {
                crate::fl!("settings-call-interface-note")
            }),
            pick,
        ]
        .spacing(8)
        .into()
    }

    fn camera_row(&self) -> Element<'_, SettingsMessage> {
        let mut row = column![
            scramble_ui::styled(crate::fl!("settings-camera"), Type::BodyLarge),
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

    pub(crate) fn settings_update(&mut self, message: SettingsMessage) -> Task<Message> {
        match message {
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
                self.apply_internet_name();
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
            SettingsMessage::InternetCamera(id) => {
                self.settings.internet_camera = Some(id).filter(|id| !id.is_empty());
                self.save_settings();
            }
            SettingsMessage::Microphone(id) => {
                self.settings.microphone = Some(id).filter(|id| !id.is_empty());
                self.save_settings();
            }
        }
        Task::none()
    }
}
