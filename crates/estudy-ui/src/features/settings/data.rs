//! Aba `Seus dados`: cópias, exportação, agentes e o que está guardado.

use estudy_ui_kit::widgets::{card, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD,
    FONT_SERIF, FONT_SERIF_MEDIUM, FONT_SIZE_BASE, FONT_SIZE_MD, FONT_SIZE_XL, FONT_SIZE_XS,
    INSET_BLOCK, INSET_CARD, Icon, RADIUS_CARD, RADIUS_CONTROL, SPACE_1, SPACE_3, SPACE_5,
};
use iced::widget::{column, container, row};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, pill, rows, setting, switch};
use super::state::{AgentEntry, AutoBackup, DataRequest, SettingsMessage};
use super::view::SettingsViewProps;
use crate::shared::cards::filled;
use crate::shared::hover::icon_tile;

const FREQUENCY: [(AutoBackup, &str); 3] = [
    (AutoBackup::Never, "Nunca"),
    (AutoBackup::Daily, "Todo dia"),
    (AutoBackup::Weekly, "Toda semana"),
];
const QUESTIONS: [&str; 3] = [
    "“O que tenho aberto para esta semana?”",
    "“O que preciso revisar hoje?”",
    "“Quais hábitos faltam?”",
];

pub(super) fn view<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let places = column![folder_card(props, theme), agents_card(props, theme)]
        .spacing(SPACE_3)
        .width(Length::Fill);
    let summary = column![seal(props, theme), stored_card(props, theme)].spacing(SPACE_3);
    if !props.wide() {
        return column![summary, copies_card(props, theme), places]
            .spacing(SPACE_3)
            .into();
    }
    let side = if props.area.width >= 1600.0 {
        420.0
    } else {
        320.0
    };
    row![
        container(copies_card(props, theme)).width(Length::Fill),
        places,
        summary.width(Length::Fixed(side)),
    ]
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
                Some("Um arquivo só, em Documentos".to_string()),
                pill(
                    "Exportar",
                    false,
                    SettingsMessage::Data(DataRequest::Export),
                    theme,
                ),
                theme,
            ),
            setting(
                "Trazer de outro computador",
                Some("Ponha o arquivo na pasta: ele entra na lista de cópias".to_string()),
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

fn agents_card<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let agents = &props.state.agents;
    let note = |text: &'static str| {
        shaped_text(text, theme.fs(FONT_SIZE_BASE), FONT_SANS, theme.text_muted)
    };
    let mut body = column![
        note("Ligado pelo comando abaixo, um agente consulta tarefas, estudos, hábitos e agenda."),
        code(agents.command.clone(), theme),
        setting(
            "Deixar criar e mudar itens",
            Some("Apagar, nunca. Cada pedido fica anotado aqui".to_string()),
            switch(agents.may_write, SettingsMessage::SetAgentWrites, theme),
            theme,
        ),
    ]
    .spacing(SPACE_3);
    if agents.log.is_empty() {
        for question in QUESTIONS {
            body = body.push(shaped_text(
                question,
                theme.fs(FONT_SIZE_MD),
                FONT_SERIF,
                theme.text_primary,
            ));
        }
    } else {
        body = body.push(rows(
            agents
                .log
                .iter()
                .map(|entry| request(entry, theme))
                .collect(),
            theme,
        ));
    }
    block(
        (Icon::Zap, CategoryColor::Lavender, "Agentes de IA"),
        Some(pill(
            "Copiar comando",
            false,
            SettingsMessage::Data(DataRequest::CopyAgentCommand),
            theme,
        )),
        body,
        theme,
    )
    .into()
}

/// Um pedido de agente: o que era e como terminou.
fn request<'a>(entry: &AgentEntry, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    column![
        shaped_text(
            entry.what.clone(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_MEDIUM,
            theme.text_primary,
        ),
        muted(entry.detail.clone(), theme),
    ]
    .width(Length::Fill)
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
                "Só neste computador",
                theme.fs(FONT_SIZE_XL),
                FONT_SERIF_MEDIUM,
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
                theme.fs(FONT_SIZE_MD),
                FONT_SANS_SEMIBOLD,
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
