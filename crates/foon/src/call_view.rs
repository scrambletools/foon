//! A call's window: who the call is with, how it stands, and what can be
//! done about it, as avb-media says it stands. Once answered, the other
//! side's camera fills it, or its name while that camera is off, this
//! side's own shows small and mirrored in a corner it can be dragged to,
//! and Mute, Camera and Hang up float at the bottom, or stay in a bar
//! there when Settings keep them from floating. What keeps the call's
//! sound from this computer's microphone or speakers shows at the top.
//! While a call rings with a preview running, the caller sees its own
//! picture under a sign that the other side sees and hears it, and the
//! other side sees the caller's picture before it answers.

use iced::widget::{container, mouse_area, opaque, space, stack, toggler};
use iced::{Center, Color, Element, Fill, Padding, Size, Theme, border, mouse};
use scramble_media::edit::Transform;
use scramble_media_view::Video;
use scramble_ui::component;
use scramble_ui::{Icon, Scheme, Type, button, column, icon, row, style};
use tslan_av_calling::{Call, Ended, Phase};

use crate::app::call::{CallAction, CallMedia, Corner, Pictures, Shown};
use crate::app::phone::{beyond, on_phone, one_window};

/// This side's own picture: this share of the window's width, within
/// these bounds, sixteen by nine.
const OWN_SHARE: f32 = 0.25;
const OWN_WIDTH: (f32, f32) = (120.0, 320.0);

/// How a call's buttons show: floating over its pictures, `shown` or
/// slid away, or in a bar at the bottom of the window.
#[derive(Debug, Clone, Copy)]
pub struct Controls {
    pub floating: bool,
    pub shown: bool,
    /// How see-through floating buttons are, in percent.
    pub transparency: f32,
}

/// How a ringing call's preview stands, as the window shows it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Preview {
    /// For a call made here, whether the person lets the other side see and hear them, while they may still change it.
    pub switch: Option<bool>,
    /// The other side sees and hears the caller.
    pub running: bool,
}

/// The window's body for `call`, its pictures in `media`, this side
/// muted or its camera off as `(muted, camera_off)`, its `preview` as it
/// rings, saying `notices` of its sound, in a window `size` big, its
/// buttons as `controls` say, clear of a phone's bars in `insets`.
#[allow(clippy::too_many_arguments)]
pub fn view<'a>(
    call: Option<&Call>,
    media: &'a CallMedia,
    (muted, camera_off): (bool, bool),
    preview: Preview,
    notices: Vec<String>,
    size: Size,
    controls: Controls,
    insets: Padding,
) -> Element<'a, CallAction> {
    let in_call = call.is_some_and(|call| call.phase == Phase::InCall);
    let body = if in_call {
        in_call_view(call, media, (muted, camera_off), size, controls, insets)
    } else {
        ringing_view(call, media, preview, insets)
    };
    match notices_view(notices, insets) {
        Some(notices) => stack![body, notices].into(),
        None => body,
    }
}

