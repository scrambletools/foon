//! The home window: the computers here that take calls, each with a Call
//! button, a field to call a call link, the links this computer made,
//! and Settings.

use avb_media::EntityId;
use iced::widget::{container, scrollable};
use iced::{Center, Element, Fill, Theme};
use internet_calling::{MailboxState, Problem};
use scramble_ui::component::{self, Backdrop};
use scramble_ui::{Icon, Scheme, Type, button, column, dropdown, icon, row, style};

use crate::app::Foon;
use crate::app::internet::{self, Lasting, LinkAction};

#[derive(Debug, Clone)]
pub enum HomeAction {
    Ring(EntityId),
    OpenSettings,
    Close,
    Link(LinkAction),
}

fn note<'a>(text: String) -> Element<'a, HomeAction> {
    scramble_ui::aligned(
        scramble_ui::styled(text, Type::BodyMedium).style(style::on_surface_variant),
    )
}

fn error<'a>(text: String) -> Element<'a, HomeAction> {
    scramble_ui::aligned(scramble_ui::styled(text, Type::BodyMedium).style(style::error_text))
}

/// A row of the window's lists, on its own surface.
fn card<'a>(content: impl Into<Element<'a, HomeAction>>) -> Element<'a, HomeAction> {
    container(content)
        .padding([8, 12])
        .style(|theme: &Theme| container::Style {
            background: Some(Scheme::of(theme).surface_container.into()),
            border: iced::border::rounded(12),
            ..container::Style::default()
        })
        .into()
}

pub fn view(foon: &Foon) -> Element<'_, HomeAction> {
    let mut header = row![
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
    // Where the desktop draws no title bar, the window has a close button of its own.
    if !scramble_ui::desktop::draws_title_bars() {
        header = header.push(component::tool(
            Icon::Close,
            crate::fl!("common-close"),
            Some(HomeAction::Close),
        ));
    }
    // With internet calls off, the computers here fill the window as they always did.
    if foon.internet.is_none() && foon.internet_error.is_none() {
        return column![header, avb_body(foon, true)]
            .spacing(12)
            .padding(16)
            .into();
    }
    let mut sections = column![].spacing(8);
    // Windows has no AVB, so no computers here to find.
    if !cfg!(windows) {
        sections = sections
            .push(component::section(crate::fl!("home-avb-section")))
            .push(avb_body(foon, false));
    }
    sections = sections
        .push(component::section(crate::fl!("home-internet-section")))
        .push(internet_body(foon));
    column![header, scrollable(sections).height(Fill)]
        .spacing(12)
        .padding(16)
        .into()
}

/// The computers here that take calls, filling the window where `fill`,
/// else as a part of it.
fn avb_body(foon: &Foon, fill: bool) -> Element<'_, HomeAction> {
    let empty = |glyph, headline: String, supporting: String| {
        if fill {
            component::empty_state(glyph, headline, supporting)
        } else if supporting.is_empty() {
            note(headline)
        } else {
            note(supporting)
        }
    };
    // Windows has no AVB, so no settings to point at, and it finds no one.
    if !foon.settings.calls && !cfg!(windows) {
        return empty(
            Icon::VideocamOff,
            crate::fl!("settings-avb-calls"),
            crate::fl!("home-calls-off"),
        );
    }
    if foon.settings.interface.is_none() && !cfg!(windows) {
        return empty(
            Icon::Lan,
            crate::fl!("settings-avb-interface"),
            crate::fl!("home-no-interface"),
        );
    }
    if let Some(said) = &foon.avb_error {
        return if fill {
            component::empty_state(Icon::Error, crate::fl!("app-name"), said.clone())
        } else {
            error(said.clone())
        };
    }
    if foon.calls.callable.is_empty() {
        return empty(Icon::Computer, crate::fl!("call-none"), String::new());
    }
    // One call at a time: the buttons wait while one rings or lasts.
    let free = foon.call_free();
    let rows = foon.calls.callable.iter().map(|callable| {
        let call = scramble_ui::with_icon(
            button::Kind::Tonal,
            Icon::Videocam,
            crate::fl!("action-call"),
        )
        .size(button::Size::Small)
        .on_press_maybe(free.then_some(HomeAction::Ring(callable.entity)));
        card(
            row![
                icon::filled(Icon::Computer, 24).style(style::on_surface_variant),
                scramble_ui::aligned(scramble_ui::styled(callable.name.clone(), Type::BodyLarge)),
                call,
            ]
            .spacing(12)
            .align_y(Center),
        )
    });
    let list = iced::widget::Column::with_children(rows).spacing(8);
    if fill {
        scrollable(list).height(Fill).into()
    } else {
        list.into()
    }
}

