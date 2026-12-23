//! Aba **Desempenho**: resumo do período, calendário de estudo, matérias e histórico.

use chrono::{Datelike, Days, NaiveDate};
use estudy_domain::{StudySessionRecord, StudySubject, study_streak, topic_score};
use estudy_ui_kit::widgets::{color_dot, pill_chip};
use estudy_ui_kit::{CategoryColor, EstudyTheme, Icon, SPACE_1, SPACE_2, SPACE_3};
use iced::widget::{column, container, row, space};
use iced::{Alignment, Border, Color, Element, Length};
use std::collections::{BTreeSet, HashMap};

use super::blocks::{Kit, hours, versus};
use super::state::{StatsRange, StudiesMessage, StudiesState};

/// Semanas desenhadas no calendário de estudo.
const HEAT_WEEKS: u64 = 16;

pub(super) fn view_stats<'a, Message, F>(
    state: &'a StudiesState,
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let since = state
        .stats_range
        .days()
        .and_then(|days| today.checked_sub_days(Days::new(days - 1)));
    let period: Vec<&StudySessionRecord> = state
        .sessions
        .iter()
        .filter(|s| since.is_none_or(|since| s.session_date >= since))
        .collect();

    let mut ranges = row![].spacing(SPACE_2);
    for range in StatsRange::ALL {
        ranges = ranges.push(pill_chip(
            range.label(),
            None,
            None,
            state.stats_range == range,
            kit.send(StudiesMessage::SetStatsRange(range)),
            kit.theme,
        ));
    }

    let main = vec![
        topics(state, &period, kit),
        calendar(state, today, kit),
        subjects(state, &period, today, kit),
    ];
    let side = vec![kit.forecast(state, today), kit.history(state, today, 8)];
    column![
        ranges,
        summary(state, &period, today, kit),
        kit.split(main, side)
    ]
    .spacing(kit.density.gap())
    .into()
}

/// Acertos e erros de cada assunto com questões no período ou já revisado.
fn topics<'a, Message, F>(
    state: &'a StudiesState,
    period: &[&StudySessionRecord],
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let sessions: Vec<StudySessionRecord> = period.iter().map(|s| (*s).clone()).collect();
    let mut list = column![].spacing(SPACE_3);
    let mut any = false;
    for topic in &state.topics {
        let (right, total) = topic_score(topic.id, &sessions);
        if total == 0 && topic.recalled + topic.forgot == 0 {
            continue;
        }
        any = true;
        let subject = state.subject_name(&topic.subject_id);
        let mut block = column![kit.body(format!("{} · {subject}", topic.title))].spacing(SPACE_2);
        if total > 0 {
            let wrong = total.saturating_sub(right);
            block = block
                .push(versus(right, wrong, kit.theme))
                .push(kit.muted(format!("acertos {right} · erros {wrong}")));
        }
        if topic.recalled + topic.forgot > 0 {
            block = block
                .push(versus(topic.recalled, topic.forgot, kit.theme))
                .push(kit.muted(format!(
                    "revisões: lembrou {} · esqueceu {}",
                    topic.recalled, topic.forgot
                )));
        }
        list = list.push(block);
    }
    if !any {
        list = list.push(kit.muted(
            "Registre questões com o assunto (12/15 cálculo integrais) ou revise para ver aqui.",
        ));
    }
    kit.section(
        Icon::Target,
        "Acertos e erros por assunto",
        Vec::new(),
        list,
    )
}

fn summary<'a, Message, F>(
    state: &'a StudiesState,
    period: &[&StudySessionRecord],
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let minutes: u32 = period.iter().map(|s| u32::from(s.duration_minutes)).sum();
    let days: BTreeSet<NaiveDate> = period.iter().map(|s| s.session_date).collect();
    let (right, total) = questions(period.iter().copied());
    let active = u32::try_from(days.len()).unwrap_or(u32::MAX);
    let average = minutes.checked_div(active).unwrap_or(0);
    kit.figures([
        ("estudados", hours(minutes)),
        ("dias com estudo", active.to_string()),
        ("por dia estudado", hours(average)),
        (
            "dias seguidos",
            study_streak(&state.sessions, today).to_string(),
        ),
        ("questões", total.to_string()),
        ("de acerto", accuracy(right, total)),
    ])
}

fn questions<'a>(sessions: impl Iterator<Item = &'a StudySessionRecord>) -> (u32, u32) {
    sessions.fold((0, 0), |(right, total), s| {
        (
            right + u32::from(s.questions_right),
            total + u32::from(s.questions_total),
        )
    })
}

fn accuracy(right: u32, total: u32) -> String {
    (right * 100)
        .checked_div(total)
        .map_or_else(|| "—".to_string(), |pct| format!("{pct}%"))
}

/// Uma coluna por semana, de segunda a domingo; cor mais forte, mais tempo.
fn calendar<'a, Message, F>(
    state: &'a StudiesState,
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let theme = kit.theme;
    let mut by_day: HashMap<NaiveDate, u32> = HashMap::new();
    for session in &state.sessions {
        *by_day.entry(session.session_date).or_insert(0) += u32::from(session.duration_minutes);
    }
    let monday = today.week(chrono::Weekday::Mon).first_day();
    let Some(start) = monday.checked_sub_days(Days::new((HEAT_WEEKS - 1) * 7)) else {
        return space().into();
    };
    let mut grid = row![].spacing(SPACE_1);
    let mut days = start.iter_days();
    for week in 0..HEAT_WEEKS {
        let mut cells = column![].spacing(SPACE_1).width(Length::Fill);
        for day in days.by_ref().take(7) {
            let minutes = by_day.get(&day).copied().unwrap_or(0);
            cells = cells.push(cell(heat(minutes, day > today, theme)));
        }
        let first = start.checked_add_days(Days::new(week * 7));
        grid = grid.push(
            cells
                .push(kit.muted(month_label(first)))
                .align_x(Alignment::Center),
        );
    }
    let body = column![grid, legend(kit)].spacing(SPACE_3);
    kit.section(Icon::Flame, "Últimas 16 semanas", Vec::new(), body)
}

