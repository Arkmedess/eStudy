//! Cartão `Celular e nuvem`, na aba dos dados.

use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SIZE_SM, INSET_CARD, Icon, RADIUS_CONTROL, SPACE_2,
};
use iced::widget::{container, row, text_input};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, pill, rows, setting};
use super::state::{CloudStage, CloudState, DataRequest, SettingsMessage};
use crate::shared::cards::filled;

pub(super) fn card(cloud: &CloudState, theme: EstudyTheme) -> Element<'_, SettingsMessage> {
    let ask = |label, strong, request| pill(label, strong, SettingsMessage::Data(request), theme);
    let nothing = || iced::widget::space().into();
    let (hint, action): (String, Element<'_, SettingsMessage>) = match &cloud.stage {
        CloudStage::Off => (
            "Entre com a sua conta nos dois aparelhos e pronto".to_string(),
            ask("Entrar", true, DataRequest::CloudConnect),
        ),
        CloudStage::Waiting => ("Escolha a conta no navegador".to_string(), nothing()),
        CloudStage::NeedsCode => (
            "Abra o eStudy atualizado no outro aparelho; aqui continua sozinho".to_string(),
            nothing(),
        ),
        CloudStage::Working => ("Sincronizando…".to_string(), nothing()),
        CloudStage::On(when) => (
            when.clone(),
            ask("Sincronizar", false, DataRequest::CloudSync),
        ),
        CloudStage::Failed(why) => (
            why.clone(),
            ask("Tentar de novo", false, DataRequest::CloudRetry),
        ),
    };
    let mut list = vec![setting("Google Drive", Some(hint), action, theme)];
    if cloud.stage == CloudStage::NeedsCode {
        list.push(muted(
            "Não dá para atualizar o outro? Digite a chave que ele mostra em Ajustes.",
            theme,
        ));
        list.push(typed_code(cloud, theme));
    }
    if cloud.linked {
        let label = if cloud.code.is_some() {
            "Esconder"
        } else {
            "Mostrar"
        };
        list.push(setting(
            "Chave da conta",
            Some("Só para um aparelho com o eStudy antigo".to_string()),
            ask(label, false, DataRequest::CloudShowCode),
            theme,
        ));
        if let Some(code) = &cloud.code {
            list.push(written_code(code, theme));
        }
        list.push(setting(
            "Desvincular",
            Some("Os dados continuam aqui e na nuvem".to_string()),
            ask("Sair", false, DataRequest::CloudLeave),
            theme,
        ));
    }
    block(
        (Icon::Cloud, CategoryColor::Lavender, "Celular e nuvem"),
        None,
        rows(list, theme),
        theme,
    )
    .into()
}

fn typed_code(cloud: &CloudState, theme: EstudyTheme) -> Element<'_, SettingsMessage> {
    let field = text_input("Chave do outro aparelho", &cloud.code_draft)
        .on_input(SettingsMessage::CloudCodeTyped)
        .on_submit(SettingsMessage::Data(DataRequest::CloudUseCode))
        .font(FONT_MONO)
        .size(theme.fs(FONT_SIZE_SM))
        .padding(INSET_CARD)
        .style(move |_, status| theme.soft_input_style(status));
    row![
        field,
        pill(
            "Abrir",
            true,
            SettingsMessage::Data(DataRequest::CloudUseCode),
            theme
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .into()
}

fn written_code(code: &str, theme: EstudyTheme) -> Element<'_, SettingsMessage> {
    container(shaped_text(
        code,
        theme.fs(FONT_SIZE_SM),
        FONT_MONO,
        theme.text_primary,
    ))
    .padding(INSET_CARD)
    .width(Length::Fill)
    .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
    .into()
}
