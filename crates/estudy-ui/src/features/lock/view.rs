//! Tela de bloqueio e janelas de senha.

use estudy_ui_kit::widgets::{card, modal_surface, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_XL, FONT_SIZE_XS, Icon, SPACE_1, SPACE_2, SPACE_3, SPACE_4, SPACE_5,
};
use iced::widget::{Column, button, column, container, row, space, text_input};
use iced::{Alignment, Element, Length};

use super::state::{LockField, LockMessage, LockPrompt, LockState, Secret};
use crate::shared::hover::icon_tile;

const WIDTH: f32 = 400.0;
const EMBLEM: f32 = 48.0;

/// Cobre o app inteiro até a senha certa.
pub(crate) fn view_lock_screen(lock: &LockState, theme: EstudyTheme) -> Element<'_, LockMessage> {
    let body = column![
        icon_tile(Icon::Lock, CategoryColor::Sage, EMBLEM, theme),
        heading("eStudy bloqueado", theme),
        fields(lock, LockPrompt::Open, theme),
        container(confirm("Entrar", theme)).align_right(Length::Fill),
    ]
    .spacing(SPACE_4);
    container(
        card(body, theme)
            .padding(SPACE_5)
            .width(Length::Fixed(WIDTH)),
    )
    .center(Length::Fill)
    .into()
}

/// Janela sobre a tela atual.
pub(crate) fn view_lock_dialog(
    lock: &LockState,
    prompt: LockPrompt,
    theme: EstudyTheme,
) -> Element<'_, LockMessage> {
    let (title, hint, action) = words(prompt);
    let body = column![
        heading(title, theme),
        note(hint, theme),
        fields(lock, prompt, theme),
        row![
            space().width(Length::Fill),
            pill("Cancelar", false, LockMessage::Cancel, theme),
            confirm(action, theme),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_4);
    modal_surface(body, WIDTH, LockMessage::Cancel, theme)
}

const fn words(prompt: LockPrompt) -> (&'static str, &'static str, &'static str) {
    match prompt {
        LockPrompt::Open => ("eStudy bloqueado", "", "Entrar"),
        LockPrompt::Create => (
            "Criar senha",
            "O app passa a pedir a senha ao abrir. Se esquecer, feche o app e rode no terminal: estudy-desktop --remover-senha",
            "Criar senha",
        ),
        LockPrompt::Change => ("Trocar senha", "Nada mais muda.", "Trocar"),
        LockPrompt::Remove => ("Tirar a senha", "O app volta a abrir direto.", "Tirar"),
        LockPrompt::AllowWrites => (
            "Liberar gravações",
            "Agentes conectados vão poder criar e mudar itens. Desligar não pede senha.",
            "Liberar",
        ),
        LockPrompt::RevealValues => ("Mostrar valores", "Esconder não pede senha.", "Mostrar"),
    }
}

fn fields(lock: &LockState, prompt: LockPrompt, theme: EstudyTheme) -> Column<'_, LockMessage> {
    let alone = prompt.fields().len() == 1;
    let mut list = column![].spacing(SPACE_3);
    for &field in prompt.fields() {
        let label = match field {
            LockField::Current if alone => "Senha",
            LockField::Current => "Senha atual",
            LockField::New => "Senha nova",
            LockField::Again => "Repita a senha nova",
        };
        let input = text_input("", lock.typed(field))
            .id(field.id())
            .secure(true)
            .on_input(move |text| LockMessage::Typed(field, Secret::new(text)))
            .on_submit(LockMessage::Submit(field))
            .padding([SPACE_2, SPACE_3])
            .size(theme.fs(FONT_SIZE_BASE))
            .style(move |_, status| theme.soft_input_style(status));
        list = list.push(
            column![
                shaped_text(
                    label,
                    theme.fs(FONT_SIZE_XS),
                    FONT_SANS_MEDIUM,
                    theme.text_muted,
                ),
                input,
            ]
            .spacing(SPACE_1),
        );
    }
    if let Some(problem) = &lock.problem {
        list = list.push(shaped_text(
            problem.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.danger,
        ));
    }
    list
}

fn heading<'a>(title: &'static str, theme: EstudyTheme) -> Element<'a, LockMessage> {
    shaped_text(
        title,
        theme.fs(FONT_SIZE_XL),
        FONT_SERIF_MEDIUM,
        theme.text_primary,
    )
    .into()
}

fn note<'a>(content: &'static str, theme: EstudyTheme) -> Element<'a, LockMessage> {
    shaped_text(
        content,
        theme.fs(FONT_SIZE_BASE),
        FONT_SANS,
        theme.text_muted,
    )
    .into()
}

fn confirm<'a>(label: &'static str, theme: EstudyTheme) -> Element<'a, LockMessage> {
    pill(label, true, LockMessage::Confirm, theme)
}

fn pill<'a>(
    label: &'static str,
    strong: bool,
    message: LockMessage,
    theme: EstudyTheme,
) -> Element<'a, LockMessage> {
    let ink = if strong {
        theme.on_accent
    } else {
        theme.text_primary
    };
    button(
        container(shaped_text(
            label,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            ink,
        ))
        .align_y(Alignment::Center),
    )
    .on_press(message)
    .padding([SPACE_2, SPACE_4])
    .style(move |_, status| theme.pill_button_style(strong, status))
    .into()
}