/// Nome do mês na primeira semana dele; vazio nas demais.
fn month_label(monday: Option<NaiveDate>) -> &'static str {
    const MONTHS: [&str; 12] = [
        "jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez",
    ];
    monday
        .filter(|d| d.day() <= 7)
        .and_then(|d| MONTHS.get(d.month0() as usize))
        .copied()
        .unwrap_or_default()
}

/// Escala de cores e a ordem dos dias da grade.
fn legend<'a, Message, F>(kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let theme = kit.theme;
    let mut scale = row![kit.muted("Menos")]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
    for minutes in [0, 30, 60, 120, 121] {
        let tone = container(cell(heat(minutes, false, theme))).width(Length::Fixed(14.0));
        scale = scale.push(tone);
    }
    row![
        scale.push(kit.muted("Mais")),
        space().width(Length::Fill),
        kit.muted("Segunda em cima, domingo embaixo"),
    ]
    .align_y(Alignment::Center)
    .into()
}

/// Tons opacos entre o fundo suave e o destaque: transparência lavava a cor.
fn heat(minutes: u32, future: bool, theme: EstudyTheme) -> Color {
    if future {
        return Color::TRANSPARENT;
    }
    let share = match minutes {
        0 => return theme.surface_soft,
        1..=30 => 0.3,
        31..=60 => 0.52,
        61..=120 => 0.76,
        _ => 1.0,
    };
    let mix = |from: f32, to: f32| from + (to - from) * share;
    let (low, high) = (theme.surface_soft, theme.accent);
    Color {
        r: mix(low.r, high.r),
        g: mix(low.g, high.g),
        b: mix(low.b, high.b),
        ..high
    }
}

fn cell<'a, Message: 'a>(color: Color) -> Element<'a, Message> {
    container(space())
        .width(Length::Fill)
        .height(Length::Fixed(14.0))
        .style(move |_| container::Style {
            background: Some(color.into()),
            border: Border {
                radius: 3.0.into(),
                ..Border::default()
            },
            ..container::Style::default()
        })
        .into()
}

fn subjects<'a, Message, F>(
    state: &'a StudiesState,
    period: &[&StudySessionRecord],
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let peak = state
        .subjects
        .iter()
        .map(|s| minutes_of(period, s))
        .max()
        .unwrap_or(0);
    let mut body = column![].spacing(SPACE_3);
    for subject in &state.subjects {
        let color = CategoryColor::from_index(subject.color_index).solid(kit.theme);
        let minutes = minutes_of(period, subject);
        let meter = kit.meter(
            subject.name.clone(),
            hours(minutes),
            super::blocks::ratio(minutes, peak),
            color,
        );
        body = body.push(
            column![
                row![color_dot(color), meter]
                    .spacing(SPACE_2)
                    .align_y(Alignment::Center),
                kit.muted(details(state, period, subject, today)),
            ]
            .spacing(SPACE_1),
        );
    }
    kit.section(Icon::BarChart3, "Por matéria", Vec::new(), body)
}

fn minutes_of(period: &[&StudySessionRecord], subject: &StudySubject) -> u32 {
    period
        .iter()
        .filter(|s| s.subject_id == subject.id)
        .map(|s| u32::from(s.duration_minutes))
        .sum()
}

fn details(
    state: &StudiesState,
    period: &[&StudySessionRecord],
    subject: &StudySubject,
    today: NaiveDate,
) -> String {
    let own = period
        .iter()
        .copied()
        .filter(|s| s.subject_id == subject.id);
    let (right, total) = questions(own);
    let due = state
        .reviews
        .iter()
        .filter(|r| r.subject_id == subject.id && r.due_date <= today)
        .count();
    let cards = state
        .flashcards
        .iter()
        .filter(|f| f.subject_id == subject.id)
        .count();
    let errors = state
        .error_notes
        .iter()
        .filter(|e| e.subject_id == subject.id)
        .count();
    let count =
        |n: usize, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let mut line = format!(
        "{} de acerto em {} · {due} a revisar · {} · {}",
        accuracy(right, total),
        count(total as usize, "questão", "questões"),
        count(cards, "cartão", "cartões"),
        count(errors, "erro", "erros")
    );
    if let Some(exam) = subject.exam_date.filter(|date| *date >= today) {
        line = format!("{line} · prova {}", exam.format("%d/%m"));
    }
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use estudy_ui_kit::{ThemeMode, ThemePreset};

    #[test]
    fn calendar_names_the_month_only_on_its_first_week() {
        let day = |d| NaiveDate::from_ymd_opt(2026, 12, d);
        assert_eq!(month_label(day(7)), "dez");
        assert_eq!(month_label(day(14)), "");
        assert_eq!(month_label(None), "");
    }

    #[test]
    fn calendar_tones_are_opaque_and_change_with_time_studied() {
        let theme = EstudyTheme::resolve(ThemePreset::OlivaOrganico, ThemeMode::Light);
        let tones: Vec<Color> = [0, 20, 45, 90, 200]
            .iter()
            .map(|m| heat(*m, false, theme))
            .collect();
        assert!(tones.iter().all(|c| (c.a - 1.0).abs() < f32::EPSILON));
        assert!(tones.windows(2).all(|pair| pair[0] != pair[1]));
    }
}
