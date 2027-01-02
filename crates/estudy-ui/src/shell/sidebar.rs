//! Barra lateral sobreposta (`216px <-> 58px`) com badges fornecidos pelos módulos donos.

use crate::shared::hover::name_tip;
use estudy_domain::FocusPhase;
use estudy_ui_kit::widgets::{icon_svg, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS,
    Icon, RADIUS_CARD, RADIUS_CONTROL, RADIUS_PILL, SIDEBAR_COMPACT_WIDTH, SIDEBAR_WIDTH, SPACE_2,
    SPACE_3, ThemeMode, view_pet_sample,
};
use iced::widget::{
    button, column, container, mouse_area, opaque, row, scrollable, stack, text, tooltip,
};
use iced::{Alignment, Border, Element, Length, Padding};

use crate::app::AppMessage;
use crate::command_palette::{AppRoute, PaletteMessage};

/// Badges fornecidos pelos módulos donos para exibição na barra lateral.
pub(crate) struct SidebarBadges {
    pub(crate) tasks: Option<String>,
    pub(crate) habits: Option<String>,
    pub(crate) studies: Option<String>,
    pub(crate) bookshelf: Option<String>,
}

/// Dados somente leitura de navegação da barra lateral.
pub(crate) struct SidebarProps {
    pub(crate) active_route: AppRoute,
    pub(crate) routes: &'static [AppRoute],
    pub(crate) badges: SidebarBadges,
    pub(crate) focus_active: bool,
    pub(crate) focus: SidebarFocus,
}

/// Resumo do relógio para o cartão da barra aberta.
pub(crate) struct SidebarFocus {
    pub(crate) remaining_seconds: u32,
    pub(crate) phase: FocusPhase,
}

impl SidebarProps {
    fn badge_for(&self, route: AppRoute) -> Option<&str> {
        match route {
            AppRoute::Projects => self.badges.tasks.as_deref(),
            AppRoute::Habits => self.badges.habits.as_deref(),
            AppRoute::Studies => self.badges.studies.as_deref(),
            AppRoute::Bookshelf => self.badges.bookshelf.as_deref(),
            _ => None,
        }
    }
}

/// Grupos da barra, na ordem em que aparecem.
const GROUPS: [(&str, &[AppRoute]); 3] = [
    ("Hoje", &[AppRoute::Home, AppRoute::Projects]),
    ("Estudar", &[AppRoute::Studies, AppRoute::Bookshelf]),
    (
        "Cuidar",
        &[
            AppRoute::GardenAndPets,
            AppRoute::Habits,
            AppRoute::Finance,
            AppRoute::Shop,
        ],
    ),
];
/// Fundo do ícone de cada área.
const TILE: f32 = 30.0;
/// Medidas iguais na barra aberta e na recolhida: o ícone não sai do lugar ao abrir.
const HEADER: f32 = 42.0;
const ITEM: f32 = 40.0;
const GROUP: f32 = 18.0;
const GAP: f32 = 4.0;
/// Recuos que centralizam marca, ícones e lupa no eixo da barra recolhida (29px).
const BRAND_LEFT: f32 = 7.0;
const TILE_LEFT: f32 = 10.0;
const SEARCH_LEFT: f32 = 16.0;

/// Cor de cada área; `Ajustes` fica neutro.
const fn route_category(route: AppRoute) -> Option<CategoryColor> {
    Some(match route {
        AppRoute::Projects => CategoryColor::Terracotta,
        AppRoute::Calendar | AppRoute::Finance | AppRoute::Shop => CategoryColor::Slate,
        AppRoute::Studies | AppRoute::Achievements => CategoryColor::Ochre,
        AppRoute::Bookshelf => CategoryColor::Lavender,
        AppRoute::SecondBrain => CategoryColor::Moss,
        AppRoute::Habits => CategoryColor::Coral,
        AppRoute::Settings => return None,
        _ => CategoryColor::Sage,
    })
}

