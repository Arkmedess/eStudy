//! Barra lateral sobreposta (`216px <-> 58px`) com badges fornecidos pelos módulos donos.

use estudy_ui_kit::widgets::{
    hairline_divider, icon_svg, illustrated_svg_themed, kbd_hint, shaped_text, soft_surface,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF_ITALIC, FONT_SERIF_MEDIUM, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, Icon,
    IllustratedIcon, RADIUS_CONTROL, RADIUS_PILL, SIDEBAR_COMPACT_WIDTH, SIDEBAR_WIDTH, SPACE_2,
    SPACE_3, SPACE_4, ThemeMode,
};
use iced::widget::{button, column, container, mouse_area, opaque, row, scrollable, stack, text};
use iced::{Alignment, Border, Color, Element, Length};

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
    pub(crate) theme_mode: ThemeMode,
    pub(crate) mascot_message: String,
    pub(crate) badges: SidebarBadges,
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

/// Renderiza a barra lateral expandida (`216px`) sobreposta com fechamento ao clicar fora.
pub(crate) fn view_sidebar_overlay<'a>(
    props: &SidebarProps,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let scrim = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill)
            .style(|_| container::Style {
                background: Some(Color::from_rgba(0.0, 0.0, 0.0, 0.16).into()),
                ..container::Style::default()
            }),
    )
    .on_press(AppMessage::ToggleNavSidebar);

    let panel = opaque(view_sidebar_panel(props, true, theme));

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
    let header = view_sidebar_brand_header(expanded, theme);
    let nav_scroll = view_sidebar_nav_scroll(props, expanded, theme);
    let bottom_controls = view_sidebar_bottom_controls(props, expanded, theme);

    let mut col = column![header]
        .spacing(SPACE_2)
        .width(Length::Fill)
        .height(Length::Fill);
    if expanded {
        let (search_btn, radial_btn) = view_sidebar_quick_actions(true, theme);
        col = col
            .push(search_btn)
            .push(radial_btn)
            .push(hairline_divider(theme));
    }
    col = col.push(nav_scroll);
    if expanded {
        let mascot_footer = view_sidebar_mascot_footer(props.mascot_message.clone(), true, theme);
        col = col.push(mascot_footer);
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
        .padding(if expanded {
            [SPACE_4, 12.0]
        } else {
            [SPACE_3, 4.0]
        })
        .style(move |_| {
            if expanded {
                container::Style {
                    shadow: theme.floating_menu_style().shadow,
                    ..theme.sidebar_style()
                }
            } else {
                theme.sidebar_style()
            }
        })
        .into()
}

