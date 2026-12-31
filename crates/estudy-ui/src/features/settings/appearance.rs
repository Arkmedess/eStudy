//! Aba `Aparência`: tema, letra, a Início e a amostra ao lado.

use estudy_ui_kit::widgets::{
    card, icon_svg, progress_track, segmented_switch, shaped_text, soft_pill_chip,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_SM, FONT_SIZE_XS, FontScale, INSET_BLOCK, INSET_CARD,
    INSET_CHIP, Icon, RADIUS_CARD, RADIUS_PANEL, SPACE_1, SPACE_2, SPACE_3, SPACE_5, ThemeMode,
    ThemePreset,
};
use iced::widget::{Space, button, column, container, row, tooltip};
use iced::{Alignment, Border, Element, Length};

use super::parts::{block, muted, option, rows, setting, switch};
use super::state::{ModeChoice, SettingsMessage, StartIn};
use super::view::{SettingsViewProps, WallOption};
use crate::shared::cards::{badge, filled};
use crate::shared::hover::icon_tile;
use crate::shared::theme_thumb::{Drawing, thumb};

const START: [(StartIn, &str); 2] = [
    (StartIn::Home, "Início"),
    (StartIn::LastScreen, "Última tela"),
];
/// Altura das outras duas faixas da aba, para a última completar a tela.
const ABOVE_HOME: f32 = 500.0;
const WALLS_PER_ROW: usize = 4;
/// Com mais fundos que isto, eles encolhem e o nome só aparece com o ponteiro em cima.
const NAMED_WALLS: usize = 10;
const SMALL_WALLS_PER_ROW: usize = 5;
/// Com mais temas que isto, eles se dividem em duas linhas.
const THEMES_PER_ROW: usize = 7;
const CLOCKS_PER_ROW: usize = 3;
/// Com mais relógios que isto, eles encolhem e o nome só aparece com o ponteiro em cima.
const NAMED_CLOCKS: usize = 9;
const SMALL_CLOCKS_PER_ROW: usize = 5;

pub(super) fn view<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let sample = if props.area.width >= 1600.0 {
        440.0
    } else {
        330.0
    };
    let left = if props.wide() {
        props.area.width - sample - 60.0
    } else {
        props.area.width - 44.0
    };
    #[allow(clippy::cast_precision_loss)]
    let shown = themes_per_row(props.themes.len()) as f32;
    let tallest = if props.themes.len() > THEMES_PER_ROW {
        72.0
    } else {
        150.0
    };
    let thumb_height =
        ((left - SPACE_5 * 2.0 - SPACE_3 * (shown - 1.0)) / shown * 0.54).clamp(56.0, tallest);
    let home_height =
        ((props.body_height() - ABOVE_HOME - thumb_height - 34.0) / 2.0).clamp(44.0, 96.0);
    let bottom: Element<'a, SettingsMessage> = if left >= 700.0 {
        row![
            home_card(props, home_height, theme),
            behavior_card(props, theme).height(Length::Fill),
        ]
        .spacing(SPACE_3)
        // Um filho `Fill` faria a linha pedir altura infinita à rolagem.
        .height(Length::Shrink)
        .into()
    } else {
        column![
            home_card(props, home_height, theme),
            behavior_card(props, theme)
        ]
        .spacing(SPACE_3)
        .into()
    };
    let choices = column![
        theme_card(props, thumb_height, theme),
        letter_card(props.font, theme),
        bottom,
    ]
    .spacing(SPACE_3)
    .width(Length::Fill);
    if !props.wide() {
        return choices.into();
    }
    row![
        choices,
        column![sample_card(props, theme), clock_card(props, theme)]
            .spacing(SPACE_3)
            .width(Length::Fixed(sample)),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Quantos temas cabem em cada linha.
fn themes_per_row(count: usize) -> usize {
    if count > THEMES_PER_ROW {
        count.div_ceil(2)
    } else {
        count.max(1)
    }
}

fn theme_card<'a>(
    props: &SettingsViewProps<'a>,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let modes = segmented_switch(
        &ModeChoice::ALL,
        props.state.mode,
        SettingsMessage::SetMode,
        theme,
    );
    let per_row = themes_per_row(props.themes.len());
    let mut lines = column![].spacing(SPACE_2);
    for presets in props.themes.chunks(per_row) {
        lines = lines.push(theme_line(presets, per_row, height, theme));
    }
    block(
        (Icon::Palette, CategoryColor::Coral, "Tema"),
        Some(modes),
        lines,
        theme,
    )
    .into()
}

