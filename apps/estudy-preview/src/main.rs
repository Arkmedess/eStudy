//! Sandbox isolado de visualização dos componentes do `estudy-ui-kit` e das telas reais de `estudy-ui`.

use std::sync::Arc;

use estudy_domain::SystemClock;
use estudy_ui::{AppMessage, AppRoute, EstudyApp, HomeDashboardData, HomeLoadState};
use estudy_ui_kit::widgets::{
    banner_toast, card, editorial_page_header, empty_placeholder, hairline_divider, icon_svg,
    illustrated_svg, kbd_hint, metric_stat, pill_chip, progress_track, section_header,
    segmented_switch, shaped_text, soft_surface, status_badge, tonal_card,
};
use estudy_ui_kit::{
    BoardFrameStyle, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_MD,
    FONT_SIZE_SM, FONT_SIZE_XL, FONT_SIZE_XS, HeatmapData, HeatmapGrid, Icon, IllustratedIcon,
    SPACE_2, SPACE_3, SPACE_4, SPACE_6, ThemeMode, ThemePreset, embedded_fonts,
};
use iced::widget::{button, canvas, column, container, row, scrollable, text};
use iced::{Alignment, Element, Length};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewFilter {
    All,
    Goals,
    Ideas,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewSurface {
    Screens,
    UiKit,
}

impl PreviewSurface {
    const ALL: [(Self, &str); 2] = [(Self::Screens, "Telas Reais"), (Self::UiKit, "UI Kit")];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PreviewViewport {
    Fluid,
    Desktop1360,
    Compact950,
}

impl PreviewViewport {
    const ALL: [(Self, &str); 3] = [
        (Self::Fluid, "Fluido"),
        (Self::Desktop1360, "1360×840"),
        (Self::Compact950, "950×960"),
    ];
}

#[derive(Debug, Clone)]
enum PreviewMessage {
    SelectSurface(PreviewSurface),
    SelectViewport(PreviewViewport),
    SelectRoute(AppRoute),
    SelectPreset(ThemePreset),
    ToggleMode,
    SelectFrame(BoardFrameStyle),
    SelectFilter(PreviewFilter),
    App(AppMessage),
}

struct PreviewApp {
    surface: PreviewSurface,
    viewport: PreviewViewport,
    preset: ThemePreset,
    mode: ThemeMode,
    frame: BoardFrameStyle,
    filter: PreviewFilter,
    heatmap: HeatmapData,
    real_app: EstudyApp,
}

impl PreviewApp {
    fn boot() -> Self {
        let mut heatmap = HeatmapData::default();
        for (idx, cell) in heatmap.days.iter_mut().enumerate() {
            #[allow(clippy::cast_possible_truncation)]
            {
                *cell = ((idx * 5 + 2) % 11) as u16;
            }
        }
        let real_app = EstudyApp::new(
            Arc::new(SystemClock),
            HomeLoadState::Ready(Box::new(HomeDashboardData::sample_workspace("Preview"))),
        );
        Self {
            surface: PreviewSurface::Screens,
            viewport: PreviewViewport::Fluid,
            preset: ThemePreset::OlivaOrganico,
            mode: ThemeMode::Light,
            frame: BoardFrameStyle::Japandi,
            filter: PreviewFilter::All,
            heatmap,
            real_app,
        }
    }

    fn update(&mut self, message: PreviewMessage) {
        match message {
            PreviewMessage::SelectSurface(surface) => self.surface = surface,
            PreviewMessage::SelectViewport(viewport) => {
                self.viewport = viewport;
                let size = match viewport {
                    PreviewViewport::Fluid | PreviewViewport::Desktop1360 => (1360.0, 840.0),
                    PreviewViewport::Compact950 => (950.0, 960.0),
                };
                self.real_app.window_size = size;
            }
            PreviewMessage::SelectRoute(route) => {
                self.real_app.update(AppMessage::Navigate(route));
            }
            PreviewMessage::SelectPreset(preset) => {
                self.preset = preset;
                self.real_app.update(AppMessage::Settings(
                    estudy_ui::SettingsMessage::SelectThemePreset(preset),
                ));
            }
            PreviewMessage::ToggleMode => {
                self.mode = self.mode.toggle();
                self.real_app.update(AppMessage::ToggleThemeMode);
            }
            PreviewMessage::SelectFrame(frame) => self.frame = frame,
            PreviewMessage::SelectFilter(filter) => self.filter = filter,
            PreviewMessage::App(app_msg) => {
                self.real_app.update(app_msg);
                self.preset = self.real_app.loadout.theme_preset;
                self.mode = self.real_app.loadout.theme_mode;
            }
        }
    }

    fn view_screens_stage(&self, theme: EstudyTheme) -> Element<'_, PreviewMessage> {
        let screen_el = self.real_app.view().map(PreviewMessage::App);
        match self.viewport {
            PreviewViewport::Fluid => container(screen_el)
                .width(Length::Fill)
                .height(Length::Fill)
                .into(),
            PreviewViewport::Desktop1360 => container(
                container(screen_el)
                    .width(Length::Fixed(1360.0))
                    .height(Length::Fixed(840.0))
                    .clip(true)
                    .style(move |_| theme.card_style()),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into(),
            PreviewViewport::Compact950 => container(
                container(screen_el)
                    .width(Length::Fixed(950.0))
                    .height(Length::Fixed(960.0))
                    .clip(true)
                    .style(move |_| theme.card_style()),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into(),
        }
    }

    fn view(&self) -> Element<'_, PreviewMessage> {
        let theme = EstudyTheme::resolve(self.preset, self.mode);
        let top_toolbar = self.view_preview_toolbar(theme);

        if self.surface == PreviewSurface::Screens {
            return column![
                top_toolbar,
                hairline_divider(theme),
                self.view_screens_stage(theme),
            ]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();
        }

        let preset_row = self.view_preset_row(theme);
        let mode_btn = pill_chip(
            self.mode.label(),
            None,
            Some(match self.mode {
                ThemeMode::Light => Icon::Moon,
                ThemeMode::Dark => Icon::Sun,
            }),
            true,
            PreviewMessage::ToggleMode,
            theme,
        );

        let header = editorial_page_header(
            "ESTUDY  /  UI KIT PREVIEW",
            "Design System",
            "Newsreader, DM Sans e ícones ilustrados",
            Some(
                row![
                    status_badge("WCAG 2.2 AA", theme.success, theme),
                    kbd_hint("Ctrl+K", theme),
                    mode_btn,
                ]
                .spacing(SPACE_2)
                .align_y(Alignment::Center)
                .into(),
            ),
            theme,
        );

        let middle_row = row![
            self.view_frames_card(theme).width(Length::FillPortion(1)),
            card(
                column![
                    section_header(Icon::Flame, "Heatmap Anual (365 dias)", theme),
                    hairline_divider(theme),
                    canvas(HeatmapGrid {
                        data: &self.heatmap,
                        theme,
                    })
                    .width(Length::Fill)
                    .height(Length::Fixed(128.0)),
                ]
                .spacing(SPACE_3),
                theme,
            )
            .width(Length::FillPortion(1)),
        ]
        .spacing(SPACE_4)
        .width(Length::Fill);

        let content = container(
            column![
                top_toolbar,
                header,
                preset_row,
                banner_toast(
                    Icon::Info,
                    "Superfícies tonais sem sombras pesadas, cantos concêntricos e grid proporcional.",
                    None,
                    theme,
                ),
                self.view_primitives_showcase(theme),
                view_illustrated_icons_card(theme),
                middle_row,
                view_icons_card(theme),
            ]
            .spacing(SPACE_4)
            .width(Length::Fill),
        )
        .max_width(1360.0)
        .width(Length::Fill)
        .padding(SPACE_6);

        container(scrollable(
            container(content)
                .center_x(Length::Fill)
                .width(Length::Fill),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(theme.bg.into()),
            ..container::Style::default()
        })
        .into()
    }

    fn view_preview_toolbar(&self, theme: EstudyTheme) -> Element<'_, PreviewMessage> {
        const ROUTES: [AppRoute; 8] = [
            AppRoute::Home,
            AppRoute::Studies,
            AppRoute::Projects,
            AppRoute::Calendar,
            AppRoute::SecondBrain,
            AppRoute::Bookshelf,
            AppRoute::Habits,
            AppRoute::Settings,
        ];

        let surface_switch = segmented_switch(
            &PreviewSurface::ALL,
            self.surface,
            PreviewMessage::SelectSurface,
            theme,
        );
        let viewport_switch = segmented_switch(
            &PreviewViewport::ALL,
            self.viewport,
            PreviewMessage::SelectViewport,
            theme,
        );
        let mut route_row = row![].spacing(SPACE_2);
        if self.surface == PreviewSurface::Screens {
            for route in ROUTES {
                route_row = route_row.push(pill_chip(
                    route.label(),
                    None,
                    None,
                    self.real_app.route == route,
                    PreviewMessage::SelectRoute(route),
                    theme,
                ));
            }
        }
        let mode_btn = pill_chip(
            self.mode.label(),
            None,
            Some(match self.mode {
                ThemeMode::Light => Icon::Moon,
                ThemeMode::Dark => Icon::Sun,
            }),
            true,
            PreviewMessage::ToggleMode,
            theme,
        );

        container(
            row![
                surface_switch,
                viewport_switch,
                route_row.wrap().vertical_spacing(4.0),
                container(mode_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .width(Length::Fill),
        )
        .padding([SPACE_2, SPACE_4])
        .width(Length::Fill)
        .style(move |_| theme.panel_style())
        .into()
    }

    fn view_preset_row(&self, theme: EstudyTheme) -> Element<'_, PreviewMessage> {
        let mut preset_row = row![].spacing(SPACE_2);
        for preset in ThemePreset::ALL {
            preset_row = preset_row.push(pill_chip(
                preset.label(),
                None,
                None,
                preset == self.preset,
                PreviewMessage::SelectPreset(preset),
                theme,
            ));
        }
        preset_row.into()
    }

    fn view_primitives_showcase(&self, theme: EstudyTheme) -> Element<'_, PreviewMessage> {
        const FILTERS: [(PreviewFilter, &str); 3] = [
            (PreviewFilter::All, "Todas"),
            (PreviewFilter::Goals, "Metas"),
            (PreviewFilter::Ideas, "Ideias"),
        ];
        let switch = segmented_switch(&FILTERS, self.filter, PreviewMessage::SelectFilter, theme);

        let stats = row![
            metric_stat("Sessões", "18", "nos últimos 7 dias", theme.accent, theme)
                .width(Length::Fill),
            metric_stat("RAM Alvo", "33 MiB", "wgpu nativo", theme.success, theme)
                .width(Length::Fill),
            tonal_card(
                column![
                    text("Foco ativo").size(FONT_SIZE_SM).color(theme.on_accent),
                    text("25:00").size(FONT_SIZE_XL).color(theme.on_accent),
                    text("Bloco pronto")
                        .size(FONT_SIZE_SM)
                        .color(theme.on_accent),
                ]
                .spacing(4.0),
                theme,
            )
            .padding(SPACE_3)
            .width(Length::Fill),
        ]
        .spacing(SPACE_3);

        card(
            column![
                row![
                    section_header(Icon::Layers, "Componentes Base", theme),
                    container(switch)
                        .align_x(Alignment::End)
                        .width(Length::Fill),
                ]
                .align_y(Alignment::Center),
                hairline_divider(theme),
                stats,
                row![
                    text("Meta do ciclo · 68%")
                        .size(FONT_SIZE_BASE)
                        .color(theme.text_muted),
                    progress_track(0.68, theme.accent, theme),
                ]
                .spacing(SPACE_3)
                .align_y(Alignment::Center),
                empty_placeholder(
                    Icon::FolderKanban,
                    "Estado vazio acolhedor",
                    "Orientação clara sem ruído visual excessivo.",
                    Some(
                        button(
                            text("Criar item")
                                .size(FONT_SIZE_BASE)
                                .color(theme.on_accent),
                        )
                        .on_press(PreviewMessage::SelectFilter(PreviewFilter::All))
                        .padding([6.0, 14.0])
                        .style(move |_, status| theme.pill_button_style(true, status))
                        .into(),
                    ),
                    theme,
                ),
            ]
            .spacing(SPACE_3),
            theme,
        )
        .width(Length::Fill)
        .into()
    }

    fn view_frames_card(&self, theme: EstudyTheme) -> iced::widget::Container<'_, PreviewMessage> {
        let mut frame_rows = column![].spacing(SPACE_2);
        for chunk in BoardFrameStyle::ALL.chunks(4) {
            let mut frame_row = row![].spacing(SPACE_2);
            for frame in chunk {
                frame_row = frame_row.push(pill_chip(
                    frame.label(),
                    None,
                    None,
                    *frame == self.frame,
                    PreviewMessage::SelectFrame(*frame),
                    theme,
                ));
            }
            frame_rows = frame_rows.push(frame_row);
        }

        let active_frame = self.frame;
        let preview_frame = container(
            row![
                icon_svg(Icon::Image, 24.0, theme.accent),
                text(format!("Moldura ativa: {}", active_frame.label()))
                    .size(FONT_SIZE_MD)
                    .color(theme.text_primary),
            ]
            .spacing(SPACE_2)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding(SPACE_4)
        .style(move |_| theme.board_frame_style(active_frame));

        card(
            column![
                section_header(Icon::Frame, "Molduras do Quadro", theme),
                hairline_divider(theme),
                frame_rows,
                preview_frame,
            ]
            .spacing(SPACE_3),
            theme,
        )
    }
}

fn view_illustrated_icons_card<'a>(theme: EstudyTheme) -> Element<'a, PreviewMessage> {
    let mut rows = column![].spacing(SPACE_2).width(Length::Fill);
    for chunk in IllustratedIcon::ALL.chunks(6) {
        let mut line = row![].spacing(SPACE_2).width(Length::Fill);
        for icon in chunk {
            line = line.push(
                soft_surface(
                    column![
                        illustrated_svg(*icon, 28.0),
                        shaped_text(
                            icon.name(),
                            FONT_SIZE_XS,
                            FONT_SANS_MEDIUM,
                            theme.text_muted
                        ),
                    ]
                    .spacing(4.0)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                    theme,
                )
                .padding(SPACE_2)
                .width(Length::FillPortion(1)),
            );
        }
        for _ in chunk.len()..6 {
            line = line.push(container(text("")).width(Length::FillPortion(1)));
        }
        rows = rows.push(line);
    }

    card(
        column![
            section_header(
                Icon::Palette,
                "17 Ícones Ilustrados Multi-Cor + Mascote Mochi",
                theme
            ),
            hairline_divider(theme),
            rows,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_icons_card<'a>(theme: EstudyTheme) -> Element<'a, PreviewMessage> {
    let mut icons_grid = column![].spacing(SPACE_2).width(Length::Fill);
    for chunk in Icon::ALL.chunks(9) {
        let mut line = row![].spacing(SPACE_2).width(Length::Fill);
        for icon in chunk {
            line = line.push(
                soft_surface(
                    column![
                        icon_svg(*icon, 20.0, theme.text_primary),
                        text(icon.name()).size(FONT_SIZE_XS).color(theme.text_muted),
                    ]
                    .spacing(4.0)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
                    theme,
                )
                .padding(SPACE_2)
                .width(Length::Fill),
            );
        }
        let remainder = 9_usize.saturating_sub(chunk.len());
        for _ in 0..remainder {
            line = line.push(container(text("")).width(Length::Fill));
        }
        icons_grid = icons_grid.push(line);
    }

    card(
        column![
            section_header(Icon::LayoutGrid, "Catálogo de 89 Ícones SVG", theme),
            hairline_divider(theme),
            icons_grid,
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn main() -> iced::Result {
    if std::env::args_os()
        .skip(1)
        .any(|arg| arg == "--version" || arg == "-V")
    {
        println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    let mut app = iced::application(PreviewApp::boot, PreviewApp::update, PreviewApp::view)
        .title("eStudy UI Kit · Preview")
        .default_font(FONT_SANS)
        .window_size((1240.0, 880.0))
        .centered();

    for font_bytes in embedded_fonts() {
        app = app.font(font_bytes);
    }

    app.run()
}
