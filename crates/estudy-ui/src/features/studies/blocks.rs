//! Peças repetidas nas abas de Estudos.

use chrono::NaiveDate;
use estudy_domain::{StudyModality, StudySessionRecord, due_forecast};
use estudy_ui_kit::widgets::{card, color_dot, icon_svg, shaped_text};
use estudy_ui_kit::{
    ActionKind, CategoryColor, Density, EstudyTheme, FONT_SANS, FONT_SANS_MEDIUM,
    FONT_SANS_SEMIBOLD, FONT_SIZE_LG, FONT_SIZE_MD, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon,
    RADIUS_CARD, RADIUS_CONTROL, SPACE_1, SPACE_2, SectionHeading, action_button, section_card,
};
use iced::widget::{button, column, container, row, space, text_input};
use iced::{Alignment, Border, Color, Element, Length};

use super::state::{StudiesMessage, StudiesState};

/// Tema, espaçamento e tradução de mensagens de uma tela.
#[derive(Clone)]
pub(super) struct Kit<F> {
    pub(super) theme: EstudyTheme,
    pub(super) density: Density,
    pub(super) wide: bool,
    pub(super) map: F,
}

impl<F> Kit<F> {
    pub(super) fn new(content_width: f32, theme: EstudyTheme, map: F) -> Self {
        Self {
            theme,
            density: Density::for_width(content_width),
            wide: content_width >= 900.0,
            map,
        }
    }

    pub(super) fn send<Message>(&self, message: StudiesMessage) -> Message
    where
        F: Fn(StudiesMessage) -> Message,
    {
        (self.map)(message)
    }