/// The call under way: the other side's camera, or its name where it
/// sends none or its pictures stopped, this side's own picture, and the
/// buttons.
fn in_call_view<'a>(
    call: Option<&Call>,
    media: &'a CallMedia,
    (muted, camera_off): (bool, bool),
    size: Size,
    controls: Controls,
    insets: Padding,
) -> Element<'a, CallAction> {
    let quiet = call.is_some_and(|call| call.quiet);
    let other: Element<'a, CallAction> = match &media.remote {
        // Unheard, the other side may be gone: said so, not its last
        // picture or a camera gone off.
        _ if quiet => status_view(call, false, Preview::default()),
        Some(shown) => match shown.pictures() {
            Pictures::Coming => container(picture(shown, false))
                .width(Fill)
                .height(Fill)
                .style(|_theme: &Theme| container::Style {
                    background: Some(iced::Color::BLACK.into()),
                    ..container::Style::default()
                })
                .into(),
            // Its camera went off: its name, not its last picture.
            Pictures::Stopped => status_view(call, true, Preview::default()),
            Pictures::Awaited => status_view(call, false, Preview::default()),
        },
        None => status_view(call, false, Preview::default()),
    };
    let own: Element<'a, CallAction> = match &media.own {
        Some(shown) => {
            let width = (size.width * OWN_SHARE).clamp(OWN_WIDTH.0, OWN_WIDTH.1);
            // As a phone is held: its camera's pictures are upright too.
            let height = if on_phone() && size.height > size.width {
                width * 16.0 / 9.0
            } else {
                width * 9.0 / 16.0
            };
            let framed = container(picture(shown, true))
                .width(width)
                .height(height)
                .style(|theme: &Theme| container::Style {
                    background: Some(iced::Color::BLACK.into()),
                    border: border::rounded(12)
                        .width(2)
                        .color(Scheme::of(theme).outline_variant),
                    ..container::Style::default()
                });
            let grabbed = mouse_area(framed)
                .on_press(CallAction::DragStart)
                .interaction(mouse::Interaction::Grab);
            let placed = container(grabbed)
                .width(Fill)
                .height(Fill)
                .padding(beyond(insets, 16.0));
            let placed = match media.corner {
                Corner::TopLeft => placed.align_left(Fill).align_top(Fill),
                Corner::TopRight => placed.align_right(Fill).align_top(Fill),
                Corner::BottomLeft => placed.align_left(Fill).align_bottom(Fill),
                // Above floating buttons.
                Corner::BottomRight if controls.floating => {
                    placed.align_right(Fill).align_bottom(Fill).padding(beyond(
                        insets,
                        Padding {
                            bottom: if one_window() { 128.0 } else { 96.0 },
                            ..Padding::new(16.0)
                        },
                    ))
                }
                Corner::BottomRight => placed.align_right(Fill).align_bottom(Fill),
            };
            placed.into()
        }
        None => container(iced::widget::space()).into(),
    };
    let (mute_icon, mute_label) = if muted {
        (Icon::MicOff, crate::fl!("action-unmute"))
    } else {
        (Icon::Mic, crate::fl!("action-mute"))
    };
    let camera_icon = if camera_off {
        Icon::VideocamOff
    } else {
        Icon::Videocam
    };
    let buttons = row![
        component::toggle_tool(mute_icon, mute_label, muted, CallAction::ToggleMute),
        component::toggle_tool(
            camera_icon,
            crate::fl!("call-camera"),
            camera_off,
            CallAction::ToggleCamera
        ),
        scramble_ui::with_icon(
            button::Kind::Filled,
            Icon::Close,
            crate::fl!("call-hang-up")
        )
        .size(button::Size::Medium)
        .on_press(CallAction::Leave),
    ]
    .spacing(8)
    .align_y(Center);
    // A window of the call's own says the name in its title.
    let buttons = match call.filter(|_| one_window()) {
        Some(call) => column![
            container(scramble_ui::styled(call.name.clone(), Type::LabelLarge)).max_width(280),
            buttons
        ]
        .spacing(8)
        .align_x(Center),
        None => column![buttons],
    };
    // One tree either way, the pictures first, so how the buttons show never resets them.
    let (docked, floating): (Element<'a, CallAction>, Element<'a, CallAction>) =
        if !controls.floating {
            let bar = container(buttons)
                .width(Fill)
                .padding(Padding {
                    top: 8.0,
                    ..beyond(insets, [8.0, 12.0])
                })
                .align_x(Center)
                .style(style::chrome);
            (bar.into(), space().into())
        } else if controls.shown {
            (
                space().into(),
                floating_buttons(buttons, controls.transparency, insets),
            )
        } else {
            (space().into(), space().into())
        };
    mouse_area(stack![column![stack![other, own], docked], floating])
        .on_move(CallAction::DragMove)
        .on_release(CallAction::DragEnd)
        .on_exit(CallAction::PointerLeft)
        .into()
}

/// The buttons floating at the bottom, sliding up as they show, as
/// see-through as `transparency` says, in percent: they stay while the
/// pointer is on them.
fn floating_buttons<'a>(
    buttons: impl Into<Element<'a, CallAction>>,
    transparency: f32,
    insets: Padding,
) -> Element<'a, CallAction> {
    let opacity = 1.0 - (transparency / 100.0).clamp(0.0, 0.9);
    let pill = container(buttons)
        .padding([8, 12])
        .style(move |theme: &Theme| {
            let scheme = Scheme::of(theme);
            // Only the pill shows the picture through it; its buttons stay solid.
            let mut shadow = scramble_ui::elevation::shadow(&scheme, 3);
            shadow.color.a *= opacity;
            container::Style {
                background: Some(
                    Color {
                        a: opacity,
                        ..scheme.chrome
                    }
                    .into(),
                ),
                text_color: Some(scheme.on_surface),
                border: border::rounded(scramble_ui::shape::surface()),
                shadow,
                ..container::Style::default()
            }
        });
    let held = mouse_area(opaque(pill))
        .on_enter(CallAction::OverControls(true))
        .on_exit(CallAction::OverControls(false));
    let rising = scramble_ui::enter::enter(
        container(held)
            .width(Fill)
            .align_x(Center)
            .padding(beyond(insets, 16.0)),
        scramble_ui::enter::From::Offset(0.0, 1.0),
    );
    container(rising)
        .width(Fill)
        .height(Fill)
        .align_bottom(Fill)
        .into()
}