const fn route_icon(route: AppRoute) -> Icon {
    match route {
        AppRoute::Projects => Icon::CheckSquare,
        AppRoute::Calendar => Icon::Calendar,
        AppRoute::Studies => Icon::GraduationCap,
        AppRoute::Bookshelf => Icon::BookOpen,
        AppRoute::SecondBrain => Icon::Brain,
        AppRoute::Habits => Icon::Flame,
        AppRoute::GardenAndPets => Icon::Sprout,
        AppRoute::Finance => Icon::Wallet,
        AppRoute::Achievements => Icon::User,
        AppRoute::Shop => Icon::ShoppingBag,
        AppRoute::Settings => Icon::Settings,
        _ => Icon::Home,
    }
}

/// Renderiza a barra lateral expandida (`216px`) sobreposta com fechamento ao clicar fora.
pub(crate) fn view_sidebar_overlay<'a>(
    props: &SidebarProps,
    open: f32,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let scrim = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(move |_| container::Style {
                background: Some(theme.scrim(0.08 * open).into()),
                ..container::Style::default()
            }),
    )
    .on_press(AppMessage::ToggleNavSidebar);

    // Só a largura visível muda; o painel é recortado enquanto desliza.
    let width = SIDEBAR_COMPACT_WIDTH + (SIDEBAR_WIDTH - SIDEBAR_COMPACT_WIDTH) * open;
    let panel = opaque(
        container(view_sidebar_panel(props, true, theme))
            .width(Length::Fixed(width))
            .clip(true),
    );

    stack![
        scrim,
        container(panel)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Start),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Renderiza o painel lateral em modo compacto (`58px`) ou expandido (`216px`).
pub(crate) fn view_sidebar_panel<'a>(
    props: &SidebarProps,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let header = view_sidebar_brand_header(expanded, props.focus_active, theme);
    let nav_scroll = view_sidebar_nav_scroll(props, expanded, theme);
    let bottom_controls = view_sidebar_bottom_controls(props, expanded, theme);

    let mut col = column![header]
        .spacing(GAP)
        .width(Length::Fill)
        .height(Length::Fill);
    col = col.push(view_sidebar_quick_actions(expanded, theme));
    col = col.push(nav_scroll);
    if expanded {
        col = col.push(view_sidebar_focus_card(&props.focus, theme));
    }
    col = col.push(bottom_controls);

    let width = if expanded {
        SIDEBAR_WIDTH
    } else {
        SIDEBAR_COMPACT_WIDTH
    };

    container(col)
        .width(Length::Fixed(width))
        .height(Length::Fill)
        .padding(Padding {
            top: SPACE_3,
            right: if expanded { SPACE_2 } else { GAP },
            bottom: SPACE_3,
            left: GAP,
        })
        .style(move |_| {
            if expanded {
                container::Style {
                    background: Some(theme.card.into()),
                    shadow: theme.floating_menu_style().shadow,
                    ..theme.sidebar_style()
                }
            } else {
                container::Style {
                    background: Some(theme.bg.into()),
                    ..container::Style::default()
                }
            }
        })
        .into()
}

fn view_sidebar_quick_actions<'a>(expanded: bool, theme: EstudyTheme) -> Element<'a, AppMessage> {
    sidebar_tool(
        (Icon::Search, "Buscar", "Buscar  ·  Ctrl+K"),
        AppMessage::Palette(PaletteMessage::Toggle),
        expanded,
        theme,
    )
}

/// Ação da barra: só o ícone quando recolhida, ícone e nome quando aberta.
fn sidebar_tool<'a>(
    (icon, label, hint): (Icon, &'static str, &'static str),
    message: AppMessage,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let glyph = icon_svg(icon, 18.0, theme.text_muted);
    let content: Element<'a, AppMessage> = if expanded {
        container(
            row![
                glyph,
                shaped_text(label, theme.fs(FONT_SIZE_SM), FONT_SANS, theme.text_muted),
            ]
            .spacing(14.0)
            .align_y(Alignment::Center),
        )
        .padding(Padding::ZERO.left(SEARCH_LEFT))
        .center_y(Length::Fill)
        .into()
    } else {
        container(glyph)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };
    let face = button(content)
        .on_press(message)
        .width(Length::Fill)
        .height(Length::Fixed(ITEM))
        .padding(0.0)
        .style(move |_, status| theme.subtle_button_style(status));
    if expanded {
        face.into()
    } else {
        rail_tooltip(face, hint, theme)
    }
}

