//! As paletas do app de celular saem daqui, para os dois nunca divergirem.
//!
//! Mudou um tema? `UPDATE_PHONE_PALETTES=1 cargo test -p estudy-ui-kit --test phone_palettes`.
#![allow(clippy::expect_used)]

use std::fmt::Write as _;
use std::path::Path;

use estudy_ui_kit::{CategoryColor, EstudyTheme, FONT_MONO_MEDIUM, FONT_SANS_BOLD, ThemePreset};
use estudy_ui_kit::{ThemeMode, contrast_ratio};
use iced::Color;

/// Nome gravado em `appearance.theme`.
const THEMES: [(ThemePreset, &str); 10] = [
    (ThemePreset::OlivaOrganico, "oliva"),
    (ThemePreset::EstudyMenta, "menta"),
    (ThemePreset::CyberMinimalist, "cyber"),
    (ThemePreset::SolarAmber, "amber"),
    (ThemePreset::VelvetSakura, "sakura"),
    (ThemePreset::Lavanda, "lavanda"),
    (ThemePreset::Barro, "barro"),
    (ThemePreset::Aquario, "aquario"),
    (ThemePreset::Navegacao, "navegacao"),
    (ThemePreset::Fliperama, "fliperama"),
];

fn ink(color: Color) -> String {
    let [r, g, b, a] = color.into_rgba8();
    format!("Color(0x{a:02X}{r:02X}{g:02X}{b:02X})")
}

fn palette(theme: EstudyTheme) -> String {
    let title = match theme.title_font() {
        font if font == FONT_SANS_BOLD => "sans",
        font if font == FONT_MONO_MEDIUM => "mono",
        _ => "serif",
    };
    let mut text = String::from("StudyColors(\n");
    for (name, color) in [
        ("bg", theme.bg),
        ("panel", theme.panel),
        ("card", theme.card),
        ("border", theme.border_subtle),
        ("text", theme.text_primary),
        ("muted", theme.text_muted),
        ("accent", theme.accent),
        ("onAccent", theme.on_accent),
        ("accentSubtle", theme.accent_subtle),
        ("vivid", theme.vivid()),
        ("success", theme.success),
        ("warning", theme.warning),
        ("danger", theme.danger),
    ] {
        writeln!(text, "      {name}: {},", ink(color)).expect("texto");
    }
    let mode = if theme.mode == ThemeMode::Light {
        "light"
    } else {
        "dark"
    };
    write!(
        text,
        "      categories: _{mode}Categories,\n      cardRadius: {:?},\n      controlRadius: {:?},\n      titleFont: Fonts.{title},\n      titleRatio: {:?},\n    )",
        theme.card_radius(),
        theme.control_radius(),
        theme.title_ratio(),
    )
    .expect("texto");
    text
}

fn categories(mode: ThemeMode, name: &str) -> String {
    let theme = EstudyTheme::resolve(ThemePreset::OlivaOrganico, mode);
    let mut text = format!("const _{name}Categories = [\n");
    for tone in CategoryColor::ALL {
        let (solid, chip) = (ink(tone.solid(theme)), ink(tone.chip(theme)));
        writeln!(text, "  CategoryTone({solid}, {chip}),").expect("texto");
    }
    text + "];\n"
}

fn dart() -> String {
    let mut text = String::from(
        "// Gerado por crates/estudy-ui-kit/tests/phone_palettes.rs; não edite.\nimport 'package:material_ui/material_ui.dart';\n\nimport 'tokens.dart';\n\n/// Os temas do computador, pelo nome gravado; claro e escuro.\nconst palettes = <String, (StudyColors, StudyColors)>{\n",
    );
    for (preset, key) in THEMES {
        let [light, dark] = [ThemeMode::Light, ThemeMode::Dark]
            .map(|mode| palette(EstudyTheme::resolve(preset, mode)));
        writeln!(text, "  '{key}': (\n    {light},\n    {dark},\n  ),").expect("texto");
    }
    text.push_str("};\n\n");
    text.push_str(&categories(ThemeMode::Light, "light"));
    text.push('\n');
    text.push_str(&categories(ThemeMode::Dark, "dark"));
    text
}

#[test]
fn the_phone_has_the_same_palettes() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../apps/estudy-phone/lib/src/theme/palettes.dart");
    let wanted = dart();
    if std::env::var_os("UPDATE_PHONE_PALETTES").is_some() {
        std::fs::write(&file, &wanted).expect("gravar as paletas");
    }
    let found = std::fs::read_to_string(&file).unwrap_or_default();
    assert!(
        found == wanted,
        "paletas do celular velhas: rode com UPDATE_PHONE_PALETTES=1"
    );
}

#[test]
fn every_theme_the_phone_shows_can_be_read() {
    for (preset, key) in THEMES {
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            let theme = EstudyTheme::resolve(preset, mode);
            assert!(contrast_ratio(theme.text_muted, theme.bg) >= 4.5, "{key}");
            assert!(
                contrast_ratio(theme.on_accent, theme.accent) >= 4.5,
                "{key}"
            );
        }
    }
}
