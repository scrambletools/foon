//! The home window: the computers here that take calls, each with a Call
//! button and a choice to preview its calls, a field to call a call link,
//! the links this computer made, the mirror, and Settings.

use avb_media::EntityId;
use iced::widget::{container, toggler};
use iced::{Center, Element, Fill, Theme};
use internet_calling::{MailboxState, Problem};
use scramble_ui::component::{self, Backdrop};
use scramble_ui::{Icon, Scheme, Type, button, column, dropdown, icon, row, style};

use crate::app::Foon;
use crate::app::internet::{self, Lasting, LinkAction};
use crate::app::phone;

#[derive(Debug, Clone)]
pub enum HomeAction {
    Ring(EntityId),
    /// The switch that lets the next AVB call's callee see and hear this side while it rings.
    Preview(bool),
    /// Previews the calls of this computer here, or no longer.
    PreviewFrom(EntityId, bool),
    /// Shows this computer's camera to the person here alone.
    OpenMirror,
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
            Icon::Photo,
            crate::fl!("mirror-title"),
            foon.mirror_free().then_some(HomeAction::OpenMirror)
        ),
        component::tool(
            Icon::Settings,
            crate::fl!("settings-title"),
            Some(HomeAction::OpenSettings)
        ),
    ]
    .spacing(if phone::one_window() { 16 } else { 0 })
    .align_y(Center);
    // Where the desktop draws no title bar, the window has a close button of its own.
    if !phone::one_window() && !scramble_ui::desktop::draws_title_bars() {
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
            .padding(phone::beyond(foon.phone.insets, 16.0))
            .into();
    }
    let mut sections = column![].spacing(8);
    if crate::paths::AVB {
        sections = sections
            .push(component::section(crate::fl!("home-avb-section")))
            .push(avb_body(foon, false));
    }
    sections = sections
        .push(component::section(crate::fl!("home-internet-section")))
        .push(internet_body(foon));
    // The scrollbar stands in the window's margin, beside the content.
    let edges = phone::beyond(foon.phone.insets, 16.0);
    let margin = iced::Padding::ZERO.right(edges.right);
    column![
        container(header).padding(margin),
        component::scroll(container(sections).padding(margin)).height(Fill)
    ]
    .spacing(12)
    .padding(edges.right(0))
    .into()
}

/// A switch that lets the next call's other side see and hear this side while it rings.
fn preview_switch<'a>(
    on: bool,
    toggled: impl Fn(bool) -> HomeAction + 'a,
) -> Element<'a, HomeAction> {
    scramble_ui::dir::row(vec![
        toggler(on)
            .on_toggle(toggled)
            .size(24)
            .style(style::switch)
            .into(),
        scramble_ui::styled(crate::fl!("call-preview-switch"), Type::BodyMedium)
            .style(style::on_surface_variant)
            .into(),
    ])
    .spacing(12)
    .align_y(Center)
    .into()
}

/// The computers here that take calls, each with a choice to see and hear
/// its callers before answering, and the next call's preview switch,
/// filling the window where `fill`, else as a part of it.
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
    if let Some(said) = foon.avb_unavailable() {
        return empty(Icon::VideocamOff, crate::fl!("settings-avb-calls"), said);
    }
    if !foon.settings.calls && crate::paths::AVB {
        return empty(
            Icon::VideocamOff,
            crate::fl!("settings-avb-calls"),
            crate::fl!("home-calls-off"),
        );
    }
    if foon.settings.interface.is_none() && crate::paths::AVB {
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
        let previews = foon.settings.previews(callable.entity.0);
        card(
            row![
                icon::filled(Icon::Computer, 24).style(style::on_surface_variant),
                scramble_ui::aligned(scramble_ui::styled(callable.name.clone(), Type::BodyLarge)),
                component::toggle_tool(
                    Icon::Videocam,
                    crate::fl!("home-computer-previews"),
                    previews,
                    HomeAction::PreviewFrom(callable.entity, !previews),
                ),
                call,
            ]
            .spacing(12)
            .align_y(Center),
        )
    });
    let list = iced::widget::Column::with_children(rows).spacing(8);
    let preview = preview_switch(foon.avb_preview, HomeAction::Preview);
    if fill {
        column![component::scroll(list).height(Fill), preview]
            .spacing(8)
            .into()
    } else {
        column![list, preview].spacing(8).into()
    }
}

/// A field to call a link, with a switch that lets the next call's other
/// side see and hear this one while it rings, how the mailbox stands,
/// and the links this computer made, each to preview callers of, copy or
/// withdraw, with a button for another.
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
    let preview = preview_switch(form.preview, move |on| link(LinkAction::Preview(on)));
    let mut body = column![
        row![field, call].spacing(8).align_y(Center),
        container(preview).padding(iced::Padding::ZERO.top(8))
    ]
    .spacing(8);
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
        .push(note(if phone::on_phone() {
            crate::fl!("home-links-note-phone")
        } else {
            crate::fl!("home-links-note")
        }))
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
                component::toggle_tool(
                    Icon::Videocam,
                    crate::fl!("home-link-previews"),
                    made.previews,
                    link(LinkAction::Previews(made.link.link, !made.previews)),
                ),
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