fn view_sidebar_quick_actions<'a>(
    expanded: bool,
    theme: EstudyTheme,
) -> (Element<'a, AppMessage>, Element<'a, AppMessage>) {
    if expanded {
        let search_btn = button(
            row![
                icon_svg(Icon::Search, 15.0, theme.text_muted),
                shaped_text("Buscar...", FONT_SIZE_SM, FONT_SANS, theme.text_muted)
                    .width(Length::Fill),
                kbd_hint("Ctrl+K", theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .on_press(AppMessage::Palette(PaletteMessage::Toggle))
        .width(Length::Fill)
        .padding([7.0, 10.0])
        .style(move |_, status| theme.ghost_button_style(status))
        .into();

        let radial_btn = button(
            row![
                icon_svg(Icon::LayoutGrid, 15.0, theme.text_muted),
                shaped_text("Arco de módulos", FONT_SIZE_SM, FONT_SANS, theme.text_muted)
                    .width(Length::Fill),
                kbd_hint("Ctrl+M", theme),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .on_press(AppMessage::ToggleRadialLauncher)
        .width(Length::Fill)
        .padding([6.0, 10.0])
        .style(move |_, status| theme.ghost_button_style(status))
        .into();

        return (search_btn, radial_btn);
    }

    let search_btn = button(
        column![
            icon_svg(Icon::Search, 16.0, theme.text_muted),
            shaped_text("Buscar", 9.5, FONT_SANS_MEDIUM, theme.text_muted),
        ]
        .spacing(2.0)
        .align_x(Alignment::Center)
        .width(Length::Fill),
    )
    .on_press(AppMessage::Palette(PaletteMessage::Toggle))
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .padding([3.0, 2.0])
    .style(move |_, status| theme.subtle_button_style(status))
    .into();

    let radial_btn = button(
        column![
            icon_svg(Icon::LayoutGrid, 16.0, theme.text_muted),
            shaped_text("Módulos", 9.5, FONT_SANS_MEDIUM, theme.text_muted),
        ]
        .spacing(2.0)
        .align_x(Alignment::Center)
        .width(Length::Fill),
    )
    .on_press(AppMessage::ToggleRadialLauncher)
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .padding([3.0, 2.0])
    .style(move |_, status| theme.subtle_button_style(status))
    .into();

    (search_btn, radial_btn)
}

fn view_sidebar_nav_scroll<'a>(
    props: &SidebarProps,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let mut nav_col = column![].spacing(if expanded { 4.0 } else { 6.0 });
    if expanded {
        nav_col = nav_col.push(
            container(shaped_text(
                "SEU ESPAÇO",
                10.5,
                FONT_SANS_SEMIBOLD,
                theme.text_muted,
            ))
            .padding([SPACE_2, 10.0]),
        );
    }

    for &route in props.routes {
        let illus = match route {
            AppRoute::Home => IllustratedIcon::Home,
            AppRoute::Projects => IllustratedIcon::Tasks,
            AppRoute::Habits => IllustratedIcon::Habits,
            AppRoute::SecondBrain => IllustratedIcon::SecondBrain,
            AppRoute::Calendar => IllustratedIcon::Calendar,
            AppRoute::Bookshelf => IllustratedIcon::Bookshelf,
            _ => IllustratedIcon::Studies,
        };
        let badge = props.badge_for(route).map(str::to_string);
        nav_col = nav_col.push(sidebar_nav_item(
            props.active_route == route,
            route,
            illus,
            badge,
            expanded,
            theme,
        ));
    }

    scrollable(nav_col.width(Length::Fill))
        .height(Length::Fill)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(4).scroller_width(4),
        ))
        .style(move |_, status| theme.subtle_scrollbar_style(status))
        .into()
}

fn view_sidebar_brand_header<'a>(expanded: bool, theme: EstudyTheme) -> Element<'a, AppMessage> {
    let toggle_btn = button(
        container(icon_svg(Icon::PanelLeft, 16.0, theme.text_muted))
            .center_x(Length::Fixed(32.0))
            .center_y(Length::Fixed(32.0)),
    )
    .on_press(AppMessage::ToggleNavSidebar)
    .width(Length::Fixed(34.0))
    .height(Length::Fixed(34.0))
    .padding(0.0)
    .style(move |_, status| theme.subtle_button_style(status));

    if expanded {
        let lockup = button(
            row![
                text("e")
                    .size(22.0)
                    .font(FONT_SERIF_ITALIC)
                    .color(CategoryColor::Terracotta.solid(theme))
                    .shaping(text::Shaping::Advanced),
                text("Study")
                    .size(22.0)
                    .font(FONT_SERIF_MEDIUM)
                    .color(theme.text_primary)
                    .shaping(text::Shaping::Advanced),
            ]
            .spacing(1.0)
            .align_y(Alignment::End),
        )
        .on_press(AppMessage::Navigate(AppRoute::Home))
        .padding([2.0, 6.0])
        .style(|_, _| button::Style::default());

        row![
            lockup,
            container(toggle_btn)
                .align_x(Alignment::End)
                .width(Length::Fill),
        ]
        .align_y(Alignment::Center)
        .height(Length::Fixed(38.0))
        .into()
    } else {
        let brand_mark = button(
            container(
                text("e")
                    .size(20.0)
                    .font(FONT_SERIF_ITALIC)
                    .color(theme.on_accent)
                    .shaping(text::Shaping::Advanced),
            )
            .width(Length::Fixed(36.0))
            .height(Length::Fixed(36.0))
            .center_x(Length::Fixed(36.0))
            .center_y(Length::Fixed(36.0))
            .style(move |_| container::Style {
                background: Some(theme.accent.into()),
                border: Border {
                    radius: RADIUS_CONTROL.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            }),
        )
        .on_press(AppMessage::ToggleNavSidebar)
        .padding(0.0)
        .style(|_, _| button::Style::default());

        container(brand_mark)
            .center_x(Length::Fill)
            .height(Length::Fixed(42.0))
            .into()
    }
}

fn sidebar_nav_item<'a>(
    is_active: bool,
    route: AppRoute,
    icon: IllustratedIcon,
    badge: Option<String>,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let text_color = if is_active {
        theme.accent
    } else {
        theme.text_muted
    };
    let font = if is_active {
        FONT_SANS_SEMIBOLD
    } else {
        FONT_SANS_MEDIUM
    };

    let content: Element<'a, AppMessage> = if expanded {
        let mut line = row![
            container(text("").size(1))
                .width(Length::Fixed(3.0))
                .height(Length::Fixed(18.0))
                .style(move |_| container::Style {
                    background: is_active.then(|| theme.accent.into()),
                    border: Border {
                        radius: RADIUS_PILL.into(),
                        ..Border::default()
                    },
                    ..container::Style::default()
                }),
            illustrated_svg_themed(icon, 20.0, theme),
            shaped_text(route.label(), FONT_SIZE_MD, font, text_color),
        ]
        .spacing(8.0)
        .align_y(Alignment::Center)
        .width(Length::Fill);

        if let Some(count_label) = badge {
            line = line.push(sidebar_badge_pill(count_label, is_active, theme));
        }
        line.into()
    } else {
        column![
            illustrated_svg_themed(icon, 18.0, theme),
            shaped_text(
                sidebar_compact_label(route),
                9.5,
                if is_active {
                    FONT_SANS_SEMIBOLD
                } else {
                    FONT_SANS_MEDIUM
                },
                text_color,
            ),
        ]
        .spacing(2.0)
        .align_x(Alignment::Center)
        .width(Length::Fill)
        .into()
    };

    button(content)
        .on_press(AppMessage::Navigate(route))
        .width(Length::Fill)
        .height(Length::Fixed(if expanded { 40.0 } else { 44.0 }))
        .padding(if expanded { [6.0, 10.0] } else { [3.0, 2.0] })
        .style(move |_, status| {
            if is_active {
                button::Style {
                    background: Some(theme.card.into()),
                    text_color: theme.text_primary,
                    border: Border {
                        color: theme.border_subtle,
                        width: 1.0,
                        radius: RADIUS_CONTROL.into(),
                    },
                    shadow: theme.card_style().shadow,
                    snap: true,
                }
            } else {
                theme.subtle_button_style(status)
            }
        })
        .into()
}

fn view_sidebar_bottom_controls<'a>(
    props: &SidebarProps,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let mode_icon = match props.theme_mode {
        ThemeMode::Light => Icon::Moon,
        ThemeMode::Dark => Icon::Sun,
    };
    let settings_item = sidebar_nav_item(
        props.active_route == AppRoute::Settings,
        AppRoute::Settings,
        IllustratedIcon::Settings,
        None,
        expanded,
        theme,
    );

    if expanded {
        let mode_btn = button(
            container(icon_svg(mode_icon, 16.0, theme.text_muted))
                .center_x(Length::Fixed(34.0))
                .center_y(Length::Fixed(34.0)),
        )
        .on_press(AppMessage::ToggleThemeMode)
        .width(Length::Fixed(36.0))
        .height(Length::Fixed(38.0))
        .padding(0.0)
        .style(move |_, status| theme.subtle_button_style(status));

        row![container(settings_item).width(Length::Fill), mode_btn]
            .spacing(4.0)
            .align_y(Alignment::Center)
            .into()
    } else {
        let mode_tile = button(
            column![
                icon_svg(mode_icon, 17.0, theme.text_muted),
                shaped_text("Tema", 9.5, FONT_SANS_MEDIUM, theme.text_muted),
            ]
            .spacing(2.0)
            .align_x(Alignment::Center)
            .width(Length::Fill),
        )
        .on_press(AppMessage::ToggleThemeMode)
        .width(Length::Fill)
        .height(Length::Fixed(44.0))
        .padding([3.0, 2.0])
        .style(move |_, status| theme.subtle_button_style(status));

        column![mode_tile, settings_item].spacing(4.0).into()
    }
}

