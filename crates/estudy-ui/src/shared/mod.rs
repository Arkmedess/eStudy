//! Utilitários visuais e de formatação compartilhados entre as fatias da UI.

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

/// Nome completo do dia da semana em português a partir de uma data.
#[must_use]
pub fn weekday_full_pt_from_date(date: NaiveDate) -> &'static str {
    weekday_full_pt(date.weekday())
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

/// Mapeia o token semântico de cor de projeto para um índice da paleta `CategoryColor`.
#[must_use]
pub fn project_color_index(color_token: &str, fallback_idx: usize) -> usize {
    match color_token {
        "sage" => 0,
        "terracotta" => 1,
        "slate" => 2,
        "ochre" => 3,
        "lavender" => 4,
        "moss" => 5,
        "coral" => 6,
        _ => fallback_idx % 7,
    }
}