fn theme_line<'a>(
    presets: &[ThemePreset],
    per_row: usize,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut line = row![].spacing(SPACE_3);
    for &preset in presets {
        let look = EstudyTheme::resolve(preset, theme.mode);
        let content = column![
            thumb(Drawing::Window, height, look),
            container(shaped_text(
                preset.label(),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ))
            .padding([0.0, SPACE_1]),
        ]
        .spacing(SPACE_2);
        line = line.push(option(
            content,
            theme.preset == preset,
            false,
            SettingsMessage::SelectThemePreset(preset),
            theme,
        ));
    }
    for _ in presets.len()..per_row {
        line = line.push(Space::new().width(Length::Fill));
    }
    line.into()
}

fn letter_card<'a>(active: FontScale, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let mut line = row![].spacing(SPACE_3);
    for scale in FontScale::ALL {
        let content = container(
            row![
                // A amostra tem o tamanho da própria opção, não o da letra atual.
                shaped_text(
                    "Aa",
                    EstudyTheme::resolve_with_scale(theme.preset, theme.mode, scale)
                        .fs(FONT_SIZE_2XL),
                    FONT_SERIF_MEDIUM,
                    theme.text_primary,
                ),
                shaped_text(
                    scale.label(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .center_y(Length::Fixed(36.0))
        .padding([0.0, SPACE_1]);
        line = line.push(option(
            content,
            scale == active,
            true,
            SettingsMessage::SetFontScale(scale),
            theme,
        ));
    }
    block(
        (Icon::Pencil, CategoryColor::Slate, "Tamanho da letra"),
        None,
        line,
        theme,
    )
    .into()
}

fn home_card<'a>(
    props: &SettingsViewProps<'a>,
    height: f32,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut scenes = column![].spacing(SPACE_2);
    let named = props.wallpapers.len() <= NAMED_WALLS;
    let per_row = if named {
        WALLS_PER_ROW
    } else {
        SMALL_WALLS_PER_ROW
    };
    for (line, walls) in props.wallpapers.chunks(per_row).enumerate() {
        let mut cells = row![].spacing(SPACE_2);
        for (index, wall) in walls.iter().enumerate() {
            let WallOption { label, active, art } = *wall;
            let message = SettingsMessage::PickWallpaper(line * per_row + index);
            let drawing = thumb(Drawing::Wall(art), height, theme);
            cells = cells.push(if named {
                captioned(drawing, label, active, message, theme)
            } else {
                named_on_hover(option(drawing, active, false, message, theme), label, theme)
            });
        }
        for _ in walls.len()..per_row {
            cells = cells.push(Space::new().width(Length::Fill));
        }
        scenes = scenes.push(cells);
    }
    let mut chips = row![].spacing(SPACE_1);
    for (index, &(label, shown)) in props.blocks.iter().enumerate() {
        chips = chips.push(soft_pill_chip(
            label,
            shown,
            theme.fs(FONT_SIZE_XS),
            [SPACE_1, INSET_CHIP[0]],
            SettingsMessage::ToggleHomeBlock(index),
            theme,
        ));
    }
    block(
        (Icon::Home, CategoryColor::Sage, "Início"),
        None,
        column![
            scenes,
            muted("O que aparece", theme),
            chips.wrap().vertical_spacing(SPACE_1),
            muted("Ordem das colunas", theme),
            column_order(props.columns, theme),
        ]
        .spacing(SPACE_2),
        theme,
    )
    .into()
}

/// As colunas da Início lado a lado, cada uma com as setas que a mudam de lugar.
fn column_order<'a>(
    columns: [&'static str; 3],
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut line = row![].spacing(SPACE_2);
    for (index, label) in columns.into_iter().enumerate() {
        let arrow = |icon, step, open: bool| {
            let ink = if open {
                theme.text_primary
            } else {
                theme.surface_soft
            };
            button(icon_svg(icon, 14.0, ink))
                .on_press_maybe(open.then_some(SettingsMessage::MoveHomeColumn(index, step)))
                .padding(SPACE_1)
                .style(move |_, status| theme.subtle_button_style(status))
        };
        let name = shaped_text(
            label,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        );
        let cell = row![
            arrow(Icon::ChevronLeft, -1, index > 0),
            container(name).center_x(Length::Fill),
            arrow(Icon::ChevronRight, 1, index + 1 < columns.len()),
        ]
        .align_y(Alignment::Center);
        line = line.push(
            container(cell)
                .padding(SPACE_1)
                .width(Length::Fill)
                .style(move |_| filled(theme.surface_soft, RADIUS_PANEL)),
        );
    }
    line.into()
}

/// Desenho com o nome embaixo.
fn captioned<'a>(
    drawing: Element<'a, SettingsMessage>,
    label: &'static str,
    active: bool,
    message: SettingsMessage,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let name = shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_MEDIUM,
        theme.text_primary,
    );
    let content = column![drawing, container(name).padding([0.0, SPACE_1])].spacing(SPACE_1);
    option(content, active, false, message, theme)
}

