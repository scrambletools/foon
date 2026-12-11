//! The tray icon on Linux and the menu bar item on a Mac: Open foon, the computers to call, and Quit.

use avb_media::EntityId;

#[cfg(target_os = "linux")]
#[path = "tray_linux.rs"]
mod platform;
#[cfg(target_os = "macos")]
#[path = "tray_macos.rs"]
mod platform;
#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod platform {
    pub struct Shown;

    impl Shown {
        pub fn start(_menu: &super::Menu) -> Option<Self> {
            None
        }

        pub fn show(&self, _menu: &super::Menu) {}
    }
}

/// What the menu asks of foon.
#[derive(Debug, Clone, Copy)]
pub enum Asked {
    Open,
    Call(EntityId),
    Quit,
}

/// What the menu lists.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Menu {
    pub computers: Vec<(EntityId, String)>,
    /// No call rings or lasts, so another can start.
    pub free: bool,
}

/// The tray icon or menu bar item, gone as this drops.
pub struct Tray {
    shown: Option<platform::Shown>,
    menu: Menu,
}

impl Tray {
    pub fn start(menu: Menu) -> Self {
        Self {
            shown: platform::Shown::start(&menu),
            menu,
        }
    }

    pub fn show(&mut self, menu: Menu) {
        if menu != self.menu {
            if let Some(shown) = &self.shown {
                shown.show(&menu);
            }
            self.menu = menu;
        }
    }
}