fn view_sidebar_nav_scroll<'a>(
    props: &SidebarProps,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let mut nav_col = column![].spacing(GAP);
    for (title, routes) in GROUPS {
        nav_col = nav_col.push(group_divider(title, expanded, theme));
        for &route in routes.iter().filter(|route| props.routes.contains(route)) {
            nav_col = nav_col.push(sidebar_nav_item(
                props.active_route == route,
                route,
                props.badge_for(route).map(str::to_string),
                expanded,
                theme,
            ));
        }
    }

    scrollable(nav_col.width(Length::Fill))
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .into()
}

/// Nome do grupo, ou um traço curto na barra recolhida, ocupando a mesma altura.
fn group_divider<'a>(
    title: &'static str,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    if expanded {
        return container(shaped_text(
            title,
            theme.fs(FONT_SIZE_XS),
            FONT_SANS_SEMIBOLD,
            theme.text_muted,
        ))
        .padding(Padding::ZERO.left(TILE_LEFT))
        .center_y(Length::Fixed(GROUP))
        .into();
    }
    let dash = container(text("").size(1))
        .width(Length::Fixed(18.0))
        .height(Length::Fixed(2.0))
        .style(move |_| container::Style {
            background: Some(theme.border_subtle.into()),
            ..container::Style::default()
        });
    container(dash)
        .center_x(Length::Fill)
        .center_y(Length::Fixed(GROUP))
        .into()
}

fn view_sidebar_brand_header<'a>(
    expanded: bool,
    focus_active: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    if expanded {
        let lockup = button(
            row![
                brand_square(36.0, theme),
                shaped_text(
                    "eStudy",
                    theme.fs(FONT_SIZE_LG),
                    FONT_SERIF_MEDIUM,
                    theme.text_primary,
                ),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        // A marca fica no mesmo lugar nas duas larguras: abre e fecha, sem trocar de tela.
        .on_press(AppMessage::ToggleNavSidebar)
        .padding(0.0)
        .style(|_, _| button::Style::default());

        let collapse = rail_tooltip(
            button(icon_svg(Icon::ChevronLeft, 16.0, theme.text_muted))
                .on_press(AppMessage::ToggleNavSidebar)
                .padding(SPACE_2)
                .style(move |_, status| theme.subtle_button_style(status)),
            "Recolher  ·  Ctrl+B",
            theme,
        );

        row![
            container(lockup)
                .width(Length::Fill)
                .padding(Padding::ZERO.left(BRAND_LEFT)),
            collapse
        ]
        .align_y(Alignment::Center)
        .height(Length::Fixed(HEADER))
        .into()
    } else {
        let brand_mark = button(brand_square(36.0, theme))
            .on_press(AppMessage::ToggleNavSidebar)
            .padding(0.0)
            .style(|_, _| button::Style::default());

        let mark: Element<'a, AppMessage> = if focus_active {
            stack![
                brand_mark,
                container(
                    container(text("").size(1))
                        .width(Length::Fixed(9.0))
                        .height(Length::Fixed(9.0))
                        .style(move |_| container::Style {
                            background: Some(theme.success.into()),
                            border: Border {
                                color: theme.panel,
                                width: 1.5,
                                radius: RADIUS_PILL.into(),
                            },
                            ..container::Style::default()
                        }),
                )
                .width(Length::Fixed(38.0))
                .height(Length::Fixed(38.0))
                .align_x(Alignment::End)
                .align_y(Alignment::Start),
            ]
            .into()
        } else {
            brand_mark.into()
        };

        container(rail_tooltip(mark, "Expandir menu  ·  Ctrl+B", theme))
            .center_x(Length::Fill)
            .center_y(Length::Fixed(HEADER))
            .into()
    }
}

