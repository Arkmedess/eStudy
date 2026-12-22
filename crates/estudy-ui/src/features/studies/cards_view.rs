//! Aba **Cartões**: praticar, ver o baralho, corrigir e cadastrar um ou vários.

use chrono::NaiveDate;
use estudy_domain::{Flashcard, RecallRating};
use estudy_ui_kit::widgets::{card, shaped_text};
use estudy_ui_kit::{
    ActionKind, EstudyTheme, FONT_SANS, FONT_SANS_SEMIBOLD, FONT_SIZE_BASE, FONT_SIZE_LG,
    FONT_SIZE_SM, INSET_CARD, Icon, SPACE_1, SPACE_2, SPACE_3,
};
use iced::widget::{button, column, row, text_editor};
use iced::{Alignment, Element, Length};

use super::blocks::Kit;
use super::state::{StudiesMessage, StudiesState};

/// A partir deste intervalo o cartão é considerado firme na memória.
const FIRM_DAYS: u16 = 21;

pub(super) fn view_cards<'a, Message, F>(
    state: &'a StudiesState,
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let subject = state.active_subject().map(|s| s.id);
    let deck: Vec<&Flashcard> = state
        .flashcards
        .iter()
        .filter(|f| Some(f.subject_id) == subject)
        .collect();
    let selected = state
        .selected_flashcard_id
        .and_then(|id| deck.iter().copied().find(|f| f.id == id))
        .or_else(|| deck.iter().copied().find(|f| f.due_date <= today))
        .or_else(|| deck.first().copied());

    let due = deck.iter().filter(|f| f.due_date <= today).count();
    let firm = deck.iter().filter(|f| f.interval_days >= FIRM_DAYS).count();
    let lapses: u32 = deck.iter().map(|f| f.lapses).sum();
    let figures = kit.figures([
        ("cartões", deck.len().to_string()),
        ("para hoje", due.to_string()),
        ("firmes", firm.to_string()),
        ("esquecidos", lapses.to_string()),
    ]);

    let mut main = vec![
        stage(state, selected, kit),
        deck_list(&deck, selected, today, kit),
    ];
    let mut side = vec![figures, new_card(state, kit), bulk(state, kit)];
    if let Some(card) = selected {
        main.insert(1, editor(card, kit));
    }
    // Sem cartões, o cadastro vem primeiro.
    if deck.is_empty() {
        main = vec![new_card(state, kit), bulk(state, kit)];
        side = vec![figures_placeholder(kit)];
    }
    kit.split(main, side)
}

fn figures_placeholder<'a, Message, F>(kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
{
    let body = column![
        kit.body("Pergunta de um lado, resposta do outro."),
        kit.muted(
            "Cada cartão volta sozinho na revisão: mais cedo se você errar, mais tarde se acertar."
        ),
    ]
    .spacing(SPACE_2);
    kit.section(Icon::Brain, "Como funciona", Vec::new(), body)
}

fn stage<'a, Message, F>(
    state: &'a StudiesState,
    selected: Option<&'a Flashcard>,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let theme = kit.theme;
    let Some(active) = selected else {
        return kit.muted("Nenhum cartão nesta matéria.");
    };
    let mut body = column![
        kit.muted(format!(
            "intervalo de {}d · visto {}x · esquecido {}x",
            active.interval_days, active.reps, active.lapses
        )),
        shaped_text(
            active.front_md.as_str(),
            theme.fs(FONT_SIZE_LG),
            FONT_SANS_SEMIBOLD,
            theme.text_primary,
        ),
    ]
    .spacing(SPACE_3);
    if state.flashcard_revealed {
        body = body.push(shaped_text(
            active.back_md.as_str(),
            theme.fs(FONT_SIZE_BASE),
            FONT_SANS,
            theme.text_primary,
        ));
        let mut ratings = row![].spacing(SPACE_2);
        for rating in RecallRating::ALL {
            ratings = ratings.push(kit.button(
                rating.label(),
                ActionKind::Secondary,
                StudiesMessage::RateActiveFlashcard(rating),
            ));
        }
        body = body.push(ratings.wrap());
    } else {
        body = body.push(kit.button(
            "Ver resposta",
            ActionKind::Primary,
            StudiesMessage::FlipFlashcard,
        ));
    }
    card(body, theme)
        .padding(kit.density.card_padding())
        .width(Length::Fill)
        .into()
}

