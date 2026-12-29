//! Moldura de Ajustes e os dados que as abas mostram.

use estudy_domain::DspTrack;
use estudy_ui_kit::widgets::{modal_surface, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, ClockFace, EstudyTheme, FONT_SANS, FONT_SERIF_MEDIUM, FONT_SIZE_BASE,
    FONT_SIZE_XL, FontScale, Icon, Neckwear, PetCoat, SPACE_2, SPACE_3, SPACE_4, ThemePreset,
};
use iced::widget::{column, row, space, stack};
use iced::{Element, Length, Padding, Size};

use super::parts::{muted, pill};
use super::state::{SettingsMessage, SettingsState, SettingsTab};
use super::{PetPrefs, agents, appearance, data, day, pet_tab, shortcuts};
use crate::shared::page::{page_frame, page_title, thin_scroll};
use crate::shared::theme_thumb::WallArt;

const TABS: [(SettingsTab, &str); 6] = [
    (SettingsTab::Appearance, "Aparência"),
    (SettingsTab::Pet, "Pet"),
    (SettingsTab::Day, "Seu dia"),
    (SettingsTab::Agents, "Agentes"),
    (SettingsTab::Data, "Seus dados"),
    (SettingsTab::Shortcuts, "Atalhos"),
];
/// A partir daqui as colunas ficam lado a lado.
const COLUMNS_FROM: f32 = 1100.0;
/// Barra da janela, cabeçalho e margens.
const CHROME: f32 = 122.0;

/// Trecho ocupado de um dia, em minutos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanBlock {
    /// Nome exibido.
    pub label: String,
    /// Início.
    pub start: u16,
    /// Fim.
    pub end: u16,
    /// Cor da área.
    pub category: CategoryColor,
}

/// Um dia da semana com a rotina e o foco encaixado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanDay {
    /// Nome do dia.
    pub name: &'static str,
    /// Trechos em ordem, sem sobreposição.
    pub blocks: Vec<PlanBlock>,
    /// Minutos livres depois do foco.
    pub free: u16,
}

/// Quantos itens de um tipo existem no banco.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stored {
    /// Ícone da área.
    pub icon: Icon,
    /// Cor da área.
    pub category: CategoryColor,
    /// Nome.
    pub label: &'static str,
    /// Quantidade.
    pub count: usize,
}

/// Conteúdo real usado na amostra de `Como fica`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Preview {
    /// `Bom dia, Bia`.
    pub greeting: String,
    /// Tarefas e se já estão feitas.
    pub tasks: Vec<(String, bool)>,
    /// Livro aberto: título, página e percentual.
    pub book: Option<(String, String, u8)>,
}

/// Uma opção de fundo da Início.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WallOption {
    /// Nome exibido.
    pub label: &'static str,
    /// Se é o atual.
    pub active: bool,
    /// O que a miniatura mostra.
    pub art: WallArt,
}

/// O que Ajustes mostra dos outros módulos, montado pelo app.
pub struct SettingsViewProps<'a> {
    /// Estado próprio da tela.
    pub state: &'a SettingsState,
    /// Letra ativa.
    pub font: FontScale,
    /// Nome em digitação.
    pub name: &'a str,
    /// Cidade em digitação.
    pub city: &'a str,
    /// Temas que a pessoa pode usar.
    pub themes: Vec<ThemePreset>,
    /// Fundos da Início.
    pub wallpapers: Vec<WallOption>,
    /// Mostradores disponíveis.
    pub clocks: Vec<ClockFace>,
    /// Enfeites de pescoço disponíveis.
    pub neckwear: Vec<Neckwear>,
    /// Se a pessoa tem a coroa de vaga-lumes.
    pub wreath: bool,
    /// Blocos da Início: nome e se aparece.
    pub blocks: Vec<(&'static str, bool)>,
    /// Colunas da Início, da esquerda para a direita.
    pub columns: [&'static str; 3],
    /// Mostrador escolhido; `None` acompanha o tema.
    pub clock: Option<ClockFace>,
    /// Se moedas e Loja estão escondidas.
    pub shop_hidden: bool,
    /// Se há senha cadastrada.
    pub has_password: bool,
    /// O pet.
    pub pet: &'a PetPrefs,
    /// Bichos à escolha; com preço, o que ainda está na Loja.
    pub coats: Vec<(PetCoat, Option<i64>)>,
    /// Números de hoje: valor e legenda.
    pub together: [(String, &'static str); 3],
    /// Som do foco.
    pub track: DspTrack,
    /// Volume do som.
    pub volume: u8,
    /// Meta de blocos por dia.
    pub cycles: u32,
    /// Meta semanal de estudo, em horas.
    pub study_hours: u8,
    /// Meta de livros no ano.
    pub books: u16,
    /// A semana atual.
    pub week: Vec<PlanDay>,
    /// O que há no banco.
    pub stored: Vec<Stored>,
    /// Amostra do tema.
    pub preview: Preview,
    /// Espaço da tela.
    pub area: Size,
}

impl SettingsViewProps<'_> {
    pub(super) fn wide(&self) -> bool {
        self.area.width >= COLUMNS_FROM
    }

    /// Altura livre abaixo do cabeçalho.
    pub(super) fn body_height(&self) -> f32 {
        self.area.height - CHROME
    }
}

/// Renderiza Ajustes.
#[must_use]
pub fn view_settings<'a>(
    props: &SettingsViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, SettingsMessage> {
    let mut header = page_title(Icon::Settings, CategoryColor::Slate, "Ajustes", theme)
        .push(segmented_switch(
            &TABS,
            props.state.tab,
            SettingsMessage::SetTab,
            theme,
        ))
        .push(space().width(Length::Fill));
    if props.wide() {
        header = header.push(muted("As mudanças são salvas na hora", theme));
    }
    let body = match props.state.tab {
        SettingsTab::Appearance => appearance::view(props, theme),
        SettingsTab::Pet => pet_tab::view(props, theme),
        SettingsTab::Day => day::view(props, theme),
        SettingsTab::Agents => agents::view(props, theme),
        SettingsTab::Data => data::view(props, theme),
        SettingsTab::Shortcuts => shortcuts::view(props, theme),
    };
    let header = header.padding(Padding::ZERO.right(SPACE_3));
    let page = page_frame(header, thin_scroll(body, theme));
    let Some(copy) = props.state.restoring_copy() else {
        return page;
    };
    stack![page, restore_dialog(&copy.when, theme)].into()
}

/// Restaurar troca tudo o que está no app: só com confirmação.
fn restore_dialog<'a>(when: &str, theme: EstudyTheme) -> Element<'a, SettingsMessage> {
    let body = column![
        shaped_text(
            format!("Voltar para {}?", when.to_lowercase()),
            theme.fs(FONT_SIZE_XL),
            FONT_SERIF_MEDIUM,
            theme.text_primary,
        ),
        shaped_text(
            "O que você fez depois dessa cópia sai do app. Antes de trocar, o eStudy guarda uma cópia de como está agora.",
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS,
            theme.text_muted,
        ),
        row![
            space().width(Length::Fill),
            pill("Cancelar", false, SettingsMessage::CancelRestore, theme),
            pill("Restaurar", true, SettingsMessage::ConfirmRestore, theme),
        ]
        .spacing(SPACE_2),
    ]
    .spacing(SPACE_4);
    modal_surface(body, 440.0, SettingsMessage::CancelRestore, theme)
}
