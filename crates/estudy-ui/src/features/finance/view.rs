//! Tela de Finanças: cabeçalho com o olho, as visões e o lançamento rápido.

use chrono::{Datelike, NaiveDate};
use estudy_ui_kit::widgets::{icon_svg, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_SM,
    Icon, RADIUS_PILL, SPACE_2, SPACE_3, SPACE_4,
};
use iced::widget::{button, column, container, row, space, tooltip};
use iced::{Alignment, Border, Element, Length, Size};

use super::ledger::view_ledger;
use super::month::{view_first_steps, view_month};
use super::parts::{View, icon_button, plain, way_ink};
use super::plan::view_plan;
use super::state::{FinanceMessage, FinanceState, FinanceTab};
use crate::shared::hover::name_tip;
use crate::shared::month_name_pt;
use crate::shared::page::{entry_field, page_frame, page_title, thin_scroll};

const TABS: [(FinanceTab, &str); 3] = [
    (FinanceTab::Month, "O mês"),
    (FinanceTab::Ledger, "Lançamentos"),
    (FinanceTab::Plan, "Planejar"),
];
/// A partir daqui a coluna lateral fica ao lado.
const TWO_COLUMNS_FROM: f32 = 900.0;
/// A partir daqui ela ganha a largura cheia.
const ROOMY_FROM: f32 = 1350.0;
/// A partir desta altura cabem os blocos extras.
const TALL_FROM: f32 = 900.0;
/// Abaixo disto o lançamento rápido desce para a segunda linha.
const ONE_LINE_FROM: f32 = 1120.0;
const EYE: f32 = 34.0;
/// Barra da janela, título da tela e margens.
const ABOVE: f32 = 120.0;

/// Espaço da tela e o dia de hoje.
#[derive(Debug, Clone, Copy)]
pub(super) struct Space {
    pub(super) width: f32,
    pub(super) height: f32,
    pub(super) today: NaiveDate,
}

impl Space {
    /// Largura da coluna lateral, quando ela cabe ao lado.
    pub(super) fn side(self) -> Option<f32> {
        if self.width < TWO_COLUMNS_FROM {
            None
        } else if self.width < ROOMY_FROM {
            Some(330.0)
        } else {
            Some(400.0)
        }
    }

    /// Altura abaixo do cabeçalho.
    pub(super) fn body(self) -> f32 {
        let second_line = if self.width < ONE_LINE_FROM {
            44.0
        } else {
            0.0
        };
        self.height - ABOVE - second_line
    }

    pub(super) fn is_tall(self) -> bool {
        self.height >= TALL_FROM
    }
}

/// Renderiza a tela de Finanças.
pub(crate) fn view_finance(
    state: &FinanceState,
    today: NaiveDate,
    size: Size,
    theme: EstudyTheme,
) -> Element<'_, FinanceMessage> {
    let area = Space {
        width: size.width - SPACE_4 * 2.0 - SPACE_3,
        height: size.height,
        today,
    };
    let body = match state.tab {
        FinanceTab::Month if state.book.is_empty() => {
            thin_scroll(view_first_steps(state, area, theme), theme)
        }
        FinanceTab::Month => view_month(state, area, theme),
        FinanceTab::Ledger => view_ledger(state, area, theme),
        FinanceTab::Plan => view_plan(state, area, theme),
    };
    page_frame(header(state, area, theme), body)
}

fn header(state: &FinanceState, area: Space, theme: EstudyTheme) -> View<'_> {
    let mut top = page_title(Icon::Wallet, CategoryColor::Slate, "Finanças", theme)
        .push(eye(state.hidden, theme))
        .push(segmented_switch(
            &TABS,
            state.tab,
            FinanceMessage::SetTab,
            theme,
        ));
    if state.tab != FinanceTab::Plan {
        top = top.push(month_switch(state, area.today, theme));
    }
    top = top.push(space().width(Length::Fill));
    let entry = row![
        entry_field(
            "Mercado 84,90 ontem",
            &state.typed,
            area.width,
            FinanceMessage::Typed,
            FinanceMessage::Add,
            theme,
        ),
        way_button(false, theme),
        way_button(true, theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let mut lines = if area.width >= ONE_LINE_FROM {
        column![top.push(entry)]
    } else {
        column![top, entry]
    }
    .spacing(SPACE_2);
    if state.not_understood {
        let said = "Escreva o nome e o valor, como “Mercado 84,90”.";
        let said = shaped_text(said, theme.fs(FONT_SIZE_SM), FONT_SANS_MEDIUM, theme.danger);
        lines = lines.push(container(said).align_right(Length::Fill));
    }
    lines.into()
}

/// `Saiu` em vermelho e `Entrou` em verde, do mesmo tamanho.
fn way_button<'a>(income: bool, theme: EstudyTheme) -> View<'a> {
    let (icon, name, color) = if income {
        (Icon::ArrowDown, "Entrou", CategoryColor::Sage)
    } else {
        (Icon::ArrowUp, "Saiu", CategoryColor::Coral)
    };
    let (ink, size) = (way_ink(income, theme), theme.fs(FONT_SIZE_BASE));
    let face = row![
        icon_svg(icon, 16.0, ink),
        shaped_text(name, size, FONT_SANS_SEMIBOLD, ink),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    button(face)
        .on_press(FinanceMessage::New(income))
        .padding([SPACE_2, SPACE_4])
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(color.chip(theme).into()),
                border: Border {
                    color: if hovered { ink } else { color.chip(theme) },
                    width: 1.5,
                    radius: RADIUS_PILL.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// Esconde na hora; mostrar pode pedir a senha do app.
fn eye<'a>(hidden: bool, theme: EstudyTheme) -> View<'a> {
    let (icon, name) = if hidden {
        (Icon::EyeOff, "Mostrar valores")
    } else {
        (Icon::Eye, "Esconder valores")
    };
    let face = button(container(icon_svg(icon, 17.0, theme.accent)).center(Length::Fill))
        .on_press(FinanceMessage::ToggleValues)
        .padding(0)
        .width(Length::Fixed(EYE))
        .height(Length::Fixed(EYE))
        .style(move |_, status| {
            let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: Some(
                    if hovered {
                        theme.card_hover
                    } else {
                        theme.surface_soft
                    }
                    .into(),
                ),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
                ..button::Style::default()
            }
        });
    name_tip(face, name, tooltip::Position::Bottom, theme)
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn month_switch<'a>(state: &FinanceState, today: NaiveDate, theme: EstudyTheme) -> View<'a> {
    let month = state.month(today);
    let mut name = capitalized(month_name_pt(month.month()));
    if month.year() != today.year() {
        name = format!("{name} de {}", month.year());
    }
    let mut line = row![
        icon_button(Icon::ChevronLeft, FinanceMessage::StepMonth(-1), theme),
        plain(name, theme),
    ]
    .align_y(Alignment::Center);
    if state.months_back > 0 {
        line = line.push(icon_button(
            Icon::ChevronRight,
            FinanceMessage::StepMonth(1),
            theme,
        ));
    }
    line.into()
}
