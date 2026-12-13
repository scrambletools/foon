//! The home window: the computers here that take calls, each with a Call button, and Settings.

use avb_media::EntityId;
use iced::widget::{container, scrollable};
use iced::{Center, Element, Fill, Theme};
use scramble_ui::component;
use scramble_ui::{Icon, Scheme, Type, button, column, icon, row, style};

use crate::app::Foon;

#[derive(Debug, Clone)]
pub enum HomeAction {
    Ring(EntityId),
    OpenSettings,
}

pub fn view(foon: &Foon) -> Element<'_, HomeAction> {
    let header = row![
        scramble_ui::aligned(scramble_ui::styled(
            crate::fl!("home-title"),
            Type::HeadlineSmall
        )),
        component::tool(
            Icon::Settings,
            crate::fl!("settings-title"),
            Some(HomeAction::OpenSettings)
        ),
    ]
    .align_y(Center);
    // Windows has no AVB, so no settings to point at, and it finds no one.
    let body = if !foon.settings.calls && !cfg!(windows) {
        component::empty_state(
            Icon::VideocamOff,
            crate::fl!("settings-avb-calls"),
            crate::fl!("home-calls-off"),
        )
    } else if foon.settings.interface.is_none() && !cfg!(windows) {
        component::empty_state(
            Icon::Lan,
            crate::fl!("settings-avb-interface"),
            crate::fl!("home-no-interface"),
        )
    } else if let Some(error) = &foon.avb_error {
        component::empty_state(Icon::Error, crate::fl!("app-name"), error.clone())
    } else if foon.calls.callable.is_empty() {
        component::empty_state(Icon::Computer, crate::fl!("call-none"), String::new())
    } else {
        // One call at a time: the buttons wait while one rings or lasts.
        let free = foon.calls.call.is_none();
        let rows = foon.calls.callable.iter().map(|callable| {
            let call = scramble_ui::with_icon(
                button::Kind::Tonal,
                Icon::Videocam,
                crate::fl!("action-call"),
            )
            .size(button::Size::Small)
            .on_press_maybe(free.then_some(HomeAction::Ring(callable.entity)));
            container(
                row![
                    icon::filled(Icon::Computer, 24).style(style::on_surface_variant),
                    scramble_ui::aligned(scramble_ui::styled(
                        callable.name.clone(),
                        Type::BodyLarge
                    )),
                    call,
                ]
                .spacing(12)
                .align_y(Center),
            )
            .padding([8, 12])
            .style(|theme: &Theme| container::Style {
                background: Some(Scheme::of(theme).surface_container.into()),
                border: iced::border::rounded(12),
                ..container::Style::default()
            })
            .into()
        });
        scrollable(iced::widget::Column::with_children(rows).spacing(8))
            .height(Fill)
            .into()
    };
    column![header, body].spacing(12).padding(16).into()
}
