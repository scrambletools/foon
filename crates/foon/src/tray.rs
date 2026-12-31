//! The tray icon on Linux and the menu bar item on a Mac: Open foon, the computers to call, and Quit.

use avb_media::EntityId;
use scramble_system::tray::{self, Chosen, Icon, Item};

use crate::External;

const OPEN: &str = "open";
const QUIT: &str = "quit";

/// What the menu asks of foon.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Asked {
    Open,
    Call(EntityId),
    Quit,
}

impl Asked {
    fn from(chosen: &Chosen) -> Option<Self> {
        match chosen {
            Chosen::Icon => Some(Self::Open),
            Chosen::Item(id) => match id.as_str() {
                OPEN => Some(Self::Open),
                QUIT => Some(Self::Quit),
                entity => entity.parse().ok().map(|id| Self::Call(EntityId(id))),
            },
        }
    }
}

/// What the menu lists.
pub struct Menu {
    pub computers: Vec<(EntityId, String)>,
    /// No call rings or lasts, so another can start.
    pub free: bool,
}

/// The tray icon or menu bar item, gone as this drops.
pub struct Tray(Option<tray::Tray>);

impl Tray {
    pub fn start(menu: &Menu) -> Self {
        let shown = tray::Tray::show(icon(menu), |chosen| {
            if let Some(asked) = Asked::from(&chosen) {
                crate::post(External::Tray(asked));
            }
        });
        Self(
            shown
                .inspect_err(|error| eprintln!("foon: no tray icon: {error}"))
                .ok(),
        )
    }

    pub fn show(&mut self, menu: &Menu) {
        if let Some(shown) = &mut self.0 {
            shown.change(icon(menu));
        }
    }
}

fn icon(menu: &Menu) -> Icon {
    Icon {
        id: crate::app::APP_ID.to_owned(),
        title: crate::fl!("app-name"),
        theme_icon: Some("call-start-symbolic".to_owned()),
        symbol: Some("phone.fill".to_owned()),
        menu: items(menu),
        ..Icon::default()
    }
}

fn items(menu: &Menu) -> Vec<Item> {
    let mut items = vec![Item::new(OPEN, crate::fl!("tray-open"))];
    if !menu.computers.is_empty() {
        items.push(Item::Line);
        items.extend(menu.computers.iter().map(|(entity, name)| {
            let label = crate::fl!("tray-call", name = name.clone());
            Item::new(entity.0.to_string(), label).enabled_if(menu.free)
        }));
    }
    items.push(Item::Line);
    items.push(Item::new(QUIT, crate::fl!("tray-quit")));
    items
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_item_asks_for_what_it_says() {
        let desk = EntityId(u64::MAX);
        let items = items(&Menu {
            computers: vec![(desk, "Desk".to_owned())],
            free: false,
        });
        let asked: Vec<_> = items
            .iter()
            .filter_map(|item| match item {
                Item::Choice { id, enabled, .. } => {
                    Some((Asked::from(&Chosen::Item(id.clone())), *enabled))
                }
                Item::Line => None,
            })
            .collect();
        assert_eq!(
            asked,
            [
                (Some(Asked::Open), true),
                (Some(Asked::Call(desk)), false),
                (Some(Asked::Quit), true),
            ]
        );
    }
}