/// What keeps the call's sound from this computer's devices, at the top
/// of the window, over whatever shows: none where nothing does.
fn notices_view<'a>(notices: Vec<String>, insets: Padding) -> Option<Element<'a, CallAction>> {
    if notices.is_empty() {
        return None;
    }
    let lines = notices
        .into_iter()
        .fold(column![].spacing(4), |lines, notice| {
            lines.push(scramble_ui::styled(notice, Type::BodyMedium).style(style::error_text))
        });
    let band = container(lines)
        .padding([8, 16])
        .max_width(640)
        .style(|theme: &Theme| container::Style {
            background: Some(Scheme::of(theme).surface_container.into()),
            border: border::rounded(16),
            ..container::Style::default()
        });
    Some(
        container(band)
            .width(Fill)
            .align_x(Center)
            .padding(beyond(insets, 16.0))
            .into(),
    )
}

/// One of the call's pictures, mirrored for this side's own.
fn picture(shown: &Shown, mirrored: bool) -> Element<'_, CallAction> {
    Video::new(&shown.player, &shown.screen)
        .transform(Transform { turns: 0, mirrored })
        .into()
}

/// The call before it is answered, or once it ended. With a `preview`
/// running, the caller's own picture fills its window and the caller's
/// fills the other side's, under how the call stands.
fn ringing_view<'a>(
    call: Option<&Call>,
    media: &'a CallMedia,
    preview: Preview,
    insets: Padding,
) -> Element<'a, CallAction> {
    let outgoing = call.is_some_and(|call| call.outgoing);
    let shown = if !preview.running {
        None
    } else if outgoing {
        media.own.as_ref()
    } else {
        media
            .remote
            .as_ref()
            .filter(|shown| shown.pictures() == Pictures::Coming)
    };
    let Some(shown) = shown else {
        return status_view(call, false, preview);
    };
    let backdrop = container(picture(shown, outgoing))
        .width(Fill)
        .height(Fill)
        .style(|_theme: &Theme| container::Style {
            background: Some(Color::BLACK.into()),
            ..container::Style::default()
        });
    // Narrow enough for both buttons in the narrowest window.
    let card = container(status_column(call, false, preview, false))
        .padding([16, 12])
        .max_width(560)
        .style(|theme: &Theme| {
            let scheme = Scheme::of(theme);
            container::Style {
                background: Some(scheme.chrome.into()),
                text_color: Some(scheme.on_surface),
                border: border::rounded(scramble_ui::shape::surface()),
                shadow: scramble_ui::elevation::shadow(&scheme, 3),
                ..container::Style::default()
            }
        });
    let placed = container(card)
        .width(Fill)
        .height(Fill)
        .align_x(Center)
        .align_bottom(Fill)
        .padding(beyond(insets, 8.0));
    stack![backdrop, placed].into()
}

/// The call as it rings, as it waits for the other side's camera or
/// that camera is off, `camera_off`, as the other side goes unheard, or
/// as it ended: the name, how it stands, and what can be done.
fn status_view<'a>(
    call: Option<&Call>,
    camera_off: bool,
    preview: Preview,
) -> Element<'a, CallAction> {
    container(status_column(call, camera_off, preview, true))
        .center(Fill)
        .padding(24)
        .into()
}

/// The sign on the caller's side that the other side sees and hears it
/// as the call rings, in the colors of a warning so it can't be missed.
fn previewing_sign<'a>() -> Element<'a, CallAction> {
    container(
        scramble_ui::dir::row(vec![
            icon::filled(Icon::Videocam, 20).into(),
            icon::filled(Icon::Mic, 20).into(),
            scramble_ui::styled(crate::fl!("call-previewing"), Type::LabelLarge).into(),
        ])
        .spacing(8)
        .align_y(Center),
    )
    .padding([6, 14])
    .style(|theme: &Theme| {
        let scheme = Scheme::of(theme);
        container::Style {
            background: Some(scheme.error_container.into()),
            text_color: Some(scheme.on_error_container),
            border: border::rounded(16),
            ..container::Style::default()
        }
    })
    .into()
}

