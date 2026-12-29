//! Tela do Jardim: cabeçalho, abas e a cena com os canteiros.

use chrono::{DateTime, Datelike, NaiveDate, Timelike, Utc};
use estudy_domain::{GardenStats, Ornament, Species, StudySubject};
use estudy_ui_kit::widgets::{icon_svg, segmented_switch, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FloraMood, GardenLight,
    GardenSpan, GardenView, INSET_CARD, INSET_CHIP, Icon, PetPlace, RADIUS_PILL, SPACE_1, SPACE_2,
    SPACE_3, SPACE_4, view_garden,
};
use iced::widget::{Space, button, column, container, row, stack};
use iced::{Alignment, Border, Element, Length, Size};

use super::parts::{View, category_of, quiet, strong};
use super::state::{GardenMessage, GardenState, GardenTab, duration};
use super::{details, herbarium, rhythm, strip};
use crate::shared::page::{entry_field, main_action, page_frame, page_title, thin_scroll};
use crate::shared::plants::blend;

const TABS: [(GardenTab, &str); 3] = [
    (GardenTab::Garden, "Jardim"),
    (GardenTab::Herbarium, "Herbário"),
    (GardenTab::Rhythm, "Ritmo"),
];
const SPANS: [(GardenSpan, &str); 4] = [
    (GardenSpan::Day, "Dia"),
    (GardenSpan::Week, "Semana"),
    (GardenSpan::Month, "Mês"),
    (GardenSpan::Year, "Ano"),
];
/// Abaixo disto as colunas viram uma pilha com rolagem.
const TWO_COLUMNS_FROM: f32 = 1060.0;
/// A partir daqui a coluna da direita e a faixa de baixo ganham folga.
const ROOMY_FROM: f32 = 1440.0;
const ROOMY_HEIGHT: f32 = 880.0;
/// Alturas na pilha, onde não há janela para dividir.
const STACKED_SCENE: f32 = 460.0;
const STACKED_DETAILS: f32 = 500.0;

/// O que o Jardim precisa saber do resto do app.
pub struct GardenProps<'a> {
    /// Estado da fatia.
    pub state: &'a GardenState,
    /// Enfeite ganho em Conquistas.
    pub ornament: Option<Ornament>,
    /// Semente do próximo bloco.
    pub seed: Species,
    /// Há um bloco em andamento.
    pub running: bool,
    /// Blocos concluídos hoje e a meta do dia.
    pub cycles: (u32, u32),
    /// Matérias, para a cor de cada planta.
    pub subjects: &'a [StudySubject],
    /// Agora, na hora local.
    pub now: DateTime<Utc>,
    /// Área da tela, com o topo.
    pub area: Size,
    /// O pet pode andar.
    pub animated: bool,
}

impl GardenProps<'_> {
    pub(super) fn today(&self) -> NaiveDate {
        self.now.date_naive()
    }

    pub(super) fn light(&self, theme: EstudyTheme) -> GardenLight {
        GardenLight::at(self.now.hour(), self.now.month(), theme.mode)
    }

    /// O que a planta mostra: a constelação acende um astro por dia seguido, e o Natal ganha um
    /// presente por dia de dezembro com foco.
    pub(super) const fn mood(&self, species: Species, stats: &GardenStats) -> FloraMood {
        let lit = match species {
            Species::Christmas => stats.last_december,
            _ => stats.streak,
        };
        FloraMood {
            lit,
            moving: self.animated,
        }
    }

    pub(super) fn is_small(&self) -> bool {
        self.area.width < ROOMY_FROM || self.area.height < ROOMY_HEIGHT
    }

    pub(super) fn is_stacked(&self) -> bool {
        self.area.width < TWO_COLUMNS_FROM
    }

    /// Largura útil dentro dos cartões da direita.
    pub(super) fn side_room(&self) -> f32 {
        let width = if self.is_stacked() {
            self.area.width - 2.0 * SPACE_4
        } else {
            self.side_width()
        };
        width - 2.0 * INSET_CARD[1]
    }

    pub(super) fn side_width(&self) -> f32 {
        if self.area.width < ROOMY_FROM {
            272.0
        } else {
            344.0
        }
    }
}

/// Renderiza a tela do Jardim.
#[must_use]
pub fn view_garden_page<'a, Message: 'a>(
    props: &GardenProps<'a>,
    theme: EstudyTheme,
    map_msg: impl Fn(GardenMessage) -> Message + 'a,
) -> Element<'a, Message> {
    let stats = GardenStats::of(&props.state.blocks, props.today());
    let body = match props.state.tab {
        GardenTab::Garden => garden_tab(props, &stats, theme),
        GardenTab::Herbarium => herbarium::view(props, &stats, theme),
        GardenTab::Rhythm => rhythm::view(props, &stats, theme),
    };
    page_frame(header(props, theme), body).map(map_msg)
}

