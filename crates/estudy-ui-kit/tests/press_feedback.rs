//! O clique precisa responder diferente do ponteiro parado em cima.

use estudy_ui_kit::{EstudyTheme, ThemeMode, ThemePreset};
use iced::widget::button::Status;

#[test]
fn pressing_looks_different_from_hovering() {
    let theme = EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light);
    let looks = [
        |t: &EstudyTheme, s| t.primary_button_style(s).background,
        |t: &EstudyTheme, s| t.ghost_button_style(s).background,
        |t: &EstudyTheme, s| t.subtle_button_style(s).background,
        |t: &EstudyTheme, s| t.pill_button_style(true, s).background,
        |t: &EstudyTheme, s| t.pill_button_style(false, s).background,
        |t: &EstudyTheme, s| t.soft_pill_button_style(true, s).background,
        |t: &EstudyTheme, s| t.soft_pill_button_style(false, s).background,
    ];
    for (index, look) in looks.iter().enumerate() {
        let hovered = look(&theme, Status::Hovered);
        assert!(hovered != look(&theme, Status::Pressed), "estilo {index}");
    }
}
