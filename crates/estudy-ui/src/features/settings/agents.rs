//! Aba `Agentes`: ligar agentes de IA ao app, o que eles podem e o que pediram.

use estudy_ui_kit::widgets::shaped_text;
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SERIF, FONT_SIZE_BASE, FONT_SIZE_MD, Icon,
    SPACE_3,
};
use iced::widget::{column, row};
use iced::{Element, Length};

use super::parts::{block, muted, pill, rows, setting, switch};
use super::state::{AgentApp, AgentEntry, DataRequest, SettingsMessage};
use super::view::SettingsViewProps;

type View<'a> = Element<'a, SettingsMessage>;

const QUESTIONS: [&str; 3] = [
    "“O que tenho aberto para esta semana?”",
    "“O que preciso revisar hoje?”",
    "“Marque uma revisão de Cálculo na sexta.”",
];

pub(super) fn view<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let connect = column![found_card(props, theme), questions_card(theme)].spacing(SPACE_3);
    let rules = column![rights_card(props, theme), log_card(props, theme)].spacing(SPACE_3);
    if props.wide() {
        row![
            connect.width(Length::FillPortion(3)),
            rules.width(Length::FillPortion(2)),
        ]
        .spacing(SPACE_3)
        .into()
    } else {
        column![connect, rules].spacing(SPACE_3).into()
    }
}

fn found_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let agents = &props.state.agents;
    let mut list: Vec<View<'a>> = Vec::new();
    if agents.found.is_empty() {
        list.push(muted("Não achei nenhum agente que eu conheça.", theme));
    }
    list.extend(agents.found.iter().map(|agent| found(agent, theme)));
    list.push(setting(
        "Outro agente",
        Some("Cole a configuração na parte de servidores MCP dele".to_string()),
        pill(
            "Copiar configuração",
            false,
            SettingsMessage::Data(DataRequest::CopyAgentConfig),
            theme,
        ),
        theme,
    ));
    if !agents.missing.is_empty() {
        let names = agents.missing.join(", ");
        list.push(muted(
            format!("Também conecto, se estiver instalado: {names}"),
            theme,
        ));
    }
    block(
        (Icon::Zap, CategoryColor::Lavender, "Neste computador"),
        Some(pill(
            "Procurar de novo",
            false,
            SettingsMessage::Data(DataRequest::FindAgents),
            theme,
        )),
        rows(list, theme),
        theme,
    )
    .into()
}

fn found<'a>(agent: &AgentApp, theme: EstudyTheme) -> View<'a> {
    let (hint, label) = if agent.connected {
        ("Conectado ao eStudy", "Desconectar")
    } else {
        ("Ainda não vê o eStudy", "Conectar")
    };
    let request = DataRequest::LinkAgent {
        id: agent.id,
        on: !agent.connected,
    };
    setting(
        agent.name,
        Some(hint.to_string()),
        pill(
            label,
            !agent.connected,
            SettingsMessage::Data(request),
            theme,
        ),
        theme,
    )
}

fn rights_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let list = vec![
        setting(
            "Consultar",
            Some("Tarefas, estudos, hábitos e agenda, assim que conectar".to_string()),
            muted("Sempre", theme),
            theme,
        ),
        setting(
            "Criar e mudar itens",
            Some(if props.has_password {
                "Ligar pede a sua senha".to_string()
            } else {
                "Você pode desligar quando quiser".to_string()
            }),
            switch(
                props.state.agents.may_write,
                SettingsMessage::SetAgentWrites,
                theme,
            ),
            theme,
        ),
        setting(
            "Apagar",
            Some("Só você, aqui no app".to_string()),
            muted("Nunca", theme),
            theme,
        ),
    ];
    block(
        (Icon::ShieldCheck, CategoryColor::Sage, "O que podem fazer"),
        None,
        rows(list, theme),
        theme,
    )
    .into()
}

fn questions_card<'a>(theme: EstudyTheme) -> View<'a> {
    let questions = QUESTIONS.map(|question| {
        shaped_text(
            question,
            theme.fs(FONT_SIZE_MD),
            FONT_SERIF,
            theme.text_primary,
        )
        .into()
    });
    block(
        (Icon::Quote, CategoryColor::Coral, "Para experimentar"),
        None,
        column(questions).spacing(SPACE_3),
        theme,
    )
    .into()
}

fn log_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let mut list: Vec<View<'a>> = Vec::new();
    if props.state.agents.log.is_empty() {
        list.push(muted("O que um agente gravar aparece aqui.", theme));
    }
    let log = props.state.agents.log.iter();
    list.extend(log.map(|entry| request(entry, theme)));
    block(
        (Icon::List, CategoryColor::Ochre, "Últimos pedidos"),
        None,
        rows(list, theme),
        theme,
    )
    .into()
}

/// Um pedido de agente: o que era e como terminou.
fn request<'a>(entry: &AgentEntry, theme: EstudyTheme) -> View<'a> {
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
