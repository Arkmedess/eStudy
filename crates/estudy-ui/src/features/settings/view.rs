//! Renderização da tela de Ajustes (temas WCAG AA, escala de fonte, perfil e atalhos).

use estudy_domain::PomodoroPreset;
use estudy_ui_kit::widgets::{
    card, editorial_page_header, hairline_divider, icon_svg, kbd_hint, section_header,
    segmented_switch, shaped_text, soft_surface,
};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE,
    FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, FontScale, Icon, RADIUS_PILL, SPACE_2, SPACE_3,
    SPACE_4, SPACE_5, SPACE_6, ThemeMode, ThemePreset,
};
use iced::widget::{button, column, container, row, scrollable, text_input};
use iced::{Alignment, Border, Color, Element, Length};

/// Mensagens da tela de Ajustes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsMessage {
    /// Seleciona diretamente um preset oficial de tema.
    SelectThemePreset(ThemePreset),
    /// Alterna entre modo claro e escuro.
    ToggleThemeMode,
    /// Ajusta a escala global de tamanho de fonte.
    SetFontScale(FontScale),
    /// Atualiza o rascunho do nome exibido na saudação.
    DisplayNameChanged(String),
    /// Aplica o novo nome de exibição.
    SaveDisplayName,
    /// Seleciona o bloco Pomodoro padrão.
    SelectDefaultFocusPreset(PomodoroPreset),
}

/// Dados somente leitura necessários para renderizar a tela Ajustes.
pub struct SettingsViewProps<'a> {
    /// Preset de tema atualmente ativo.
    pub active_preset: ThemePreset,
    /// Polaridade visual ativa (`Light` / `Dark`).
    pub active_mode: ThemeMode,
    /// Escala tipográfica ativa.
    pub active_font_scale: FontScale,
    /// Rascunho editável do nome do usuário.
    pub display_name_draft: &'a str,
    /// Preset padrão do Pomodoro ativo.
    pub default_focus_preset: PomodoroPreset,
}

/// Renderiza a tela completa de Ajustes emitindo [`SettingsMessage`] para mapeamento na fronteira.
#[must_use]
pub fn view_settings<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let preset_row = view_theme_presets_row(props.active_preset, props.active_mode, theme);
    let font_scale_row = view_font_scale_row(props.active_font_scale, theme);
    let mode_label = match props.active_mode {
        ThemeMode::Light => "Modo Claro ativo · alternar para Escuro",
        ThemeMode::Dark => "Modo Escuro ativo · alternar para Claro",
    };
    let mode_icon = match props.active_mode {
        ThemeMode::Light => Icon::Moon,
        ThemeMode::Dark => Icon::Sun,
    };

    let header = editorial_page_header(
        "ESTUDY  /  AJUSTES",
        "Ajustes",
        "Aparência, leitura, perfil e atalhos",
        None,
        theme,
    );

    let appearance_card = card(
        column![
            section_header(Icon::Palette, "Temas WCAG AA & Tipografia", theme),
            preset_row,
            hairline_divider(theme),
            font_scale_row,
            hairline_divider(theme),
            button(
                row![
                    icon_svg(mode_icon, 16.0, theme.text_primary),
                    shaped_text(
                        mode_label,
                        theme.fs(FONT_SIZE_MD),
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    ),
                ]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
            )
            .on_press(SettingsMessage::ToggleThemeMode)
            .padding([SPACE_2, SPACE_4])
            .style(move |_, status| theme.ghost_button_style(status)),
        ]
        .spacing(SPACE_4),
        theme,
    )
    .width(Length::Fill);

    let content = column![
        header,
        appearance_card,
        view_settings_profile_card(props.display_name_draft, props.default_focus_preset, theme),
        view_settings_shortcuts_card(theme),
    ]
    .spacing(SPACE_4)
    .max_width(980.0)
    .width(Length::Fill);

    scrollable(
        container(content)
            .padding([SPACE_5, SPACE_6])
            .center_x(Length::Fill)
            .width(Length::Fill),
    )
    .direction(scrollable::Direction::Vertical(
        scrollable::Scrollbar::new().width(5).scroller_width(5),
    ))
    .style(move |_, status| theme.subtle_scrollbar_style(status))
    .height(Length::Fill)
    .into()
}

fn view_theme_presets_row<'a>(
    active_preset: ThemePreset,
    active_mode: ThemeMode,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut preset_row = row![].spacing(SPACE_3).width(Length::Fill);
    for preset in ThemePreset::ALL {
        let active = active_preset == preset;
        let p_theme = EstudyTheme::resolve(preset, active_mode);
        let swatches = row![
            swatch_chip(p_theme.bg, theme.border_subtle),
            swatch_chip(p_theme.panel, theme.border_subtle),
            swatch_chip(p_theme.card, theme.border_subtle),
            swatch_chip(p_theme.accent, theme.border_subtle),
        ]
        .spacing(4.0)
        .align_y(Alignment::Center);

        preset_row = preset_row.push(
            button(
                column![
                    swatches,
                    shaped_text(
                        preset.label(),
                        theme.fs(FONT_SIZE_MD),
                        FONT_SANS_SEMIBOLD,
                        if active {
                            theme.on_accent
                        } else {
                            theme.text_primary
                        },
                    ),
                    shaped_text(
                        if active { "Ativo" } else { "Aplicar" },
                        theme.fs(FONT_SIZE_XS),
                        FONT_SANS,
                        if active {
                            theme.on_accent
                        } else {
                            theme.text_muted
                        },
                    ),
                ]
                .spacing(6.0),
            )
            .on_press(SettingsMessage::SelectThemePreset(preset))
            .width(Length::Fixed(164.0))
            .padding([SPACE_3, SPACE_4])
            .style(move |_, status| {
                if active {
                    theme.primary_button_style(status)
                } else {
                    theme.ghost_button_style(status)
                }
            }),
        );
    }
    preset_row.wrap().vertical_spacing(SPACE_3).into()
}