/// Opção sem espaço para o nome, que aparece com o ponteiro em cima.
fn named_on_hover<'a>(
    choice: Element<'a, SettingsMessage>,
    label: &'static str,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let name = shaped_text(
        label,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_MEDIUM,
        theme.text_primary,
    );
    let name = container(name)
        .padding([SPACE_1, SPACE_2])
        .style(move |_| filled(theme.surface_soft, RADIUS_PANEL));
    tooltip(choice, name, tooltip::Position::Top).into()
}

/// Mostrador do foco: o do tema ou um fixo.
fn clock_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut faces = vec![(None, theme.preset.clock(), "Do tema")];
    let options = props.clocks.iter();
    faces.extend(options.map(|face| (Some(*face), *face, face.label())));
    let mut grid = column![].spacing(SPACE_2);
    let named = faces.len() <= NAMED_CLOCKS;
    let per_row = if named {
        CLOCKS_PER_ROW
    } else {
        SMALL_CLOCKS_PER_ROW
    };
    for line in faces.chunks(per_row) {
        let mut cells = row![].spacing(SPACE_2);
        for &(choice, face, label) in line {
            let active = props.clock == choice;
            let message = SettingsMessage::SetClock(choice);
            cells = cells.push(if named {
                let drawing = thumb(Drawing::Clock(face), 52.0, theme);
                captioned(drawing, label, active, message, theme)
            } else {
                let drawing = thumb(Drawing::Clock(face), 40.0, theme);
                named_on_hover(option(drawing, active, false, message, theme), label, theme)
            });
        }
        for _ in line.len()..per_row {
            cells = cells.push(Space::new().width(Length::Fill));
        }
        grid = grid.push(cells);
    }
    block(
        (Icon::Timer, CategoryColor::Terracotta, "Relógio do foco"),
        None,
        grid,
        theme,
    )
    .into()
}

fn behavior_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> container::Container<'a, SettingsMessage> {
    let state = props.state;
    let list = rows(
        vec![
            setting(
                "Animações",
                Some("Troca de telas e paisagem".to_string()),
                switch(state.animations, SettingsMessage::SetAnimations, theme),
                theme,
            ),
            setting(
                "Textura do fundo",
                Some("O enfeite do tema atrás dos cartões".to_string()),
                switch(state.texture, SettingsMessage::SetTexture, theme),
                theme,
            ),
            setting(
                "Capas dos livros",
                Some("Busca na Open Library pelo título e autor".to_string()),
                switch(state.book_covers, SettingsMessage::SetBookCovers, theme),
                theme,
            ),
            setting(
                "Moedas e Loja",
                Some("Esconder não apaga o saldo".to_string()),
                switch(
                    !props.shop_hidden,
                    |on| SettingsMessage::SetShopHidden(!on),
                    theme,
                ),
                theme,
            ),
            setting(
                "Ao abrir o app",
                None,
                segmented_switch(&START, state.start_in, SettingsMessage::SetStartIn, theme),
                theme,
            ),
        ],
        theme,
    );
    block(
        (Icon::Layers, CategoryColor::Lavender, "Comportamento"),
        None,
        list,
        theme,
    )
}