fn view_sidebar_mascot_footer<'a>(
    mascot_message: String,
    expanded: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    if expanded {
        soft_surface(
            row![
                illustrated_svg_themed(IllustratedIcon::MascotMochi, 36.0, theme),
                shaped_text(mascot_message, FONT_SIZE_XS, FONT_SANS, theme.text_muted)
                    .width(Length::Fill),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
            theme,
        )
        .padding(SPACE_2)
        .width(Length::Fill)
        .into()
    } else {
        mouse_area(
            button(
                container(illustrated_svg_themed(
                    IllustratedIcon::MascotMochi,
                    34.0,
                    theme,
                ))
                .center_x(Length::Fill)
                .center_y(Length::Fill),
            )
            .on_press(AppMessage::ToggleMascotBubble)
            .width(Length::Fill)
            .height(Length::Fixed(42.0))
            .padding(0.0)
            .style(move |_, status| theme.subtle_button_style(status)),
        )
        .into()
    }
}

fn sidebar_badge_pill<'a>(
    count_label: String,
    is_active: bool,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    container(
        container(shaped_text(
            count_label,
            theme.fs(FONT_SIZE_XS),
            FONT_MONO,
            if is_active {
                theme.on_accent
            } else {
                theme.text_primary
            },
        ))
        .padding([2.0, 7.0])
        .style(move |_| container::Style {
            background: Some(
                if is_active {
                    CategoryColor::Terracotta.solid(theme)
                } else {
                    theme.surface_soft
                }
                .into(),
            ),
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            ..container::Style::default()
        }),
    )
    .align_x(Alignment::End)
    .width(Length::Fill)
    .into()
}

const fn sidebar_compact_label(route: AppRoute) -> &'static str {
    match route {
        AppRoute::Home => "Início",
        AppRoute::Projects => "Tarefas",
        AppRoute::Habits => "Hábitos",
        AppRoute::SecondBrain => "Cérebro",
        AppRoute::Calendar => "Agenda",
        AppRoute::Studies => "Estudos",
        AppRoute::Bookshelf => "Estante",
        AppRoute::Settings => "Ajustes",
        AppRoute::GardenAndPets => "Jardim",
        AppRoute::Shop => "Loja",
        AppRoute::Finance => "Finanças",
        AppRoute::Focus => "Foco",
    }
}
