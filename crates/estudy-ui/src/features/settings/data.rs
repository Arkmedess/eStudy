//! Aba `Seus dados`: cópias, exportação, senha, versão e o que está guardado.

use estudy_ui_kit::widgets::{card, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_XL, FONT_SIZE_XS, INSET_BLOCK, INSET_CARD, Icon,
    RADIUS_CARD, RADIUS_CONTROL, SPACE_1, SPACE_3, SPACE_5,
};
use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, pill, rows, setting, switch};
use super::state::{AutoBackup, DataRequest, SettingsMessage, UpdateStage};
use super::view::SettingsViewProps;
use crate::shared::cards::filled;
use crate::shared::hover::icon_tile;

const FREQUENCY: [(AutoBackup, &str); 3] = [
    (AutoBackup::Never, "Nunca"),
    (AutoBackup::Daily, "Todo dia"),
    (AutoBackup::Weekly, "Toda semana"),
];

pub(super) fn view<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let places = column![folder_card(props, theme), version_card(props, theme)]
        .spacing(SPACE_3)
        .width(Length::Fill);
    let mut copies = column![].spacing(SPACE_3).width(Length::Fill);
    if props.state.cloud.available {
        copies = copies.push(super::cloud::card(&props.state.cloud, theme));
    }
    let copies = copies
        .push(copies_card(props, theme))
        .push(privacy_card(props, theme));
    let summary = column![seal(props, theme), stored_card(props, theme)].spacing(SPACE_3);
    if !props.wide() {
        return column![summary, copies, places].spacing(SPACE_3).into();
    }
    let side = if props.area.width >= 1600.0 {
        420.0
    } else {
        320.0
    };
    row![copies, places, summary.width(Length::Fixed(side)),]
        .spacing(SPACE_3)
        .into()
}

fn copies_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut list = vec![setting(
        "Copiar sozinho",
        Some("Ao abrir; guarda 7".to_string()),
        segmented_switch(
            &FREQUENCY,
            props.state.auto_backup,
            SettingsMessage::SetAutoBackup,
            theme,
        ),
        theme,
    )];
    if props.state.copies.is_empty() {
        list.push(muted("Nenhuma cópia ainda.", theme));
    }
    for (index, copy) in props.state.copies.iter().enumerate() {
        list.push(setting(
            copy.when.clone(),
            Some(copy.detail.clone()),
            pill(
                "Restaurar",
                false,
                SettingsMessage::AskRestore(index),
                theme,
            ),
            theme,
        ));
    }
    block(
        (Icon::Archive, CategoryColor::Sage, "Cópias de segurança"),
        Some(pill(
            "Copiar agora",
            true,
            SettingsMessage::Data(DataRequest::CopyNow),
            theme,
        )),
        rows(list, theme),
        theme,
    )
    .into()
}

/// Caminho ou comando, em letra de máquina.
fn code<'a>(content: String, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    container(
        shaped_text(
            content,
            theme.fs(FONT_SIZE_XS),
            FONT_MONO,
            theme.text_primary,
        )
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    )
    .padding(INSET_CARD)
    .width(Length::Fill)
    .style(move |_| filled(theme.surface_soft, RADIUS_CONTROL))
    .into()
}

fn folder_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let list = rows(
        vec![
            code(props.state.folder.clone(), theme),
            setting(
                "Levar para outro computador",
                Some("Um arquivo só e sem senha, em Documentos".to_string()),
                pill(
                    "Exportar",
                    false,
                    SettingsMessage::Data(DataRequest::Export),
                    theme,
                ),
                theme,
            ),
            setting(
                "Abrir em outros programas",
                Some("Planilhas e notas soltas, em Documentos".to_string()),
                pill(
                    "Exportar",
                    false,
                    SettingsMessage::Data(DataRequest::ExportSheets),
                    theme,
                ),
                theme,
            ),
            setting(
                "Trazer de outro computador",
                Some("Ponha o arquivo na pasta de cópias".to_string()),
                pill(
                    "Abrir pasta",
                    false,
                    SettingsMessage::Data(DataRequest::OpenFolder),
                    theme,
                ),
                theme,
            ),
        ],
        theme,
    );
    block(
        (Icon::Layers, CategoryColor::Slate, "Onde ficam"),
        None,
        list,
        theme,
    )
    .into()
}

