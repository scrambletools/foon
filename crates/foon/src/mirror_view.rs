//! The mirror's window: this computer's camera, mirrored, filling it, or
//! why there is no picture.

use iced::widget::{container, stack};
use iced::{Color, Element, Fill, Padding, Theme};
use scramble_media::edit::Transform;
use scramble_ui::Icon;
use scramble_ui::component;

use crate::app::mirror::{Mirror, Standing};
use crate::app::phone::beyond;

#[derive(Debug, Clone, Copy)]
pub enum MirrorAction {
    Close,
    /// Nothing to do.
    Nothing,
}

/// The window's body, with a close button where the window manager draws none.
pub fn view(mirror: &Mirror, close_button: bool, insets: Padding) -> Element<'_, MirrorAction> {
    let said = |glyph, supporting: String| {
        component::empty_state(glyph, crate::fl!("mirror-title"), supporting)
    };
    let body: Element<'_, MirrorAction> = match mirror.standing() {
        Standing::Opening => said(Icon::Videocam, String::new()),
        Standing::Missing => said(Icon::VideocamOff, crate::fl!("mirror-none")),
        Standing::Failed(error) => {
            said(Icon::VideocamOff, crate::fl!("mirror-error", error = error))
        }
        Standing::Showing => container(crate::video::view(
            &mirror.shown.player,
            mirror.shown.surface,
            Transform {
                turns: 0,
                mirrored: true,
            },
            mirror.shown.activity.clone(),
            false,
            MirrorAction::Nothing,
        ))
        .width(Fill)
        .height(Fill)
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::BLACK.into()),
            ..container::Style::default()
        })
        .into(),
    };
    if !close_button {
        return body;
    }
    let close = component::tool(
        Icon::Close,
        crate::fl!("common-close"),
        Some(MirrorAction::Close),
    );
    // On a surface of its own, so it shows over any picture.
    let close = container(close).style(|theme: &Theme| container::Style {
        background: Some(scramble_ui::Scheme::of(theme).chrome.into()),
        border: iced::border::rounded(24),
        ..container::Style::default()
    });
    stack![
        body,
        container(close)
            .align_right(Fill)
            .padding(beyond(insets, 8.0))
    ]
    .into()
}
