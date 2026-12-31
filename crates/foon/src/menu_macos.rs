//! The Mac's menu bar menus: foon's own, Edit and Window.

use scramble_ui::menu_bar::{self, About, Choice, Item, Key, Kind, Menu, System};

use crate::External;

const SETTINGS: &str = "settings";
const QUIT: &str = "quit";

/// Puts the menus up; call it before the event loop starts, so winit puts up none of its own.
pub fn install() {
    menu_bar::on_chosen(|id| match id {
        SETTINGS => crate::post(External::Settings),
        QUIT => crate::post(External::Terminate),
        _ => {}
    });
    menu_bar::show(&menus());
}

fn menus() -> [Menu; 3] {
    let own = vec![
        Item::About(crate::fl!("menu-about"), About::default()),
        Item::Line,
        Choice::new(SETTINGS, crate::fl!("menu-settings"))
            .key(Key::command(','))
            .into(),
        Item::Line,
        Menu::new(crate::fl!("menu-services"), Vec::new())
            .kind(Kind::Services)
            .into(),
        Item::Line,
        Item::System(System::Hide, crate::fl!("menu-hide")),
        Item::System(System::HideOthers, crate::fl!("menu-hide-others")),
        Item::System(System::ShowAll, crate::fl!("menu-show-all")),
        Item::Line,
        Choice::new(QUIT, crate::fl!("tray-quit"))
            .key(Key::command('q'))
            .into(),
    ];
    let edit = vec![
        Item::System(System::Cut, crate::fl!("menu-cut")),
        Item::System(System::Copy, crate::fl!("menu-copy")),
        Item::System(System::Paste, crate::fl!("menu-paste")),
        Item::System(System::SelectAll, crate::fl!("menu-select-all")),
    ];
    let window = vec![
        Item::System(System::CloseWindow, crate::fl!("common-close")),
        Item::System(System::Minimize, crate::fl!("menu-minimize")),
        Item::System(System::Zoom, crate::fl!("menu-zoom")),
        Item::Line,
        Item::System(System::AllToFront, crate::fl!("menu-front")),
    ];
    [
        Menu::new("foon", own),
        Menu::new(crate::fl!("menu-edit"), edit),
        Menu::new(crate::fl!("menu-window"), window).kind(Kind::Window),
    ]
}
