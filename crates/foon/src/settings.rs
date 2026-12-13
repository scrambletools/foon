//! foon's settings, and the call settings it takes from plaa's once.

use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    pub calls: bool,
    /// Empty for the computer's own name.
    pub call_name: String,
    pub interface: Option<String>,
    /// The camera calls send, by its /dev/v4l/by-id path on Linux or capture id on a Mac; none for the first listed.
    pub camera: Option<String>,
    /// The ring's output device by id, none for the system's default.
    pub audio_device: Option<String>,
    pub volume: f32,
    pub hardware_decoding: bool,
    /// A tray icon, or a menu bar item on a Mac, keeps foon running with its windows closed.
    pub tray: bool,
    pub from_plaa: bool,
    /// Calls over the internet, rung through call links.
    pub internet_calls: bool,
    /// The mailbox service internet calls ring through.
    pub internet_service: String,
    /// The STUN servers that tell an internet call this computer's address outside its network, as `host:port`.
    pub stun: Vec<String>,
    /// The camera internet calls send, by its capture id; none for the first listed.
    pub internet_camera: Option<String>,
    /// The microphone internet calls send, by its input device id; none for the system's default.
    pub microphone: Option<String>,
    /// Whether internet calls may code pictures with Cisco's OpenH264, downloaded from Cisco, where no hardware encoder can.
    pub openh264: bool,
}

/// The mailbox service foon's internet calls ring through, unless Settings name another.
pub const INTERNET_SERVICE: &str = "https://foon-mailbox.foon.workers.dev";

/// The STUN server internet calls ask, unless Settings name others.
pub const STUN: &str = "stun.cloudflare.com:3478";

impl Default for Settings {
    fn default() -> Self {
        Settings {
            calls: false,
            call_name: String::new(),
            interface: None,
            camera: None,
            audio_device: None,
            volume: 1.0,
            hardware_decoding: true,
            tray: true,
            from_plaa: false,
            internet_calls: true,
            internet_service: INTERNET_SERVICE.to_owned(),
            stun: vec![STUN.to_owned()],
            internet_camera: None,
            microphone: None,
            openh264: false,
        }
    }
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Plaa {
    avb_calls: bool,
    avb_call_name: String,
    avb_interface: Option<String>,
    audio_device: Option<String>,
    volume: Option<f32>,
    hardware_decoding: Option<bool>,
}

impl Settings {
    pub fn load(path: &Path) -> io::Result<Settings> {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(io::Error::other),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Settings::default()),
            Err(error) => Err(error),
        }
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        let text = toml::to_string(self).map_err(io::Error::other)?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let mut partial = path.as_os_str().to_owned();
        partial.push(".partial");
        std::fs::write(&partial, text)?;
        std::fs::rename(&partial, path)
    }

    /// Takes plaa's call settings from its file's text the first time; returns whether it looked.
    pub fn take_from_plaa(&mut self, plaa: Option<&str>) -> bool {
        if self.from_plaa {
            return false;
        }
        self.from_plaa = true;
        let Some(plaa) = plaa.and_then(|text| toml::from_str::<Plaa>(text).ok()) else {
            return true;
        };
        self.calls = plaa.avb_calls;
        self.call_name = plaa.avb_call_name;
        self.interface = plaa.avb_interface.or(self.interface.take());
        self.audio_device = plaa.audio_device;
        if let Some(volume) = plaa.volume {
            self.volume = volume.clamp(0.0, 1.0);
        }
        if let Some(hardware) = plaa.hardware_decoding {
            self.hardware_decoding = hardware;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plaas_call_settings_are_taken_once() {
        let plaa = "avb-calls = true\n\
                    avb-call-name = \"Desk\"\n\
                    avb-interface = \"enp6s0\"\n\
                    volume = 0.5\n\
                    avb-talker = true\n\
                    [some-table]\n\
                    key = 1\n";
        let mut settings = Settings::default();
        assert!(settings.take_from_plaa(Some(plaa)));
        assert!(settings.calls);
        assert_eq!(settings.call_name, "Desk");
        assert_eq!(settings.interface.as_deref(), Some("enp6s0"));
        assert_eq!(settings.volume, 0.5);
        assert!(settings.hardware_decoding);
        settings.calls = false;
        assert!(!settings.take_from_plaa(Some(plaa)));
        assert!(!settings.calls, "a second look changes nothing");
    }

    #[test]
    fn without_plaa_nothing_changes_but_the_look() {
        let mut settings = Settings::default();
        assert!(settings.take_from_plaa(None));
        assert_eq!(
            settings,
            Settings {
                from_plaa: true,
                ..Settings::default()
            }
        );
        let mut settings = Settings::default();
        assert!(settings.take_from_plaa(Some("not = [toml")));
        assert!(settings.from_plaa && !settings.calls);
    }

    #[test]
    fn settings_survive_a_save() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("foon").join("foon.toml");
        assert_eq!(Settings::load(&path).unwrap(), Settings::default());
        let settings = Settings {
            calls: true,
            call_name: "Den".into(),
            interface: Some("en0".into()),
            from_plaa: true,
            ..Settings::default()
        };
        settings.save_to(&path).unwrap();
        assert_eq!(Settings::load(&path).unwrap(), settings);
    }
}