/// A field to call a link, how the mailbox stands, and the links this
/// computer made, each to copy or withdraw, with a button for another.
fn internet_body(foon: &Foon) -> Element<'_, HomeAction> {
    let link = |action| HomeAction::Link(action);
    if let Some(said) = &foon.internet_error {
        return error(said.clone());
    }
    let Some(internet) = &foon.internet else {
        return iced::widget::space().into();
    };
    let form = &foon.link_form;
    let free = foon.call_free();
    let field = component::text_field(
        crate::fl!("home-link-field"),
        &form.typed,
        Backdrop::Surface,
        |input| {
            input
                .on_input(move |typed| link(LinkAction::Typed(typed)))
                .on_submit(link(LinkAction::Open))
        },
    );
    let call = scramble_ui::with_icon(
        button::Kind::Filled,
        Icon::Videocam,
        crate::fl!("action-call"),
    )
    .size(button::Size::Small)
    .on_press_maybe((free && !form.typed.trim().is_empty()).then_some(link(LinkAction::Open)));
    let mut body = column![row![field, call].spacing(8).align_y(Center)].spacing(8);
    if form.unreadable {
        body = body.push(error(crate::fl!("home-link-unreadable")));
    }
    let lastings: Vec<String> = Lasting::ALL.into_iter().map(Lasting::label).collect();
    let pick = dropdown::pick(lastings, Some(form.lasting.label()), move |picked| {
        link(LinkAction::Lasting(
            Lasting::ALL
                .into_iter()
                .find(|lasting| lasting.label() == picked)
                .unwrap_or_default(),
        ))
    })
    .width(Fill);
    let make = scramble_ui::with_icon(
        button::Kind::Tonal,
        Icon::Link,
        crate::fl!("home-link-make"),
    )
    .size(button::Size::Small)
    .on_press(link(LinkAction::Make));
    body = body
        .push(note(crate::fl!("home-links-note")))
        .push(row![pick, make].spacing(8).align_y(Center));
    match internet.snapshot.mailbox {
        MailboxState::Connecting => body = body.push(note(crate::fl!("home-mailbox-connecting"))),
        MailboxState::Down => body = body.push(error(crate::fl!("home-mailbox-down"))),
        MailboxState::NotMade | MailboxState::Connected => {}
    }
    if internet.snapshot.problem == Some(Problem::TooManyLinks) {
        body = body.push(error(crate::fl!("home-too-many-links")));
    }
    for made in &internet.snapshot.links {
        let copied = form.copied == Some(made.link.link);
        let (copy_glyph, copy_label) = if copied {
            (Icon::Check, crate::fl!("home-link-copied"))
        } else {
            (Icon::ContentCopy, crate::fl!("home-link-copy"))
        };
        body = body.push(card(
            row![
                icon::filled(Icon::Link, 24).style(style::on_surface_variant),
                column![
                    scramble_ui::styled(internet::short(&made.link), Type::BodyLarge),
                    note(internet::ends(made.expires)),
                ]
                .spacing(2)
                .width(Fill),
                component::tool(
                    copy_glyph,
                    copy_label,
                    Some(link(LinkAction::Copy(made.link)))
                ),
                component::tool(
                    Icon::Delete,
                    crate::fl!("home-link-withdraw"),
                    Some(link(LinkAction::Withdraw(made.link.link)))
                ),
            ]
            .spacing(12)
            .align_y(Center),
        ));
    }
    body.into()
}
