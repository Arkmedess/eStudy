//! Hábitos prontos para começar e o desenho que combina com cada nome.

use estudy_domain::normalize;
use estudy_ui_kit::Icon;

use super::state::HabitsState;

/// Um hábito sugerido, com tudo que ele precisa para ser criado em um clique.
pub(super) struct Idea {
    pub(super) title: &'static str,
    pub(super) detail: &'static str,
    /// Posição em `CategoryColor::ALL`.
    pub(super) color_index: usize,
    pub(super) weekly_goal: u8,
}

const fn idea(
    title: &'static str,
    detail: &'static str,
    color_index: usize,
    weekly_goal: u8,
) -> Idea {
    Idea {
        title,
        detail,
        color_index,
        weekly_goal,
    }
}

pub(super) const IDEAS: [Idea; 8] = [
    idea("Ler", "10 páginas", 3, 7),
    idea("Estudar", "um bloco por dia", 4, 5),
    idea("Academia", "treino", 0, 3),
    idea("Beber água", "2 litros", 2, 7),
    idea("Inglês", "15 minutos", 2, 5),
    idea("Dormir cedo", "antes das 23h", 4, 5),
    idea("Tocar violão", "20 minutos", 6, 3),
    idea("Caminhar", "30 minutos", 5, 4),
];

/// Começos de palavra que dizem o que é o hábito. O idioma vem antes de `estudar`.
const WORDS: [(Icon, &[&str]); 17] = [
    (
        Icon::Globe,
        &[
            "ingles", "espanhol", "frances", "alemao", "japones", "idioma",
        ],
    ),
    (Icon::Layers, &["revis", "flashcard", "cartoes"]),
    (Icon::BookOpen, &["ler", "leitura", "livro"]),
    (Icon::GraduationCap, &["estud", "aula"]),
    (
        Icon::Dumbbell,
        &["academia", "trein", "muscul", "malhar", "corr", "nada"],
    ),
    (Icon::Droplets, &["agua"]),
    (Icon::Moon, &["dormir", "sono", "deitar"]),
    (
        Icon::Music,
        &["viol", "piano", "guitarra", "music", "cantar"],
    ),
    (Icon::Heart, &["caminh", "medit", "along", "yoga", "saude"]),
    (Icon::Pencil, &["escrev", "diario", "desenh"]),
    (Icon::PiggyBank, &["econom", "poupar", "guardar"]),
    (Icon::Utensils, &["comer", "cozinh", "almoc", "fruta"]),
    (Icon::Code2, &["program", "codig"]),
    (Icon::Pill, &["remedio", "vitamina"]),
    (Icon::Home, &["arrum", "limp", "faxina", "casa"]),
    (Icon::Sun, &["acordar", "sol"]),
    (Icon::Smartphone, &["celular", "redes"]),
];

/// Ícone pelo nome; sem palavra conhecida, um broto.
pub(super) fn icon_for(title: &str) -> Icon {
    let title = normalize(title);
    let said = |stems: &[&str]| {
        let mut words = title.split_whitespace();
        words.any(|word| stems.iter().any(|stem| word.starts_with(stem)))
    };
    let known = WORDS.iter().find(|(_, stems)| said(stems));
    known.map_or(Icon::Sprout, |(icon, _)| *icon)
}

/// Sugestões que ainda não têm um hábito parecido, com a posição de cada uma.
pub(super) fn missing(state: &HabitsState) -> impl Iterator<Item = (usize, &'static Idea)> + '_ {
    IDEAS.iter().enumerate().filter(|(_, idea)| {
        let icon = icon_for(idea.title);
        !state.habits.iter().any(|h| icon_for(&h.title) == icon)
    })
}

#[cfg(test)]
mod tests {
    use super::{IDEAS, icon_for, missing};
    use crate::features::habits::state::{HabitsMessage, HabitsState};
    use chrono::NaiveDate;
    use estudy_ui_kit::Icon;

    #[test]
    fn the_name_picks_the_drawing() {
        assert_eq!(icon_for("Estudar Inglês"), Icon::Globe);
        assert_eq!(icon_for("Estudar"), Icon::GraduationCap);
        assert_eq!(icon_for("Beber água"), Icon::Droplets);
        assert_eq!(icon_for("Regar plantas"), Icon::Sprout);
        assert!(
            IDEAS
                .iter()
                .all(|idea| icon_for(idea.title) != Icon::Sprout)
        );
    }

    #[test]
    fn an_idea_leaves_the_list_once_there_is_a_habit_like_it() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap_or_default();
        let mut state = HabitsState::empty(today);
        assert_eq!(missing(&state).count(), IDEAS.len());
        state.update(HabitsMessage::NewTitleChanged("Leitura".to_string()));
        state.update(HabitsMessage::CreateHabit);
        assert!(missing(&state).all(|(_, idea)| idea.title != "Ler"));
        assert_eq!(missing(&state).count(), IDEAS.len() - 1);
    }
}