fn header<'a>(props: &GardenProps<'a>, theme: EstudyTheme) -> View<'a> {
    let state = props.state;
    let line = page_title(Icon::Sprout, CategoryColor::Sage, "Jardim", theme)
        .push(segmented_switch(
            &TABS,
            state.tab,
            GardenMessage::SetTab,
            theme,
        ))
        .push(Space::new().width(Length::Fill));
    if props.running {
        let see = main_action(
            Icon::Timer,
            "Ver bloco em andamento",
            GardenMessage::ShowFocus,
            theme,
        );
        return line.push(see).into();
    }
    let label = format!("Plantar {}", props.seed.label().to_lowercase());
    line.push(entry_field(
        "No que você vai focar?",
        &state.draft,
        props.area.width,
        GardenMessage::DraftChanged,
        GardenMessage::Plant,
        theme,
    ))
    .push(main_action(Icon::Play, label, GardenMessage::Plant, theme))
    .into()
}

fn garden_tab<'a>(props: &GardenProps<'a>, stats: &GardenStats, theme: EstudyTheme) -> View<'a> {
    let strip_height = if props.is_small() { 132.0 } else { 158.0 };
    let [today, week, seeds, almost] = strip::cards(props, stats, strip_height, theme);
    if props.is_stacked() {
        let body = column![
            container(scene(props, theme)).height(STACKED_SCENE),
            row![today, week].spacing(SPACE_3),
            row![seeds, almost].spacing(SPACE_3),
            container(details::selected(props, stats, theme)).height(STACKED_DETAILS),
            details::same_day(props, theme),
        ]
        .spacing(SPACE_3);
        return thin_scroll(body, theme);
    }
    let share = |card, portion| container(card).width(Length::FillPortion(portion));
    let strip = row![
        share(today, 20),
        share(week, 25),
        share(seeds, 30),
        share(almost, 23)
    ]
    .spacing(SPACE_3);
    let left = column![scene(props, theme), strip]
        .spacing(SPACE_3)
        .width(Length::Fill);
    let right = column![
        details::selected(props, stats, theme),
        details::same_day(props, theme)
    ]
    .spacing(SPACE_3)
    .width(props.side_width());
    row![left, right].spacing(SPACE_3).into()
}

fn scene<'a>(props: &GardenProps<'a>, theme: EstudyTheme) -> View<'a> {
    let state = props.state;
    let today = props.today();
    let period = state.period(today);
    let current = state.current().map(|block| block.id);
    let garden = GardenView {
        span: state.span,
        beds: state.beds(&period, today, |block| category_of(block, props.subjects)),
        nursery: state.nursery().iter().map(|block| block.species).collect(),
        selected: state.blocks.iter().position(|b| Some(b.id) == current),
        follow: state.follow,
        light: props.light(theme),
        ornament: props.ornament,
    };
    let companion = theme.companion.at(PetPlace::Garden);
    let (plants, minutes) = state.totals(&period);
    let name = if plants == 1 { "planta" } else { "plantas" };
    let time = if state.span == GardenSpan::Year {
        format!("{} h", minutes / 60)
    } else {
        duration(minutes)
    };
    let step = |icon, message: Option<GardenMessage>| {
        let ink = if message.is_some() {
            theme.text_primary
        } else {
            blend(theme.card, theme.text_muted, 0.35)
        };
        button(icon_svg(icon, 15.0, ink))
            .on_press_maybe(message)
            .padding(SPACE_1)
            .style(move |_, status| theme.ghost_button_style(status))
    };
    let older = state.has_older(today).then_some(GardenMessage::Older);
    let newer = (state.back > 0).then_some(GardenMessage::Newer);
    let walk = row![
        step(Icon::ChevronLeft, older),
        shaped_text(
            period.label,
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS_SEMIBOLD,
            theme.text_primary
        ),
        step(Icon::ChevronRight, newer),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let count = row![
        icon_svg(Icon::Sprout, 15.0, CategoryColor::Sage.solid(theme)),
        strong(format!("{plants} {name}"), theme),
        quiet(format!("{time} em foco"), theme),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let spans = segmented_switch(&SPANS, state.span, GardenMessage::SetSpan, theme);
    let mut over = row![
        spans,
        container(walk)
            .padding([2.0, SPACE_2])
            .style(move |_| floating(theme)),
        Space::new().width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    // Na janela estreita o período já ocupa a largura toda.
    if props.area.width >= 760.0 {
        over = over.push(
            container(count)
                .padding([SPACE_1, INSET_CHIP[1]])
                .style(move |_| floating(theme)),
        );
    }
    stack![
        view_garden(
            garden,
            companion,
            props.animated,
            GardenMessage::Touch,
            theme
        ),
        container(over).padding(SPACE_3).width(Length::Fill),
    ]
    .width(Length::Fill)
    .height(Length::Fill)
    .into()
}

fn floating(theme: EstudyTheme) -> container::Style {
    container::Style {
        background: Some(theme.card.into()),
        border: Border {
            radius: RADIUS_PILL.into(),
            ..Border::default()
        },
        shadow: theme.card_style().shadow,
        ..container::Style::default()
    }
}
