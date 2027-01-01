//! foon's settings, and the call settings it takes from plaa's once.

use std::io;
use std::path::Path;

use scramble_media::ring::Tone;
use scramble_ui::appearance::Appearance;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub struct Settings {
    pub calls: bool,
    /// Empty for the computer's own name.
    pub call_name: String,
    pub interface: Option<String>,
    /// The computers whose AVB calls show and play their caller here while they ring, by entity ID in hex; none until the person picks them.
    pub previewed_computers: Vec<String>,
    /// The camera calls send, by its /dev/v4l/by-id path on Linux or capture id on a Mac; none for the first listed.
    pub camera: Option<String>,
    /// Where calls ring and internet calls play the other side: an output device by id, none for the system's default.
    pub audio_device: Option<String>,
    /// How loud internet calls play the other side, from 0 to 1.
    pub volume: f32,
    /// The tone calls ring with, by its name in scramble-media's ring.
    pub ring_tone: String,
    /// How loud calls ring, from 0 to 1; none rings at `volume`, as foon did before the ring had its own.
    pub ring_volume: Option<f32>,
    pub hardware_decoding: bool,
    /// A tray icon, or a menu bar item on a Mac, keeps foon running with its windows closed.
    pub tray: bool,
    pub from_plaa: bool,
    /// Calls over the internet, rung through call links.
    pub internet_calls: bool,
    /// On a phone, whether a ring wakes foon while it is closed.
    pub ring_while_closed: bool,
    /// The mailbox service internet calls ring through, or empty for foon's own.
    pub internet_service: String,
    /// The STUN servers that tell an internet call this computer's address outside its network, as `host:port`.
    pub stun: Vec<String>,
    /// The camera internet calls send, by its capture id; none for the first listed.
    pub internet_camera: Option<String>,
    /// How good the pictures of internet calls are, against the data they take.
    pub quality: Quality,
    /// The microphone internet calls send, by its input device id; none for the system's default.
    pub microphone: Option<String>,
    /// Whether internet calls may code pictures with Cisco's OpenH264, downloaded from Cisco, where no hardware encoder can.
    pub openh264: bool,
    /// Light or dark, or as the system is.
    pub appearance: Appearance,
    /// Colors from the desktop's accent, else from `accent_color`.
    pub system_accent: bool,
    /// The color picked in Settings, as "#RRGGBB"; none for foon's own.
    pub accent_color: Option<String>,
    /// A call's buttons float over its pictures and hide while the pointer rests, else they stay in a bar at the bottom.
    pub overlay: bool,
    /// Seconds the pointer rests over a call before its floating buttons hide.
    pub overlay_delay: f32,
    /// Corner radius of dialogs and the floating buttons, in pixels.
    pub corner_radius: f32,
    /// How see-through the floating buttons are, in percent.
    pub overlay_transparency: f32,
    pub animations: bool,
}

/// The mailbox service foon's internet calls ring through, unless Settings name another.
pub const INTERNET_SERVICE: &str = "https://call.foon.run";

/// The STUN server internet calls ask, unless Settings name others.
pub const STUN: &str = "stun.cloudflare.com:3478";

/// How long the pointer rests before a call's floating buttons hide, and their corner radius, as in plaa.
pub const DEFAULT_OVERLAY_DELAY: f32 = 2.0;
pub const DEFAULT_CORNER_RADIUS: f32 = 20.0;

impl Default for Settings {
    fn default() -> Self {
        Settings {
            calls: false,
            call_name: String::new(),
            interface: None,
            previewed_computers: Vec::new(),
            camera: None,
            audio_device: None,
            volume: 1.0,
            ring_tone: Tone::default().id().to_owned(),
            ring_volume: None,
            hardware_decoding: true,
            tray: true,
            from_plaa: false,
            internet_calls: true,
            ring_while_closed: true,
            internet_service: INTERNET_SERVICE.to_owned(),
            stun: vec![STUN.to_owned()],
            internet_camera: None,
            quality: Quality::Full,
            microphone: None,
            openh264: false,
            appearance: Appearance::System,
            system_accent: true,
            accent_color: None,
            overlay: true,
            overlay_delay: DEFAULT_OVERLAY_DELAY,
            corner_radius: DEFAULT_CORNER_RADIUS,
            overlay_transparency: 15.0,
            animations: true,
        }
    }
}

/// How good the pictures of internet calls are, against the data they take.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Quality {
    /// The camera's full resolution, as far as the network bears it.
    #[default]
    Full,
    Medium,
    Saver,
}

impl Quality {
    /// The most bits a second a call sends, and asks of the other side.
    pub fn most_bits(self) -> u64 {
        match self {
            Quality::Full => internet_calling::MOST_RATE,
            Quality::Medium => 2_500_000,
            Quality::Saver => 500_000,
        }
    }