/// Marca "e" sobre o fundo de destaque.
fn brand_square<'a>(size: f32, theme: EstudyTheme) -> Element<'a, AppMessage> {
    container(
        text("e")
            .size(theme.fs(20.0))
            .font(FONT_SERIF_ITALIC)
            .color(theme.on_accent)
            .shaping(text::Shaping::Advanced),
    )
    .center_x(Length::Fixed(size))
    .center_y(Length::Fixed(size))
    .style(move |_| container::Style {
        background: Some(theme.accent.into()),
        border: Border {
            radius: RADIUS_CONTROL.into(),
            ..Border::default()
        },
        ..container::Style::default()
    })
    .into()
}

/// O pet da pessoa no lugar do ícone: é ele que leva ao Perfil.
fn avatar<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    container(view_pet_sample(theme.companion.look, TILE * 0.86, 1.0))
        .center_x(Length::Fixed(TILE))
        .center_y(Length::Fixed(TILE))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(CategoryColor::Ochre.chip(theme).into()),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

/// Ícone de linha sobre o fundo pastel da área.
fn route_tile<'a>(route: AppRoute, icon_size: f32, theme: EstudyTheme) -> Element<'a, AppMessage> {
    if route == AppRoute::Achievements {
        return avatar(theme);
    }
    let (ink, chip) = route_category(route)
        .map_or((theme.text_muted, theme.surface_soft), |category| {
            (category.solid(theme), category.chip(theme))
        });
    container(icon_svg(route_icon(route), icon_size, ink))
        .center_x(Length::Fixed(TILE))
        .center_y(Length::Fixed(TILE))
        .style(move |_| container::Style {
            background: Some(chip.into()),
            border: Border {
                radius: theme.tile_radius(TILE),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn sidebar_nav_item<'a>(
    is_active: bool,
    route: AppRoute,
    badge: Option<String>,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let font = if is_active {
        FONT_SANS_SEMIBOLD
    } else {
        FONT_SANS_MEDIUM
    };

    let content: Element<'a, AppMessage> = if expanded {
        let mut line = row![
            route_tile(route, 18.0, theme),
            shaped_text(
                route.label(),
                theme.fs(FONT_SIZE_SM),
                font,
                theme.text_primary
            )
            .width(Length::Fill),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);

        if let Some(count_label) = badge {
            line = line.push(shaped_text(
                count_label,
                theme.fs(FONT_SIZE_XS),
                FONT_MONO,
                theme.text_muted,
            ));
        }
        container(line.padding(Padding::ZERO.right(SPACE_2)))
            .center_y(Length::Fill)
            .into()
    } else {
        container(route_tile(route, 18.0, theme))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    };

    let btn: Element<'a, AppMessage> = button(content)
        .on_press(AppMessage::Navigate(route))
        .width(Length::Fill)
        .height(Length::Fixed(ITEM))
        .padding(Padding::ZERO.left(if expanded { TILE_LEFT } else { 0.0 }))
        .style(move |_, status| {
            if is_active {
                button::Style {
                    background: Some(
                        if expanded {
                            theme.surface_soft
                        } else {
                            theme.card
                        }
                        .into(),
                    ),
                    text_color: theme.text_primary,
                    border: Border {
                        color: theme.border_subtle,
                        width: 1.0,
                        radius: RADIUS_CONTROL.into(),
                    },
                    shadow: iced::Shadow::default(),
                    snap: true,
                }
            } else {
                theme.subtle_button_style(status)
            }
        })
        .into();

    if expanded {
        return btn;
    }
    wrap_compact_sidebar_item(btn, is_active, route, theme)
}

fn wrap_compact_sidebar_item<'a>(
    btn: Element<'a, AppMessage>,
    is_active: bool,
    route: AppRoute,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let wrapped: Element<'a, AppMessage> = if is_active {
        stack![
            btn,
            container(
                container(text("").size(1))
                    .width(Length::Fixed(3.0))
                    .height(Length::Fixed(20.0))
                    .style(move |_| container::Style {
                        background: Some(theme.accent.into()),
                        border: Border {
                            radius: RADIUS_PILL.into(),
                            ..Border::default()
                        },
                        ..container::Style::default()
                    }),
            )
            .height(Length::Fixed(ITEM))
            .center_y(Length::Fixed(ITEM))
            .align_x(Alignment::Start),
        ]
        .into()
    } else {
        btn
    };

    rail_tooltip(wrapped, sidebar_route_tooltip(route), theme)
}

