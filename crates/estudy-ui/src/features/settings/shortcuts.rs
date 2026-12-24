//! Aba `Atalhos`: o teclado desenhado e o que cada tecla faz.

use estudy_ui_kit::widgets::{kbd_hint, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_XS, Icon,
    RADIUS_CONTROL, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{column, container, row, space};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted};
use super::state::SettingsMessage;
use super::view::SettingsViewProps;
use crate::shared::cards::filled;

/// Tecla com função: rótulo, o que faz e a cor do grupo.
type Bound = (&'static str, &'static str, CategoryColor);

const BOUND: [Bound; 20] = [
    ("Esc", "Fechar", CategoryColor::Slate),
    ("1", "Início", CategoryColor::Sage),
    ("2", "Tarefas", CategoryColor::Sage),
    ("3", "Hábitos", CategoryColor::Sage),
    ("4", "Soltas", CategoryColor::Sage),
    ("5", "Mês", CategoryColor::Sage),
    ("6", "Estudos", CategoryColor::Sage),
    ("7", "Leitura", CategoryColor::Sage),
    ("8", "Jardim", CategoryColor::Sage),
    ("9", "Conquistas", CategoryColor::Sage),
    ("0", "Loja", CategoryColor::Sage),
    ("T", "Hoje", CategoryColor::Coral),
    ("J", "Foco", CategoryColor::Coral),
    ("K", "Buscar", CategoryColor::Coral),
    ("N", "Tarefa", CategoryColor::Coral),
    ("D", "Tema", CategoryColor::Slate),
    ("L", "Bloquear", CategoryColor::Slate),
    ("B", "Barra", CategoryColor::Slate),
    ("Ctrl", "Segure", CategoryColor::Slate),
    ("Espaço", "Ver a resposta", CategoryColor::Ochre),
];
/// Fileiras e o recuo de cada uma, em centésimos da largura.
const ROWS: [(u16, &[&str]); 5] = [
    (
        0,
        &["Esc", "1", "2", "3", "4", "5", "6", "7", "8", "9", "0"],
    ),
    (3, &["Q", "W", "E", "R", "T", "Y", "U", "I", "O", "P"]),
    (6, &["A", "S", "D", "F", "G", "H", "J", "K", "L"]),
    (10, &["Z", "X", "C", "V", "B", "N", "M"]),
    (14, &["Ctrl", "Alt", "Espaço", "AltGr"]),
];
/// Cartões de baixo e título do teclado.
const AROUND_KEYS: f32 = 250.0;

pub(super) fn view<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let height = ((props.body_height() - AROUND_KEYS) / 5.0 - SPACE_1).clamp(48.0, 92.0);
    let mut keys = column![].spacing(SPACE_1);
    for (inset, labels) in ROWS {
        let mut line = row![].spacing(SPACE_1);
        for &label in labels {
            line = line.push(key(label, height, theme));
        }
        let side = || space().width(Length::FillPortion(inset));
        keys = keys.push(if inset > 0 {
            let center = container(line).width(Length::FillPortion(100 - 2 * inset));
            row![side(), center, side()]
        } else {
            line
        });
    }
    let keyboard = block(
        (Icon::Command, CategoryColor::Slate, "Teclado"),
        Some(muted("Segure Ctrl e a tecla colorida", theme)),
        keys,
        theme,
    );
    let groups = [
        group(
            (Icon::Home, CategoryColor::Sage, "Ir para"),
            [("As dez telas", "Ctrl+1 a 0"), ("Voltar ou fechar", "Esc")],
            theme,
        ),
        group(
            (Icon::CheckSquare, CategoryColor::Coral, "Criar e achar"),
            [("Buscar em tudo", "Ctrl+K"), ("Nova tarefa", "Ctrl+N")],
            theme,
        ),
        group(
            (Icon::GraduationCap, CategoryColor::Ochre, "Na revisão"),
            [("Ver a resposta", "Espaço"), ("Esqueci até fácil", "1 a 4")],
            theme,
        ),
        group(
            (Icon::Layers, CategoryColor::Lavender, "Com o mouse"),
            [
                ("Mudar tarefa de dia", "Arrastar"),
                ("Opções da tarefa", "Botão direito"),
            ],
            theme,
        ),
    ];
    let below: Element<'a, SettingsMessage> = if props.wide() {
        row(groups).spacing(SPACE_3).into()
    } else {
        column(groups).spacing(SPACE_3).into()
    };
    column![keyboard, below].spacing(SPACE_3).into()
}

fn key<'a>(label: &'static str, height: f32, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let bound = BOUND.iter().find(|(name, _, _)| *name == label);
    let (paint, ink) = bound.map_or((theme.surface_soft, theme.text_muted), |(_, _, color)| {
        (color.chip(theme), color.solid(theme))
    });
    let mut face = column![shaped_text(label, theme.fs(FONT_SIZE_XS), FONT_MONO, ink)]
        .align_x(Alignment::Center);
    if let Some((_, action, _)) = bound {
        face = face.push(shaped_text(
            *action,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            ink,
        ));
    }
    let span = if label == "Espaço" { 4 } else { 1 };
    container(face)
        .center_x(Length::FillPortion(span))
        .center_y(Length::Fixed(height))
        .clip(true)
        .style(move |_| filled(paint, RADIUS_CONTROL))
        .into()
}

fn group<'a>(
    heading: (Icon, CategoryColor, &'static str),
    lines: [(&'static str, &'static str); 2],
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut list = column![].spacing(SPACE_2);
    for (action, keys) in lines {
        list = list.push(
            row![
                shaped_text(
                    action,
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                )
                .width(Length::Fill),
                kbd_hint(keys, theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    block(heading, None, list, theme).into()
}