/// Pedaço do app com dados da pessoa, para ler o tema e a letra em uso.
fn sample_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut body = column![
        shaped_text(
            props.preview.greeting.clone(),
            theme.title_size(FONT_SIZE_2XL),
            theme.title_font(),
            theme.text_primary,
        ),
        mini(sample_tasks(&props.preview.tasks, theme), theme),
    ]
    .spacing(SPACE_2);
    if let Some(book) = &props.preview.book {
        body = body.push(mini(sample_book(book, theme), theme));
    }
    let mut tags = row![].spacing(SPACE_1);
    for (label, category) in [
        ("Feito", CategoryColor::Sage),
        ("Hoje", CategoryColor::Ochre),
        ("Estudos", CategoryColor::Slate),
        ("Atrasada", CategoryColor::Coral),
    ] {
        tags = tags.push(badge(
            label.to_string(),
            category.solid(theme),
            category.chip(theme),
            theme,
        ));
    }
    body = body.push(mini(tags.wrap().vertical_spacing(SPACE_1), theme));
    let mode = match (props.state.mode, theme.mode) {
        (ModeChoice::Auto, ThemeMode::Light) => "claro até as 18h",
        (ModeChoice::Auto, ThemeMode::Dark) => "escuro até as 6h",
        (_, ThemeMode::Light) => "claro",
        (_, ThemeMode::Dark) => "escuro",
    };
    card(
        column![
            row![strong("Como fica".to_string(), theme), muted(mode, theme)]
                .align_y(Alignment::Center),
            container(body)
                .padding(INSET_BLOCK)
                .width(Length::Fill)
                .style(move |_| filled(theme.bg, RADIUS_CARD)),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .padding(INSET_BLOCK)
    .width(Length::Fill)
    .into()
}

/// Cartão pequeno dentro da amostra.
fn mini<'a>(
    content: impl Into<Element<'a, SettingsMessage>>,
    theme: EstudyTheme,
) -> container::Container<'a, SettingsMessage> {
    container(content)
        .padding(INSET_CARD)
        .width(Length::Fill)
        .style(move |_| filled(theme.card, RADIUS_PANEL))
}

fn strong<'a>(content: String, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    shaped_text(
        content,
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )
    .width(Length::Fill)
    .into()
}

fn sample_tasks<'a>(items: &[(String, bool)], theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let mut tasks = column![strong("Tarefas".to_string(), theme)].spacing(SPACE_2);
    for (name, done) in items {
        let color = if *done {
            theme.text_muted
        } else {
            theme.text_primary
        };
        tasks = tasks.push(
            row![
                check_dot(*done, theme),
                shaped_text(
                    name.clone(),
                    theme.fs(FONT_SIZE_SM),
                    FONT_SANS_MEDIUM,
                    color
                )
                .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        );
    }
    tasks.into()
}

fn sample_book<'a>(
    (book, page, percent): &(String, String, u8),
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    column![
        row![
            icon_tile(Icon::BookOpen, CategoryColor::Lavender, 30.0, theme),
            column![strong(book.clone(), theme), muted(page.clone(), theme)].width(Length::Fill),
            shaped_text(
                format!("{percent}%"),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
        progress_track(
            f32::from(*percent) / 100.0,
            CategoryColor::Lavender.solid(theme),
            theme,
        ),
    ]
    .spacing(SPACE_2)
    .into()
}

fn check_dot<'a>(done: bool, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    container(iced::widget::space())
        .width(Length::Fixed(16.0))
        .height(Length::Fixed(16.0))
        .style(move |_| container::Style {
            background: done.then(|| theme.accent.into()),
            border: Border {
                color: if done { theme.accent } else { theme.text_muted },
                width: 1.5,
                radius: 8.0.into(),
            },
            ..container::Style::default()
        })
        .into()
}
