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
use iced::widget::{Space, button, column, container, row};
use iced::{Alignment, Border, Element, Length};

use super::parts::{block, muted, named_on_hover, option, rows, setting, switch};
use super::state::{ModeChoice, SettingsMessage, StartIn};
use super::view::{SettingsViewProps, WallOption};
use crate::shared::cards::{badge, filled};
use crate::shared::hover::icon_tile;
use crate::shared::theme_thumb::{Drawing, thumb};

const START: [(StartIn, &str); 2] = [
    (StartIn::Home, "Início"),
    (StartIn::LastScreen, "Última tela"),
];
/// Abaixo desta altura as opções encolhem, e o nome só aparece com o ponteiro em cima.
const ROOMY_FROM: f32 = 900.0;
/// A partir desta altura o arranjo compacto ainda mostra o livro da amostra.
const BOOK_FROM: f32 = 740.0;
/// Cartão de comportamento com as explicações.
const HINTED_BEHAVIOR: f32 = 430.0;
/// Título e margens de um cartão.
const CARD_FRAME: f32 = 72.0;
/// Contorno e margens de uma opção, com o espaço até a próxima.
const OPTION_FRAME: f32 = 24.0;
/// Nome embaixo do desenho.
const CAPTION: f32 = 22.0;
/// Menor miniatura que ainda cede lugar ao nome, no arranjo compacto.
const CAPTIONED_WALL: f32 = 76.0;
/// Cartão do tamanho da letra e o espaço até o próximo.
const LETTER_CARD: f32 = 138.0;
/// Cartão da Início sem as miniaturas.
const HOME_REST: f32 = 238.0;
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
const COMPACT_CLOCKS_PER_ROW: usize = 6;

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
    let sizes = Sizes::of(props, left);
    let bottom: Element<'a, SettingsMessage> = if left >= 700.0 {
        let (home, behavior) = if sizes.compact { (3, 2) } else { (1, 1) };
        row![
            home_card(props, sizes, theme).width(Length::FillPortion(home)),
            behavior_card(props, sizes, theme)
                .width(Length::FillPortion(behavior))
                .height(Length::Fill),
        ]
        .spacing(SPACE_3)
        // Um filho `Fill` faria a linha pedir altura infinita à rolagem.
        .height(Length::Shrink)
        .into()
    } else {
        column![
            home_card(props, sizes, theme),
            behavior_card(props, sizes, theme)
        ]
        .spacing(SPACE_3)
        .into()
    };
    let mut choices = column![theme_card(props, sizes, theme)]
        .spacing(SPACE_3)
        .width(Length::Fill);
    if !sizes.compact {
        choices = choices.push(letter_card(props.font, theme));
    }
    let choices = choices.push(bottom);
    if !props.wide() {
        return choices.into();
    }
    row![
        choices,
        column![
            sample_card(props, sizes, theme),
            clock_card(props, sizes, theme)
        ]
        .spacing(SPACE_3)
        .width(Length::Fixed(sample)),
    ]
    .spacing(SPACE_3)
    .into()
}

/// Medidas da aba: dividem a altura da janela para nada precisar rolar.
#[derive(Clone, Copy)]
#[allow(clippy::struct_excessive_bools)]
struct Sizes {
    compact: bool,
    /// Se cabem as explicações do comportamento.
    hints: bool,
    /// Se cabe o livro da amostra.
    book: bool,
    /// Miniatura do tema.
    theme: f32,
    /// Miniatura do fundo.
    wall: f32,
    /// Se cabe o nome embaixo de cada fundo.
    wall_names: bool,
}

impl Sizes {
    #[allow(clippy::cast_precision_loss)]
    fn of(props: &SettingsViewProps<'_>, width: f32) -> Self {
        let body = props.body_height();
        let compact = props.wide() && body < ROOMY_FROM;
        let count = props.themes.len();
        let shown = themes_per_row(count) as f32;
        let lines = count.div_ceil(themes_per_row(count)) as f32;
        let tallest = match (lines > 1.0, compact) {
            (false, false) => 150.0,
            (false, true) => 96.0,
            (true, _) => ((body - 600.0) * 0.2 + 56.0).clamp(50.0, 96.0),
        };
        let theme =
            ((width - SPACE_5 * 2.0 - SPACE_3 * (shown - 1.0)) / shown * 0.54).clamp(50.0, tallest);
        let caption = if compact && lines > 1.0 { 0.0 } else { CAPTION };
        let themes = CARD_FRAME + lines * (theme + caption + OPTION_FRAME);
        let letter = if compact { 0.0 } else { LETTER_CARD };
        let (per_row, named) = walls_per_row(props.wallpapers.len(), compact);
        let rows = props.wallpapers.len().div_ceil(per_row) as f32;
        let share = if compact { 0.6 } else { 0.5 };
        let cell = (width * share - SPACE_5 * 2.0) / per_row as f32 - OPTION_FRAME;
        let left = body - themes - letter - HOME_REST;
        let named = named
            || (props.wallpapers.len() <= 8
                && left / rows - OPTION_FRAME - CAPTION >= CAPTIONED_WALL);
        let name = if named { CAPTION } else { 0.0 };
        let wall = (left / rows - OPTION_FRAME - name).clamp(36.0, (cell * 1.25).clamp(36.0, 96.0));
        let home = HOME_REST + rows * (wall + OPTION_FRAME + name);
        // A Início dá a altura da faixa; o cartão ao lado precisa caber nela.
        let hints = !compact || home >= HINTED_BEHAVIOR;
        Self {
            compact,
            hints,
            book: !compact || body >= BOOK_FROM,
            theme,
            wall,
            wall_names: named,
        }
    }
}