/// The name, how the call stands, what its preview does, and what can
/// be done, under a large camera glyph where `glyph` says.
fn status_column<'a>(
    call: Option<&Call>,
    camera_off: bool,
    preview: Preview,
    glyph: bool,
) -> iced::widget::Column<'a, CallAction> {
    let name = call.map(|call| call.name.clone()).unwrap_or_default();
    let phase = call.map(|call| call.phase);
    let quiet = call.is_some_and(|call| call.quiet);
    let status = match phase {
        Some(Phase::Calling) => crate::fl!("call-calling"),
        Some(Phase::Ringing) => crate::fl!("call-ringing"),
        Some(Phase::Incoming) => crate::fl!("call-incoming"),
        Some(Phase::InCall) if quiet => crate::fl!("call-interrupted"),
        Some(Phase::InCall) if camera_off => crate::fl!("call-camera-off"),
        Some(Phase::InCall) => crate::fl!("call-in-call"),
        Some(Phase::Ended(why)) => ended(why),
        None => crate::fl!("call-ended"),
    };
    let action = |kind, glyph, label: String, action| -> Element<'a, CallAction> {
        scramble_ui::with_icon(kind, glyph, label)
            .size(button::Size::Medium)
            .on_press(action)
            .into()
    };
    let actions: Vec<Element<'a, CallAction>> = match phase {
        Some(Phase::Incoming) => vec![
            action(
                button::Kind::Tonal,
                Icon::Close,
                crate::fl!("call-decline"),
                CallAction::Decline,
            ),
            action(
                button::Kind::Filled,
                Icon::Check,
                crate::fl!("call-accept"),
                CallAction::Accept,
            ),
        ],
        Some(Phase::Calling | Phase::Ringing) => vec![action(
            button::Kind::Tonal,
            Icon::Close,
            crate::fl!("common-cancel"),
            CallAction::Leave,
        )],
        // The buttons float over the call under way.
        Some(Phase::InCall) => Vec::new(),
        Some(Phase::Ended(_)) | None => vec![action(
            button::Kind::Tonal,
            Icon::Close,
            crate::fl!("common-close"),
            CallAction::Close,
        )],
    };
    let outgoing = call.is_some_and(|call| call.outgoing);
    let mut column = column![].spacing(16).align_x(Center);
    if glyph {
        let glyph = if camera_off {
            Icon::VideocamOff
        } else {
            Icon::Videocam
        };
        column = column.push(icon::filled(glyph, 56).style(style::primary_text));
    }
    column = column
        .push(scramble_ui::styled(name, Type::HeadlineMedium))
        .push(scramble_ui::styled(status, Type::BodyLarge).style(style::on_surface_variant));
    if preview.running && outgoing {
        column = column.push(previewing_sign());
    } else if preview.running {
        column = column.push(
            scramble_ui::styled(crate::fl!("call-preview-incoming"), Type::BodyMedium)
                .style(style::on_surface_variant),
        );
    }
    if let Some(on) = preview.switch {
        column = column.push(
            scramble_ui::dir::row(vec![
                toggler(on)
                    .on_toggle(CallAction::PermitPreview)
                    .size(24)
                    .style(style::switch)
                    .into(),
                scramble_ui::styled(crate::fl!("call-preview-switch"), Type::BodyMedium).into(),
            ])
            .spacing(12)
            .align_y(Center),
        );
    }
    column.push(scramble_ui::dir::row(actions).spacing(12))
}

/// How the call ended, as its window says it.
fn ended(why: Ended) -> String {
    match why {
        Ended::Left => crate::fl!("call-ended"),
        Ended::Declined => crate::fl!("call-declined"),
        Ended::Busy => crate::fl!("call-busy"),
        Ended::NoAnswer => crate::fl!("call-no-answer"),
        Ended::Unreachable => crate::fl!("call-unreachable"),
        Ended::Unavailable => crate::fl!("call-unavailable"),
        Ended::Missed => crate::fl!("call-missed"),
        Ended::HungUp => crate::fl!("call-hung-up"),
        Ended::Lost => crate::fl!("call-lost"),
    }
}
