//! Utilitários visuais e de formatação compartilhados entre as fatias da UI.

pub(crate) mod cards;
pub(crate) mod clock_face;
pub(crate) mod hover;
pub(crate) mod page;
pub(crate) mod plants;
pub(crate) mod theme_thumb;

use chrono::{Datelike, NaiveDate, Weekday};
use estudy_ui_kit::{EstudyTheme, RADIUS_CONTROL};
use iced::widget::text_editor;
use iced::{Border, Color};

/// Estilo limpo para `text_editor` multi-linha alinhado aos tokens do tema.
#[must_use]
pub fn editor_soft_style(theme: EstudyTheme, status: text_editor::Status) -> text_editor::Style {
    let border_color = match status {
        text_editor::Status::Focused { .. } => theme.accent,
        text_editor::Status::Hovered => Color {
            a: 0.35,
            ..theme.text_muted
        },
        text_editor::Status::Active | text_editor::Status::Disabled => theme.border_subtle,
    };
    text_editor::Style {
        background: theme.surface_soft.into(),
        border: Border {
            color: border_color,
            width: 1.0,
            radius: RADIUS_CONTROL.into(),
        },
        placeholder: theme.text_muted,
        value: theme.text_primary,
        selection: theme.accent_subtle,
    }
}

/// Nome do dia da semana em português.
#[must_use]
pub const fn weekday_full_pt(weekday: Weekday) -> &'static str {
    match weekday {
        Weekday::Mon => "Segunda",
        Weekday::Tue => "Terça",
        Weekday::Wed => "Quarta",
        Weekday::Thu => "Quinta",
        Weekday::Fri => "Sexta",
        Weekday::Sat => "Sábado",
        Weekday::Sun => "Domingo",
    }
}

/// Nome do mês em português.
#[must_use]
pub const fn month_name_pt(month: u32) -> &'static str {
    match month {
        1 => "janeiro",
        2 => "fevereiro",
        3 => "março",
        4 => "abril",
        5 => "maio",
        6 => "junho",
        7 => "julho",
        8 => "agosto",
        9 => "setembro",
        10 => "outubro",
        11 => "novembro",
        _ => "dezembro",
    }
}
pub mod focus_chooser;

/// `150` vira `2h30`.
pub(crate) fn hours(minutes: u16) -> String {
    match (minutes / 60, minutes % 60) {
        (0, rest) => format!("{rest}min"),
        (hour, 0) => format!("{hour}h"),
        (hour, rest) => format!("{hour}h{rest:02}"),
    }
}

/// `540` vira `9h`; `570`, `9h30`.
pub(crate) fn short_clock(minute: u16) -> String {
    match (minute / 60, minute % 60) {
        (hour, 0) => format!("{hour}h"),
        (hour, rest) => format!("{hour}h{rest:02}"),
    }
}

/// Período curto: `21 a 27 dez` ou `28 dez a 3 jan`.
pub(crate) fn day_range(from: NaiveDate, to: NaiveDate) -> String {
    if from.month() == to.month() {
        format!("{} a {}", from.day(), day_month(to))
    } else {
        format!("{} a {}", day_month(from), day_month(to))
    }
}

/// Data curta: `8 jan`.
pub(crate) fn day_month(day: NaiveDate) -> String {
    let month: String = month_name_pt(day.month()).chars().take(3).collect();
    format!("{} {month}", day.day())
}