fn status(card: &Flashcard, today: NaiveDate) -> String {
    match (card.due_date - today).num_days() {
        ..=0 => "para hoje".to_string(),
        1 => "amanhã".to_string(),
        days => format!("em {days}d"),
    }
}

fn deck_list<'a, Message, F>(
    deck: &[&'a Flashcard],
    selected: Option<&Flashcard>,
    today: NaiveDate,
    kit: &Kit<F>,
) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let theme: EstudyTheme = kit.theme;
    let mut list = column![].spacing(SPACE_1);
    for card in deck.iter().copied() {
        let active = selected.is_some_and(|s| s.id == card.id);
        let face = row![
            column![
                kit.body(card.front_md.clone()),
                kit.muted(card.back_md.clone()),
            ]
            .spacing(SPACE_1)
            .width(Length::Fill),
            kit.muted(status(card, today)),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center);
        let open = button(face)
            .on_press(kit.send(StudiesMessage::SelectFlashcard(card.id)))
            .padding(INSET_CARD)
            .width(Length::Fill)
            .style(move |_, status| {
                if active {
                    theme.ghost_button_style(status)
                } else {
                    theme.subtle_button_style(status)
                }
            });
        list = list.push(
            row![open, kit.trash(StudiesMessage::RemoveFlashcard(card.id))]
                .spacing(SPACE_1)
                .align_y(Alignment::Center),
        );
    }
    kit.section(Icon::Brain, "Baralho da matéria", Vec::new(), list)
}

fn new_card<'a, Message, F>(state: &'a StudiesState, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let body = column![
        kit.input(
            "Pergunta",
            &state.new_flashcard_front,
            StudiesMessage::NewFlashcardFrontChanged,
            None,
        ),
        kit.input(
            "Resposta (Enter salva)",
            &state.new_flashcard_back,
            StudiesMessage::NewFlashcardBackChanged,
            Some(StudiesMessage::CreateFlashcard),
        ),
    ]
    .spacing(SPACE_2);
    let add = kit.button(
        "Adicionar",
        ActionKind::Primary,
        StudiesMessage::CreateFlashcard,
    );
    kit.section(Icon::Plus, "Novo cartão", vec![add], body)
}

fn bulk<'a, Message, F>(state: &'a StudiesState, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let theme = kit.theme;
    let map = kit.map.clone();
    let editor = text_editor(&state.bulk_cards)
        .placeholder("Cole uma lista, um por linha:\npergunta ; resposta")
        .on_action(move |action| map(StudiesMessage::BulkCardsAction(action)))
        .height(Length::Fixed(96.0))
        .padding(SPACE_3)
        .size(theme.fs(FONT_SIZE_SM))
        .font(FONT_SANS)
        .style(move |_, status| {
            let input = theme.soft_input_style(iced::widget::text_input::Status::Active);
            let mut style = text_editor::default(&iced::Theme::Light, status);
            style.background = input.background;
            style.border = input.border;
            style.placeholder = input.placeholder;
            style.value = input.value;
            style.selection = input.selection;
            style
        });
    let ready = state.bulk_card_pairs().len();
    let hint = match ready {
        0 => "Só entram as linhas com pergunta e resposta.".to_string(),
        1 => "1 cartão pronto para criar.".to_string(),
        n => format!("{n} cartões prontos para criar."),
    };
    let add = kit.button(
        "Criar todos",
        ActionKind::Secondary,
        StudiesMessage::CreateBulkCards,
    );
    let body = column![editor, kit.muted(hint)].spacing(SPACE_2);
    kit.section(Icon::Plus, "Vários de uma vez", vec![add], body)
}

fn editor<'a, Message, F>(card: &'a Flashcard, kit: &Kit<F>) -> Element<'a, Message>
where
    Message: Clone + 'a,
    F: Fn(StudiesMessage) -> Message + Clone + 'a,
{
    let id = card.id;
    let body = column![
        kit.input(
            "Pergunta",
            &card.front_md,
            move |text| StudiesMessage::EditCardFront(id, text),
            None,
        ),
        kit.input(
            "Resposta",
            &card.back_md,
            move |text| StudiesMessage::EditCardBack(id, text),
            None,
        ),
        kit.muted("As mudanças são salvas enquanto você digita."),
    ]
    .spacing(SPACE_2);
    kit.section(
        Icon::Pencil,
        "Corrigir o cartão selecionado",
        Vec::new(),
        body,
    )
}