fn view_font_scale_row<'a>(
    active_scale: FontScale,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut choices = row![].spacing(SPACE_2).width(Length::Fill);
    for scale in FontScale::ALL {
        let active = active_scale == scale;
        choices = choices.push(
            button(
                container(
                    column![
                        shaped_text(
                            scale.label(),
                            theme.fs(FONT_SIZE_BASE),
                            FONT_SANS_SEMIBOLD,
                            if active {
                                theme.on_accent
                            } else {
                                theme.text_primary
                            },
                        ),
                        shaped_text(
                            scale.pct_label(),
                            theme.fs(FONT_SIZE_XS),
                            FONT_MONO,
                            if active {
                                theme.on_accent
                            } else {
                                theme.text_muted
                            },
                        ),
                    ]
                    .spacing(3.0)
                    .align_x(Alignment::Center),
                )
                .width(Length::Fill)
                .center_x(Length::Fill),
            )
            .on_press(SettingsMessage::SetFontScale(scale))
            .width(Length::Fixed(148.0))
            .padding([SPACE_2, SPACE_3])
            .style(move |_, status| {
                if active {
                    theme.primary_button_style(status)
                } else {
                    theme.ghost_button_style(status)
                }
            }),
        );
    }

    let preview = soft_surface(
        row![
            shaped_text(
                "Pré-visualização:",
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_muted,
            ),
            shaped_text(
                "Revisão espaçada e leitura confortável em todos os módulos · 25:00",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .wrap(),
        theme,
    )
    .padding([SPACE_2, SPACE_3])
    .width(Length::Fill);

    column![
        shaped_text(
            "Tamanho das letras e leitura",
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
        choices.wrap().vertical_spacing(SPACE_2),
        preview,
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}

fn view_settings_profile_card(
    display_name_draft: &str,
    default_focus_preset: PomodoroPreset,
    theme: EstudyTheme,
) -> Element<'_, SettingsMessage> {
    const PRESETS: [(PomodoroPreset, &str); 3] = [
        (PomodoroPreset::Classic25_5, "25 / 5 min"),
        (PomodoroPreset::Deep50_10, "50 / 10 min"),
        (PomodoroPreset::Sprint15_3, "15 / 3 min"),
    ];

    let name_row = row![
        text_input("Seu nome na saudação...", display_name_draft)
            .on_input(SettingsMessage::DisplayNameChanged)
            .on_submit(SettingsMessage::SaveDisplayName)
            .padding([SPACE_2, SPACE_3])
            .size(theme.fs(FONT_SIZE_BASE))
            .width(Length::Fixed(260.0))
            .style(move |_, status| theme.soft_input_style(status)),
        button(shaped_text(
            "Salvar nome",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.on_accent,
        ))
        .on_press(SettingsMessage::SaveDisplayName)
        .padding([SPACE_2, SPACE_4])
        .style(move |_, status| theme.primary_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    let preset_switch = segmented_switch(
        &PRESETS,
        default_focus_preset,
        SettingsMessage::SelectDefaultFocusPreset,
        theme,
    );

    card(
        column![
            section_header(Icon::User, "Perfil & Ritmo de Foco", theme),
            hairline_divider(theme),
            row![
                shaped_text(
                    "Nome de exibição",
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                )
                .width(Length::Fill),
                name_row,
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
            row![
                shaped_text(
                    "Bloco Pomodoro padrão",
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                )
                .width(Length::Fill),
                preset_switch,
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn view_settings_shortcuts_card<'a>(theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    card(
        column![
            section_header(Icon::Command, "Atalhos e Fluxo Rápido", theme),
            hairline_divider(theme),
            shortcut_row(
                "Ctrl+K",
                "Buscar tarefas, notas, hábitos ou executar comandos rápidos",
                theme
            ),
            shortcut_row("Ctrl+B", "Expandir ou recolher a barra lateral", theme),
            shortcut_row(
                "Ctrl+1..5",
                "Saltar entre Início, Tarefas, Hábitos, Segundo cérebro e Agenda",
                theme
            ),
            shortcut_row(
                "Ctrl+N",
                "Abrir modal de nova tarefa em qualquer tela",
                theme
            ),
            shortcut_row(
                "Ctrl+T",
                "Abrir ou fechar a gaveta vertical Timeline Hoje",
                theme
            ),
            shortcut_row(
                "Ctrl+D",
                "Alternar rapidamente entre Modo Claro e Escuro",
                theme
            ),
            shortcut_row(
                "Clique direito",
                "Abrir menu rápido na tarefa (status, prioridade, período, duplicar)",
                theme
            ),
            shortcut_row(
                "Arrastar",
                "Mover tarefas entre Sem dia, dias da semana, períodos e Kanban",
                theme
            ),
            shortcut_row("Esc", "Fechar uma camada aberta por vez", theme),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fill)
    .into()
}

fn swatch_chip<'a>(color: Color, border_color: Color) -> Element<'a, SettingsMessage> {
    container(iced::widget::text("").size(1))
        .width(Length::Fixed(16.0))
        .height(Length::Fixed(16.0))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: RADIUS_PILL.into(),
            },
            ..container::Style::default()
        })
        .into()
}

fn shortcut_row<'a>(
    key_label: &'static str,
    desc: &'static str,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    row![
        kbd_hint(key_label, theme),
        shaped_text(desc, theme.fs(FONT_SIZE_MD), FONT_SANS, theme.text_primary),
    ]
    .spacing(SPACE_3)
    .align_y(Alignment::Center)
    .into()
}
