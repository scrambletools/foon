//! The tray icon, through the StatusNotifierItem protocol on the session bus.

use ksni::blocking::{Handle, TrayMethods};
use ksni::menu::{MenuItem, StandardItem};

use super::{Asked, Menu};
use crate::External;

struct Item {
    menu: Menu,
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        crate::app::APP_ID.to_owned()
    }

    fn title(&self) -> String {
        crate::fl!("app-name")
    }

    fn icon_name(&self) -> String {
        "call-start-symbolic".to_owned()
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        crate::post(External::Tray(Asked::Open));
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let mut items = vec![item(crate::fl!("tray-open"), true, Asked::Open)];
        if !self.menu.computers.is_empty() {
            items.push(MenuItem::Separator);
            items.extend(self.menu.computers.iter().map(|(entity, name)| {
                let label = crate::fl!("tray-call", name = name.replace('_', "__"));
                item(label, self.menu.free, Asked::Call(*entity))
            }));
        }
        items.push(MenuItem::Separator);
        items.push(item(crate::fl!("tray-quit"), true, Asked::Quit));
        items
    }
}

fn item(label: String, enabled: bool, asked: Asked) -> MenuItem<Item> {
    StandardItem {
        label,
        enabled,
        activate: Box::new(move |_| crate::post(External::Tray(asked))),
        ..StandardItem::default()
    }
    .into()
}

pub struct Shown(Handle<Item>);

impl Shown {
    pub fn start(menu: &Menu) -> Option<Self> {
        let item = Item { menu: menu.clone() };
        match item.spawn() {
            Ok(handle) => Some(Self(handle)),
            Err(error) => {
                eprintln!("foon: no tray icon: {error}");
                None
            }
        }
    }

    pub fn show(&self, menu: &Menu) {
        self.0.update(|item| item.menu = menu.clone());
    }
}

impl Drop for Shown {
    fn drop(&mut self) {
        self.0.shutdown().wait();
    }
}