    pub(super) fn muted<'a, Message: 'a>(
        &self,
        content: impl Into<String>,
    ) -> Element<'a, Message> {
        shaped_text(
            content.into(),
            self.theme.fs(FONT_SIZE_XS),
            FONT_SANS,
            self.theme.text_muted,
        )
        .into()
    }

    pub(super) fn body<'a, Message: 'a>(&self, content: impl Into<String>) -> Element<'a, Message> {
        shaped_text(
            content.into(),
            self.theme.fs(FONT_SIZE_SM),
            FONT_SANS_MEDIUM,
            self.theme.text_primary,
        )
        .into()
    }

    pub(super) fn button<'a, Message: Clone + 'a>(
        &self,
        label: &'static str,
        kind: ActionKind,
        message: StudiesMessage,
    ) -> Element<'a, Message>
    where
        F: Fn(StudiesMessage) -> Message,
    {
        action_button(label, None, kind, self.send(message), self.theme)
    }

    pub(super) fn trash<'a, Message: Clone + 'a>(
        &self,
        message: StudiesMessage,
    ) -> Element<'a, Message>
    where
        F: Fn(StudiesMessage) -> Message,
    {
        let theme = self.theme;
        button(icon_svg(Icon::Trash2, 13.0, theme.text_muted))
            .on_press(self.send(message))
            .padding(SPACE_1)
            .style(move |_, status| theme.subtle_button_style(status))
            .into()
    }

    pub(super) fn input<'a, Message: Clone + 'a>(
        &self,
        placeholder: &str,
        value: &str,
        on_input: impl Fn(String) -> StudiesMessage + 'a,
        on_submit: Option<StudiesMessage>,
    ) -> Element<'a, Message>
    where
        F: Fn(StudiesMessage) -> Message + Clone + 'a,
    {
        let theme = self.theme;
        let map = self.map.clone();
        let mut field = text_input(placeholder, value)
            .on_input(move |text| map(on_input(text)))
            .padding(INSET_CHIP)
            .size(theme.fs(FONT_SIZE_SM))
            .width(Length::Fill)
            .style(move |_, status| theme.soft_input_style(status));
        if let Some(message) = on_submit {
            field = field.on_submit(self.send(message));
        }
        field.into()
    }

    pub(super) fn section<'a, Message: 'a>(
        &self,
        icon: Icon,
        title: &'static str,
        actions: Vec<Element<'a, Message>>,
        body: impl Into<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        section_card(
            SectionHeading::new(icon, title),
            actions,
            body,
            self.density,
            self.theme,
        )
    }

    /// Principal e lateral (`7:5`) em telas largas; empilhados nas estreitas.
    pub(super) fn split<'a, Message: 'a>(
        &self,
        main: Vec<Element<'a, Message>>,
        side: Vec<Element<'a, Message>>,
    ) -> Element<'a, Message> {
        let gap = self.density.gap();
        let stack =
            |items: Vec<Element<'a, Message>>| column(items).spacing(gap).width(Length::Fill);
        if self.wide {
            row![
                container(stack(main)).width(Length::FillPortion(7)),
                container(stack(side)).width(Length::FillPortion(5)),
            ]
            .spacing(gap)
            .into()
        } else {
            column![stack(main), stack(side)].spacing(gap).into()
        }
    }

    /// Cartões pequenos com um número cada.
    pub(super) fn figures<'a, Message: 'a>(
        &self,
        items: impl IntoIterator<Item = (&'static str, String)>,
    ) -> Element<'a, Message> {
        let theme = self.theme;
        let mut line = row![].spacing(self.density.gap());
        for (label, value) in items {
            let face = column![
                shaped_text(
                    value,
                    theme.fs(FONT_SIZE_LG),
                    FONT_SANS_SEMIBOLD,
                    theme.text_primary,
                ),
                self.muted(label),
            ]
            .spacing(SPACE_1);
            line = line.push(
                card(face, theme)
                    .padding(self.density.card_padding())
                    .width(Length::Fill),
            );
        }
        line.into()
    }

    /// Linha com rótulo, barra proporcional e valor.
    pub(super) fn meter<'a, Message: 'a>(
        &self,
        label: String,
        value: String,
        share: f32,
        color: Color,
    ) -> Element<'a, Message> {
        column![
            row![
                container(self.body(label)).width(Length::Fill),
                self.muted(value),
            ]
            .align_y(Alignment::Center),
            estudy_ui_kit::widgets::progress_track(share, color, self.theme),
        ]
        .spacing(SPACE_1)
        .into()
    }

    /// Barras verticais com um rótulo embaixo de cada uma.
    pub(super) fn columns<'a, Message: 'a>(
        &self,
        values: &[u32],
        labels: Vec<String>,
    ) -> Element<'a, Message> {
        let peak = values.iter().copied().max().unwrap_or(0).max(1);
        let mut line = row![].spacing(SPACE_2).align_y(Alignment::End);
        for (value, label) in values.iter().zip(labels) {
            line = line.push(
                column![bar(*value, peak, self.theme), self.muted(label)]
                    .spacing(SPACE_1)
                    .align_x(Alignment::Center)
                    .width(Length::Fill),
            );
        }
        line.into()
    }

    /// Revisões que vencem nos próximos sete dias.
    pub(super) fn forecast<'a, Message: 'a>(
        &self,
        state: &StudiesState,
        today: NaiveDate,
    ) -> Element<'a, Message> {
        let dates = state
            .reviews
            .iter()
            .map(|r| r.due_date)
            .chain(state.flashcards.iter().map(|f| f.due_date));
        let counts = due_forecast(dates, today, 7);
        let labels = today
            .iter_days()
            .zip(&counts)
            .enumerate()
            .map(|(index, (day, count))| {
                let name = if index == 0 {
                    "hoje".to_string()
                } else {
                    day.format("%d/%m").to_string()
                };
                format!("{name} · {count}")
            })
            .collect();
        let body = self.columns(&counts, labels);
        self.section(Icon::Calendar, "Próximos 7 dias", Vec::new(), body)
    }

    /// Últimos registros, com a opção de apagar um feito por engano.
    pub(super) fn history<'a, Message: Clone + 'a>(
        &self,
        state: &StudiesState,
        today: NaiveDate,
        limit: usize,
    ) -> Element<'a, Message>
    where
        F: Fn(StudiesMessage) -> Message,
    {
        let mut recent: Vec<&StudySessionRecord> = state.sessions.iter().collect();
        recent.sort_by(|a, b| b.session_date.cmp(&a.session_date).then(b.id.cmp(&a.id)));
        let mut list = column![].spacing(SPACE_2);
        if recent.is_empty() {
            list = list.push(self.muted("O que você registrar aparece aqui."));
        }
        for session in recent.into_iter().take(limit) {
            let color = state
                .subjects
                .iter()
                .find(|s| s.id == session.subject_id)
                .map_or(self.theme.text_muted, |s| {
                    CategoryColor::from_index(s.color_index).solid(self.theme)
                });
            list = list.push(
                row![
                    color_dot(color),
                    column![
                        self.body(state.subject_name(&session.subject_id).to_string()),
                        self.muted(describe(session, today)),
                    ]
                    .width(Length::Fill),
                    self.trash(StudiesMessage::RemoveSession(session.id)),
                ]
                .spacing(SPACE_2)
                .align_y(Alignment::Center),
            );
        }
        self.section(Icon::Clock, "Registros recentes", Vec::new(), list)
    }
}

