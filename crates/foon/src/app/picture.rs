//! What a development build shows for the stores' pictures, as `FOON_PICTURE` lists them: `colors` and `sound` open Settings there, `mirror` shows this side's camera, and `links=8` makes that many call links.

use std::time::Duration;

use iced::Task;

use super::{Foon, Message};
use crate::settings_view::SettingsTab;

const HOUR: u64 = 60 * 60;

/// How long the links last, in hours, where they end.
const LASTING: [Option<u64>; 8] = [
    Some(24),
    None,
    Some(7 * 24),
    Some(1),
    None,
    Some(24),
    Some(7 * 24),
    None,
];

/// `FOON_PICTURE`, in a development build.
pub(crate) fn asked() -> Option<String> {
    std::env::var("FOON_PICTURE")
        .ok()
        .filter(|_| !crate::paths::PRODUCTION)
}

impl Foon {
    pub(super) fn show_picture(&mut self) -> Task<Message> {
        let Some(asked) = asked() else {
            return Task::none();
        };
        let mut tasks = Vec::new();
        for page in asked.split(',') {
            match page {
                "colors" | "sound" => {
                    self.settings_tab = if page == "colors" {
                        SettingsTab::Appearance
                    } else {
                        SettingsTab::Sound
                    };
                    tasks.push(self.show_settings());
                }
                "mirror" => tasks.push(self.show_mirror()),
                _ => {
                    if let Some(count) = page.strip_prefix("links=") {
                        self.make_links(count.parse().unwrap_or_default());
                    }
                }
            }
        }
        Task::batch(tasks)
    }

    fn make_links(&self, count: usize) {
        let Some(internet) = &self.internet else {
            return;
        };
        for hours in LASTING.iter().cycle().take(count) {
            let lasts = hours.map(|hours| Duration::from_secs(hours * HOUR));
            internet.calling.make_link(lasts);
        }
    }
}