fn rail_tooltip<'a>(
    target: impl Into<Element<'a, AppMessage>>,
    label: &'static str,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    name_tip(target, label, tooltip::Position::Right, theme)
}

const fn sidebar_route_tooltip(route: AppRoute) -> &'static str {
    match route {
        AppRoute::Home => "Início  ·  Ctrl+1",
        AppRoute::Projects => "Tarefas  ·  Ctrl+2",
        AppRoute::Habits => "Hábitos  ·  Ctrl+3",
        AppRoute::SecondBrain => "Segundo Cérebro  ·  Ctrl+4",
        AppRoute::Calendar => "Mês  ·  Ctrl+5",
        AppRoute::Studies => "Estudos  ·  Ctrl+6",
        AppRoute::Bookshelf => "Estante  ·  Ctrl+7",
        AppRoute::GardenAndPets => "Jardim  ·  Ctrl+8",
        AppRoute::Achievements => "Perfil  ·  Ctrl+9",
        AppRoute::Shop => "Loja  ·  Ctrl+0",
        AppRoute::Settings => "Ajustes",
        _ => route.label(),
    }
}

fn view_sidebar_bottom_controls<'a>(
    props: &SidebarProps,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let panel = sidebar_tool(
        (Icon::Columns3, "Painel", "Painel de foco"),
        AppMessage::ToggleFocusDrawer,
        expanded,
        theme,
    );
    // O ícone e o nome mostram o modo para o qual o clique leva.
    let mode = match theme.mode {
        ThemeMode::Light => (Icon::Moon, "Modo escuro", "Modo escuro  ·  Ctrl+D"),
        ThemeMode::Dark => (Icon::Sun, "Modo claro", "Modo claro  ·  Ctrl+D"),
    };
    let fixed = |route| sidebar_nav_item(props.active_route == route, route, None, expanded, theme);
    column![
        panel,
        sidebar_tool(mode, AppMessage::ToggleThemeMode, expanded, theme),
        fixed(AppRoute::Settings),
        fixed(AppRoute::Achievements),
    ]
    .spacing(GAP)
    .into()
}

/// Relógio à vista em qualquer tela; o clique abre o Foco.
fn view_sidebar_focus_card<'a>(
    focus: &SidebarFocus,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let status = match focus.phase {
        FocusPhase::Idle => "Pronto para focar",
        FocusPhase::Focusing => "Foco em andamento",
        FocusPhase::Paused => "Foco pausado",
        FocusPhase::ShortBreak => "Pausa curta",
        FocusPhase::Completed => "Ciclo concluído",
    };
    let seconds = focus.remaining_seconds;
    let body = row![
        icon_svg(Icon::Sprout, 28.0, theme.landscape().leaf),
        column![
            shaped_text(
                format!("{:02}:{:02}", seconds / 60, seconds % 60),
                theme.title_size(FONT_SIZE_XL),
                theme.title_font(),
                theme.text_primary,
            ),
            shaped_text(status, theme.fs(FONT_SIZE_XS), FONT_SANS, theme.text_muted),
        ],
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center);
    let calm = theme.landscape().sky;
    button(body)
        .on_press(AppMessage::Navigate(AppRoute::Focus))
        .width(Length::Fill)
        .padding(SPACE_3)
        .style(move |_, status| button::Style {
            background: Some(calm.into()),
            border: Border {
                color: theme.accent,
                width: if status == button::Status::Hovered {
                    1.5
                } else {
                    0.0
                },
                radius: RADIUS_CARD.into(),
            },
            ..button::Style::default()
        })
        .into()
}
