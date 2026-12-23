//! Chave liga/desliga no estilo do tema.

use estudy_ui_kit::EstudyTheme;
use iced::Element;
use iced::widget::toggler;

/// Chave liga/desliga.
pub(crate) fn switch<'a, Message: 'a>(
    on: bool,
    message: impl Fn(bool) -> Message + 'a,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    toggler(on)
        .on_toggle(message)
        .size(theme.fs(22.0))
        .style(move |_, status| {
            let (on, hovered) = match status {
                toggler::Status::Active { is_toggled }
                | toggler::Status::Disabled { is_toggled } => (is_toggled, false),
                toggler::Status::Hovered { is_toggled } => (is_toggled, true),
            };
            let (track, knob) = if on {
                (theme.accent, theme.on_accent)
            } else {
                (theme.panel, theme.text_muted)
            };
            toggler::Style {
                background: track.into(),
                background_border_width: 1.0,
                background_border_color: if hovered {
                    theme.accent
                } else {
                    theme.border_subtle
                },
                foreground: knob.into(),
                foreground_border_width: 0.0,
                foreground_border_color: knob,
                text_color: None,
                border_radius: None,
                padding_ratio: 0.14,
            }
        })
        .into()
}