fn describe(session: &StudySessionRecord, today: NaiveDate) -> String {
    let when = match (today - session.session_date).num_days() {
        0 => "hoje".to_string(),
        1 => "ontem".to_string(),
        _ => session.session_date.format("%d/%m").to_string(),
    };
    let mut parts = vec![when];
    if session.duration_minutes > 0 {
        parts.push(hours(u32::from(session.duration_minutes)));
    }
    if session.questions_total > 0 {
        parts.push(format!(
            "{} de {} questões",
            session.questions_right, session.questions_total
        ));
    } else if session.modality != StudyModality::Theory {
        parts.push(session.modality.label().to_lowercase());
    }
    parts.join(" · ")
}

/// Barra de um valor; zero fica com um traço.
fn bar<'a, Message: 'a>(value: u32, peak: u32, theme: EstudyTheme) -> Element<'a, Message> {
    const HEIGHT: f32 = 48.0;
    let filled = (HEIGHT * ratio(value, peak)).max(3.0);
    let color = if value == 0 {
        theme.surface_soft
    } else {
        theme.accent
    };
    let block = container(space())
        .width(Length::Fill)
        .height(Length::Fixed(filled))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: 3.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        });
    column![space().height(Length::Fixed(HEIGHT - filled)), block].into()
}

pub(super) fn ratio(part: u32, total: u32) -> f32 {
    let narrow = |value: u32| f32::from(u16::try_from(value).unwrap_or(u16::MAX));
    narrow(part.min(total)) / narrow(total.max(1))
}

pub(super) fn hours(minutes: u32) -> String {
    match (minutes / 60, minutes % 60) {
        (0, m) => format!("{m} min"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h{m:02}"),
    }
}

/// Barra dividida entre acertos (verde) e erros (terracota).
pub(super) fn versus<'a, Message: 'a>(
    right: u32,
    wrong: u32,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let part = |count: u32, color: Color| {
        let portion = u16::try_from(count).unwrap_or(u16::MAX);
        container(space())
            .width(Length::FillPortion(portion))
            .height(Length::Fixed(6.0))
            .style(move |_| container::Style {
                background: Some(color.into()),
                border: Border {
                    radius: 3.0.into(),
                    ..Border::default()
                },
                ..container::Style::default()
            })
    };
    let mut bar = row![].spacing(2.0).width(Length::Fill);
    if right > 0 {
        bar = bar.push(part(right, theme.success));
    }
    if wrong > 0 {
        bar = bar.push(part(wrong, theme.danger));
    }
    bar.into()
}

/// Título de cartão no padrão da Início: ícone na cor do assunto, nome e contador.
pub(super) fn tile_heading<'a, Message: 'a>(
    icon: Icon,
    category: CategoryColor,
    title: &'static str,
    count: Option<usize>,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    let emblem = container(icon_svg(icon, 17.0, category.solid(theme)))
        .center_x(Length::Fixed(30.0))
        .center_y(Length::Fixed(30.0))
        .style(move |_| filled(category.chip(theme), RADIUS_CONTROL));
    let mut line = row![
        emblem,
        container(shaped_text(
            title,
            theme.fs(FONT_SIZE_MD),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ))
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    if let Some(count) = count {
        line = line.push(badge(
            count.to_string(),
            theme.text_muted,
            theme.surface_soft,
            theme,
        ));
    }
    line.into()
}

/// Etiqueta curta e arredondada.
pub(super) fn badge<'a, Message: 'a>(
    content: String,
    ink: Color,
    paint: Color,
    theme: EstudyTheme,
) -> Element<'a, Message> {
    container(shaped_text(
        content,
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        ink,
    ))
    .padding([2.0, SPACE_2])
    .style(move |_| filled(paint, RADIUS_CARD))
    .into()
}

/// Fundo liso de canto arredondado.
pub(super) fn filled(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(color.into()),
        border: Border {
            radius: radius.into(),
            ..Border::default()
        },
        ..container::Style::default()
    }
}