/// Quantos fundos por linha e se o nome cabe embaixo.
const fn walls_per_row(count: usize, compact: bool) -> (usize, bool) {
    if compact {
        // Duas linhas cheias.
        (if count > 8 { count.div_ceil(2) } else { 4 }, false)
    } else if count <= NAMED_WALLS {
        (WALLS_PER_ROW, true)
    } else {
        (SMALL_WALLS_PER_ROW, false)
    }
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
    sizes: Sizes,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let modes = segmented_switch(
        &ModeChoice::ALL,
        props.state.mode,
        SettingsMessage::SetMode,
        theme,
    );
    let per_row = themes_per_row(props.themes.len());
    let named = !(sizes.compact && props.themes.len() > THEMES_PER_ROW);
    let mut lines = column![].spacing(SPACE_2);
    for presets in props.themes.chunks(per_row) {
        lines = lines.push(theme_line(presets, per_row, (sizes.theme, named), theme));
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
    (height, named): (f32, bool),
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut line = row![].spacing(SPACE_3);
    for &preset in presets {
        let look = EstudyTheme::resolve(preset, theme.mode);
        let drawing = thumb(Drawing::Window, height, look);
        let (active, message) = (
            theme.preset == preset,
            SettingsMessage::SelectThemePreset(preset),
        );
        line = line.push(if named {
            captioned(drawing, preset.label(), active, message, theme)
        } else {
            named_on_hover(
                option(drawing, active, false, message, theme),
                preset.label(),
                theme,
            )
        });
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

/// O tamanho da letra em uma linha de `Comportamento`, quando não sobra altura para o cartão.
fn letter_line<'a>(active: FontScale, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let mut line = row![].spacing(SPACE_1);
    for scale in FontScale::ALL {
        let look = EstudyTheme::resolve_with_scale(theme.preset, theme.mode, scale);
        let letter = shaped_text(
            "A",
            look.fs(FONT_SIZE_BASE),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        );
        let choice = option(
            container(letter).center_x(Length::Fill),
            scale == active,
            true,
            SettingsMessage::SetFontScale(scale),
            theme,
        );
        line = line.push(
            container(named_on_hover(choice, scale.label(), theme)).width(Length::Fixed(34.0)),
        );
    }
    line.into()
}

fn home_card<'a>(
    props: &SettingsViewProps<'a>,
    sizes: Sizes,
    theme: EstudyTheme,
) -> container::Container<'a, SettingsMessage> {
    let mut scenes = column![].spacing(SPACE_2);
    let (per_row, _) = walls_per_row(props.wallpapers.len(), sizes.compact);
    for (line, walls) in props.wallpapers.chunks(per_row).enumerate() {
        let mut cells = row![].spacing(SPACE_2);
        for (index, wall) in walls.iter().enumerate() {
            let WallOption { label, active, art } = *wall;
            let message = SettingsMessage::PickWallpaper(line * per_row + index);
            let drawing = thumb(Drawing::Wall(art), sizes.wall, theme);
            cells = cells.push(if sizes.wall_names {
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

/// Mostrador do foco: o do tema ou um fixo.
fn clock_card<'a>(
    props: &SettingsViewProps<'a>,
    sizes: Sizes,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut faces = vec![(None, theme.preset.clock(), "Do tema")];
    let options = props.clocks.iter();
    faces.extend(options.map(|face| (Some(*face), *face, face.label())));
    let mut grid = column![].spacing(SPACE_2);
    let named = !sizes.compact && faces.len() <= NAMED_CLOCKS;
    let (per_row, small) = match (named, sizes.compact) {
        (true, _) => (CLOCKS_PER_ROW, 52.0),
        (false, true) => (COMPACT_CLOCKS_PER_ROW, 32.0),
        (false, false) => (SMALL_CLOCKS_PER_ROW, 40.0),
    };
    for line in faces.chunks(per_row) {
        let mut cells = row![].spacing(SPACE_2);
        for &(choice, face, label) in line {
            let active = props.clock == choice;
            let message = SettingsMessage::SetClock(choice);
            cells = cells.push(if named {
                let drawing = thumb(Drawing::Clock(face), small, theme);
                captioned(drawing, label, active, message, theme)
            } else {
                let drawing = thumb(Drawing::Clock(face), small, theme);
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
    sizes: Sizes,
    theme: EstudyTheme,
) -> container::Container<'a, SettingsMessage> {
    let state = props.state;
    let hint = |text: &str| sizes.hints.then(|| text.to_string());
    let mut list = vec![
        setting(
            "Animações",
            hint("Troca de telas e paisagem"),
            switch(state.animations, SettingsMessage::SetAnimations, theme),
            theme,
        ),
        setting(
            "Textura do fundo",
            hint("O enfeite do tema atrás dos cartões"),
            switch(state.texture, SettingsMessage::SetTexture, theme),
            theme,
        ),
        setting(
            "Capas dos livros",
            hint("Busca na Open Library pelo título e autor"),
            switch(state.book_covers, SettingsMessage::SetBookCovers, theme),
            theme,
        ),
        setting(
            "Moedas e Loja",
            hint("Esconder não apaga o saldo"),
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
    ];
    if sizes.compact {
        let letter = letter_line(props.font, theme);
        list.insert(0, setting("Tamanho da letra", None, letter, theme));
    }
    block(
        (Icon::Layers, CategoryColor::Lavender, "Comportamento"),
        None,
        rows(list, theme),
        theme,
    )
}

/// Pedaço do app com dados da pessoa, para ler o tema e a letra em uso.
fn sample_card<'a>(
    props: &SettingsViewProps<'a>,
    sizes: Sizes,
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
    let book = props.preview.book.as_ref();
    if let Some(book) = book.filter(|_| sizes.book) {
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