    /// The largest pictures a call sends.
    pub fn most_size(self) -> (u32, u32) {
        match self {
            Quality::Full => scramble_media::call::FULL_SIZE,
            Quality::Medium => scramble_media::call::MOST_SIZE,
            Quality::Saver => (640, 360),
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

    /// The computers whose AVB calls are previewed here, by entity ID.
    pub fn previewed(&self) -> Vec<u64> {
        self.previewed_computers
            .iter()
            .filter_map(|kept| u64::from_str_radix(kept.trim(), 16).ok())
            .collect()
    }

    /// Whether the AVB calls of the computer of `entity` are previewed here.
    pub fn previews(&self, entity: u64) -> bool {
        self.previewed().contains(&entity)
    }

    /// Previews the AVB calls of the computer of `entity` here, or no longer.
    pub fn preview_from(&mut self, entity: u64, on: bool) {
        self.previewed_computers
            .retain(|kept| u64::from_str_radix(kept.trim(), 16).ok() != Some(entity));
        if on {
            self.previewed_computers.push(format!("{entity:016x}"));
        }
    }

    /// The mailbox service internet calls ring through: the one Settings name, or foon's own where none is named.
    pub fn internet_service(&self) -> String {
        let named = self.internet_service.trim().trim_end_matches('/');
        if named.is_empty() {
            INTERNET_SERVICE
        } else {
            named
        }
        .to_owned()
    }

    /// The tone calls ring with, the first where the file names none foon knows.
    pub fn ring_tone(&self) -> Tone {
        Tone::from_id(&self.ring_tone).unwrap_or_default()
    }

    /// How loud calls ring, from 0 to 1, whatever the file says.
    pub fn ring_volume(&self) -> f32 {
        let volume = self.ring_volume.unwrap_or(self.volume);
        if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    /// The floating buttons' delay, kept in its range whatever the file says.
    pub fn overlay_delay(&self) -> std::time::Duration {
        let seconds = if self.overlay_delay.is_finite() {
            self.overlay_delay.clamp(1.0, 10.0)
        } else {
            DEFAULT_OVERLAY_DELAY
        };
        std::time::Duration::from_secs_f32(seconds)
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
    fn the_overlay_delay_stays_in_range() {
        let settings = Settings {
            overlay_delay: 60.0,
            ..Settings::default()
        };
        assert_eq!(settings.overlay_delay().as_secs(), 10);
        let settings = Settings {
            overlay_delay: f32::NAN,
            ..Settings::default()
        };
        assert_eq!(
            settings.overlay_delay().as_secs_f32(),
            DEFAULT_OVERLAY_DELAY
        );
    }

    #[test]
    fn computers_are_previewed_only_once_picked() {
        let mut settings = Settings::default();
        assert!(settings.previewed().is_empty());
        settings.preview_from(0xd011_e5ff_7097_f544, true);
        settings.preview_from(0xd011_e5ff_7097_f544, true);
        assert_eq!(settings.previewed_computers, ["d011e5ff7097f544"]);
        let text = toml::to_string(&settings).unwrap();
        let read: Settings = toml::from_str(&text).unwrap();
        assert!(read.previews(0xd011_e5ff_7097_f544));
        settings.preview_from(0xd011_e5ff_7097_f544, false);
        assert!(!settings.previews(0xd011_e5ff_7097_f544));
    }

    #[test]
    fn the_ring_keeps_its_tone_and_volume() {
        let settings = Settings::default();
        assert_eq!(settings.ring_tone(), Tone::Chime);
        assert_eq!(settings.ring_volume(), 1.0);
        // A file from before the ring had its own volume rings at the call volume.
        let settings: Settings = toml::from_str("volume = 0.5\n").unwrap();
        assert_eq!(settings.ring_volume(), 0.5);
        let settings: Settings =
            toml::from_str("volume = 0.5\nring-tone = \"bell\"\nring-volume = 0.25\n").unwrap();
        assert_eq!(settings.ring_tone(), Tone::Bell);
        assert_eq!(settings.ring_volume(), 0.25);
        let settings: Settings =
            toml::from_str("ring-tone = \"trumpet\"\nring-volume = 3.0\n").unwrap();
        assert_eq!(
            settings.ring_tone(),
            Tone::Chime,
            "an unknown tone rings the first"
        );
        assert_eq!(settings.ring_volume(), 1.0);
        assert_eq!(settings.ring_tone, "trumpet", "and stays in the file");
    }

    #[test]
    fn an_empty_internet_service_is_foons_own() {
        assert_eq!(Settings::default().internet_service(), INTERNET_SERVICE);
        let named = |service: &str| {
            Settings {
                internet_service: service.into(),
                ..Settings::default()
            }
            .internet_service()
        };
        assert_eq!(named("  "), INTERNET_SERVICE);
        assert_eq!(
            named(" https://calls.example.com/ "),
            "https://calls.example.com"
        );
    }

    #[test]
    fn appearance_keys_read_as_plaas_do() {
        let settings: Settings = toml::from_str(
            "appearance = \"dark\"\n\
             system-accent = false\n\
             accent-color = \"#e53935\"\n\
             overlay = false\n\
             overlay-transparency = 40.0\n",
        )
        .unwrap();
        assert_eq!(settings.appearance, Appearance::Dark);
        assert!(!settings.system_accent && !settings.overlay);
        assert_eq!(settings.accent_color.as_deref(), Some("#e53935"));
        assert_eq!(settings.overlay_transparency, 40.0);
        assert!(settings.animations, "a key left out keeps its default");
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