/// Senha para abrir o app.
fn privacy_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let list = if props.has_password {
        vec![
            setting(
                "Senha para abrir",
                Some("Ctrl+L bloqueia na hora".to_string()),
                pill("Trocar", false, SettingsMessage::ChangePassword, theme),
                theme,
            ),
            setting(
                "Abrir sem senha",
                Some("Pede a senha atual".to_string()),
                pill("Tirar", false, SettingsMessage::RemovePassword, theme),
                theme,
            ),
        ]
    } else {
        vec![setting(
            "Senha para abrir",
            Some("Protege a tela; os arquivos não são cifrados".to_string()),
            pill("Criar senha", false, SettingsMessage::CreatePassword, theme),
            theme,
        )]
    };
    block(
        (Icon::Lock, CategoryColor::Sage, "Privacidade"),
        None,
        rows(list, theme),
        theme,
    )
    .into()
}

/// Versão em uso e a nova, se houver.
fn version_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let version = &props.state.version;
    let ask =
        |label, strong, request| Some(pill(label, strong, SettingsMessage::Data(request), theme));
    let newer = version.newer.as_deref().unwrap_or_default();
    let (hint, action) = match &version.stage {
        UpdateStage::Idle => (
            "Ainda não procurei uma versão nova".to_string(),
            ask("Procurar", false, DataRequest::CheckVersion),
        ),
        UpdateStage::Checking => ("Procurando…".to_string(), None),
        UpdateStage::Latest => (
            "É a mais nova".to_string(),
            ask("Procurar", false, DataRequest::CheckVersion),
        ),
        UpdateStage::Found if version.can_install => (
            format!("A {newer} saiu. Recomendo atualizar; seus dados ficam"),
            ask("Atualizar", true, DataRequest::InstallVersion),
        ),
        UpdateStage::Found => (
            format!("A {newer} saiu. Recomendo atualizar"),
            ask("Baixar", true, DataRequest::OpenVersionPage),
        ),
        UpdateStage::Installing => (format!("Baixando a {newer}…"), None),
        UpdateStage::Installed => (
            format!("A {newer} está instalada"),
            ask("Reabrir", true, DataRequest::Reopen),
        ),
        UpdateStage::Failed(why) => (
            why.clone(),
            ask("Tentar de novo", false, DataRequest::CheckVersion),
        ),
    };
    let mut list = vec![setting(
        concat!("eStudy ", env!("CARGO_PKG_VERSION")),
        Some(hint),
        action.unwrap_or_else(|| iced::widget::space().into()),
        theme,
    )];
    if version.newer.is_some() {
        list.push(setting(
            "O que mudou",
            None,
            pill(
                "Ver no GitHub",
                false,
                SettingsMessage::Data(DataRequest::OpenVersionPage),
                theme,
            ),
            theme,
        ));
    }
    list.push(setting(
        "Procurar ao abrir",
        Some("Pergunta ao GitHub; nada seu é enviado".to_string()),
        switch(version.check, SettingsMessage::SetVersionCheck, theme),
        theme,
    ));
    block(
        (Icon::Download, CategoryColor::Ochre, "Versão"),
        None,
        rows(list, theme),
        theme,
    )
    .into()
}

/// Destaque escuro da aba: onde os dados estão e a última cópia.
fn seal<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let ink = theme.on_accent;
    let last = props.state.copies.first().map_or_else(
        || "Ainda sem cópia de segurança".to_string(),
        |copy| format!("Última cópia: {}", copy.when.to_lowercase()),
    );
    container(
        column![
            shaped_text("Seus dados", theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
            shaped_text(
                if props.state.cloud.linked {
                    "Aqui e na nuvem"
                } else {
                    "Só neste computador"
                },
                theme.title_size(FONT_SIZE_XL),
                theme.title_font(),
                ink,
            ),
            shaped_text(last, theme.fs(FONT_SIZE_XS), FONT_SANS, ink),
        ]
        .spacing(SPACE_1),
    )
    .padding([INSET_BLOCK, SPACE_5])
    .width(Length::Fill)
    .style(move |_| filled(theme.accent, RADIUS_CARD))
    .into()
}

fn stored_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let list = props
        .stored
        .iter()
        .map(|item| {
            row![
                icon_tile(item.icon, item.category, 30.0, theme),
                shaped_text(
                    item.label,
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS_MEDIUM,
                    theme.text_primary,
                )
                .width(Length::Fill),
                shaped_text(
                    item.count.to_string(),
                    theme.fs(FONT_SIZE_BASE),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
            ]
            .spacing(SPACE_3)
            .align_y(Alignment::Center)
            .into()
        })
        .collect();
    card(
        column![
            shaped_text(
                "O que está guardado",
                theme.heading_size(FONT_SIZE_MD),
                theme.heading_font(),
                theme.text_primary,
            ),
            rows(list, theme),
        ]
        .spacing(SPACE_3),
        theme,
    )
    .padding([INSET_BLOCK, SPACE_5])
    .width(Length::Fill)
    .into()
}
