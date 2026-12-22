//! Overlays globais, popups rápidos roteados para módulos donos, toast e placeholders de rotas futuras.

use chrono::NaiveDate;
use estudy_ui_kit::widgets::{
    card, category_pill, empty_placeholder, hairline_divider, icon_svg, illustrated_svg_themed,
    modal_surface, section_header, shaped_text,
};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF,
    FONT_SERIF_MEDIUM, FONT_SIZE_2XL, FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS,
    Icon, IllustratedIcon, RADIUS_PILL, SIDEBAR_COMPACT_WIDTH, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use iced::widget::{button, column, container, mouse_area, opaque, row, stack, text};
use iced::{Alignment, Border, Element, Length};

use crate::app::{AppMessage, QuickPopup};
use crate::command_palette::AppRoute;
use crate::features::focus::{FocusPopupEvent, FocusState, view_focus_popup};
use crate::features::habits::{HabitsPopupEvent, HabitsState, view_habits_popup};
use crate::features::home::botanical_stage_for_cycles;
use crate::features::projects::ProjectsState;
use crate::features::second_brain::{SecondBrainState, view_note_editor_modal};

/// Renderiza o balão contextual flutuante do mascote Mochi.
pub(crate) fn view_floating_mascot_bubble<'a>(
    mascot_message: String,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let bubble = container(
        row![
            illustrated_svg_themed(IllustratedIcon::MascotMochi, 28.0, theme),
            shaped_text(
                mascot_message,
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_MEDIUM,
                theme.text_primary,
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .max_width(280.0)
    .padding([SPACE_2, SPACE_3])
    .style(move |_| theme.floating_menu_style());

    let backdrop = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(AppMessage::ToggleMascotBubble);

    stack![
        backdrop,
        container(opaque(bubble))
            .width(Length::Fill)
            .height(Length::Fill)
            .align_y(Alignment::End)
            .padding(iced::Padding {
                top: 0.0,
                right: 0.0,
                bottom: 58.0,
                left: SIDEBAR_COMPACT_WIDTH + 10.0,
            }),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Renderiza o toast transitório com botão opcional `Desfazer`.
pub(crate) fn view_status_toast(
    message: &str,
    can_undo: bool,
    theme: EstudyTheme,
) -> Element<'_, AppMessage> {
    let mut toast_row = row![
        icon_svg(Icon::Info, 15.0, theme.accent),
        shaped_text(
            message,
            theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);

    if can_undo {
        toast_row = toast_row.push(
            button(shaped_text(
                "Desfazer",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .on_press(AppMessage::UndoLastAction)
            .padding([4.0, 10.0])
            .style(move |_, status| theme.ghost_button_style(status)),
        );
    }

    toast_row = toast_row.push(
        button(icon_svg(Icon::X, 14.0, theme.text_muted))
            .on_press(AppMessage::DismissBanner)
            .padding(4.0)
            .style(move |_, status| theme.subtle_button_style(status)),
    );

    let toast = container(toast_row)
        .padding([8.0, 14.0])
        .style(move |_| container::Style {
            background: Some(theme.card.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: RADIUS_PILL.into(),
            },
            shadow: theme.floating_menu_style().shadow,
            snap: true,
            ..container::Style::default()
        });

    container(toast)
        .width(Length::Fill)
        .height(Length::Fill)
        .align_x(Alignment::Start)
        .align_y(Alignment::End)
        .padding(iced::Padding {
            top: 0.0,
            right: SPACE_5,
            bottom: SPACE_4,
            left: SIDEBAR_COMPACT_WIDTH + SPACE_5,
        })
        .into()
}

/// Contexto somente leitura necessário para renderizar um popup rápido.
pub(crate) struct QuickPopupContext<'a> {
    pub(crate) today: NaiveDate,
    pub(crate) projects: &'a ProjectsState,
    pub(crate) habits: &'a HabitsState,
    pub(crate) brain: &'a SecondBrainState,
    pub(crate) focus: &'a FocusState,
    pub(crate) focus_running: bool,
}

/// Despacha popups rápidos para o módulo dono da informação usando `.map(...)`.
pub(crate) fn view_quick_popup<'a>(
    popup: &QuickPopup,
    ctx: &QuickPopupContext<'a>,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    match popup {
        QuickPopup::Note(_) => view_note_editor_modal(ctx.brain, theme, AppMessage::SecondBrain),
        QuickPopup::HabitsQuick => {
            view_habits_popup(ctx.habits, ctx.today, theme).map(|ev| match ev {
                HabitsPopupEvent::Habit(msg) => AppMessage::Habits(msg),
                HabitsPopupEvent::Close => AppMessage::CloseQuickPopup,
            })
        }
        QuickPopup::FocusQuick => {
            view_focus_popup(ctx.focus, ctx.focus_running, theme).map(|ev| match ev {
                FocusPopupEvent::Focus(msg) => AppMessage::Focus(msg),
                FocusPopupEvent::EnterFullscreen => AppMessage::QuickFocusShortcut,
                FocusPopupEvent::Close => AppMessage::CloseQuickPopup,
            })
        }
        QuickPopup::ProjectOverview(project_id) => {
            let title = ctx.projects.project_title(*project_id).unwrap_or("Projeto");
            modal_surface(
                column![
                    shaped_text(
                        title,
                        theme.fs(FONT_SIZE_2XL),
                        FONT_SERIF_MEDIUM,
                        theme.text_primary
                    ),
                    button(shaped_text(
                        "Abrir em Tarefas",
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_SEMIBOLD,
                        theme.on_accent,
                    ))
                    .on_press(AppMessage::Navigate(AppRoute::Projects))
                    .padding([8.0, 16.0])
                    .style(move |_, status| theme.primary_button_style(status)),
                ]
                .spacing(SPACE_3),
                420.0,
                AppMessage::CloseQuickPopup,
                theme,
            )
        }
        QuickPopup::TaskQuick(task_id) => {
            let (title, status_label) = ctx
                .projects
                .task_quick_info(*task_id)
                .unwrap_or(("Tarefa", "Pendente"));
            modal_surface(
                column![
                    category_pill(status_label, CategoryColor::Ochre, theme),
                    shaped_text(
                        title,
                        theme.fs(FONT_SIZE_2XL),
                        FONT_SERIF_MEDIUM,
                        theme.text_primary
                    ),
                    button(shaped_text(
                        "Fechar",
                        theme.fs(FONT_SIZE_BASE),
                        FONT_SANS_MEDIUM,
                        theme.text_primary,
                    ))
                    .on_press(AppMessage::CloseQuickPopup)
                    .padding([8.0, 14.0])
                    .style(move |_, status| theme.ghost_button_style(status)),
                ]
                .spacing(SPACE_3),
                420.0,
                AppMessage::CloseQuickPopup,
                theme,
            )
        }
    }
}

/// Renderiza o popover de notificações e conquistas.
pub(crate) fn view_notifications_popover<'a>(theme: EstudyTheme) -> Element<'a, AppMessage> {
    let close_btn = button(icon_svg(Icon::X, 14.0, theme.text_muted))
        .on_press(AppMessage::CloseOverlays)
        .padding(4.0)
        .style(move |_, status| theme.subtle_button_style(status));

    let popover = card(
        column![
            row![
                section_header(Icon::Trophy, "Notificações e Conquistas", theme),
                container(close_btn)
                    .align_x(Alignment::End)
                    .width(Length::Fill),
            ]
            .align_y(Alignment::Center),
            hairline_divider(theme),
            empty_placeholder(
                Icon::Trophy,
                "Tudo em dia por aqui",
                "Continue seus blocos de foco para desbloquear novas medalhas.",
                None,
                theme,
            ),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fixed(340.0));

    let backdrop = mouse_area(
        container(text("").size(1))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .on_press(AppMessage::CloseOverlays);

    stack![
        backdrop,
        container(opaque(popover))
            .width(Length::Fill)
            .height(Length::Fill)
            .padding([SPACE_4, SPACE_4])
            .align_x(Alignment::End),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

/// Renderiza o placeholder de rotas previstas nos próximos marcos do roadmap.
pub(crate) fn view_module_placeholder<'a>(
    route: AppRoute,
    completed_cycles_today: u32,
    theme: EstudyTheme,
) -> Element<'a, AppMessage> {
    let back_btn = button(
        row![
            icon_svg(Icon::ChevronLeft, 16.0, theme.on_accent),
            shaped_text(
                "Voltar para Início",
                theme.fs(FONT_SIZE_BASE),
                FONT_SANS_MEDIUM,
                theme.on_accent
            ),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center),
    )
    .on_press(AppMessage::Navigate(AppRoute::Home))
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.primary_button_style(status));

    let body_text = if matches!(route, AppRoute::GardenAndPets | AppRoute::Shop) {
        let stage = botanical_stage_for_cycles(completed_cycles_today);
        format!(
            "Estágio botânico atual hoje: Nível {} ({}). O inventário persistente de espécies (Cerejeira Sakura, Pinheiro Alpino, Bonsai Filosófico), enfeites do canteiro e economia de moedas entra completo na versão v0.8.0.",
            stage.level, stage.title
        )
    } else {
        "Este módulo entra nos próximos marcos do Roadmap usando o mesmo sistema tipográfico e de ícones ilustrados."
            .to_string()
    };

    container(
        card(
            column![
                text(route.label())
                    .size(theme.fs(FONT_SIZE_2XL))
                    .font(FONT_SERIF)
                    .color(theme.text_primary)
                    .shaping(text::Shaping::Advanced),
                shaped_text(
                    body_text,
                    theme.fs(FONT_SIZE_MD),
                    FONT_SANS,
                    theme.text_muted,
                ),
                back_btn,
            ]
            .spacing(SPACE_3),
            theme,
        )
        .width(Length::Fixed(520.0)),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .center_x(Length::Fill)
    .center_y(Length::Fill)
    .into()
}
