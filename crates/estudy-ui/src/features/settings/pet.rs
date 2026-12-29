//! O pet da pessoa: nome, aparência, lugares em que aparece e o laço, que só cresce.

use chrono::NaiveDate;
use estudy_ui_kit::{Companion, Neckwear, PetCoat, PetPlace};

/// Maior nome aceito.
const NAME_LIMIT: usize = 16;
/// Pontos em que cada fase do laço começa.
const BOND: [(u32, &str); 5] = [
    (0, "Recém-chegado"),
    (15, "Curioso"),
    (45, "Companheiro"),
    (120, "Inseparável"),
    (300, "Da família"),
];

/// Escolhas da aba `Pet`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PetMessage {
    /// Nome digitado.
    Rename(String),
    /// Bicho e pelagem.
    SetCoat(PetCoat),
    /// O que ele usa no pescoço.
    SetNeck(Neckwear),
    /// Põe ou tira os óculos.
    SetGlasses(bool),
    /// Põe ou tira a coroa de vaga-lumes.
    SetWreath(bool),
    /// Mostra ou esconde o pet no app inteiro.
    SetShown(bool),
    /// Mostra ou esconde o pet num lugar.
    SetPlace(PetPlace, bool),
}

/// O pet gravado nas preferências.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PetPrefs {
    /// Nome dado pela pessoa.
    pub name: String,
    /// Aparência e lugares escolhidos.
    pub choice: Companion,
    /// `false` esconde o pet sem perder as escolhas.
    pub shown: bool,
    /// Pontos do laço.
    pub bond: u32,
    /// Primeiro dia juntos.
    pub since: Option<NaiveDate>,
}

impl Default for PetPrefs {
    fn default() -> Self {
        Self {
            name: "Mochi".to_string(),
            choice: Companion::EVERYWHERE,
            shown: true,
            bond: 0,
            since: None,
        }
    }
}

impl PetPrefs {
    /// O que o tema leva para as telas.
    #[must_use]
    pub const fn companion(&self) -> Companion {
        if self.shown {
            self.choice
        } else {
            self.choice.away()
        }
    }

    /// Nome para exibir enquanto o campo está vazio.
    #[must_use]
    pub fn display_name(&self) -> &str {
        let name = self.name.trim();
        if name.is_empty() { "Mochi" } else { name }
    }

    /// Fase do laço e quanto falta para a próxima (`0..=1`).
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn bond_stage(&self) -> (&'static str, f32) {
        let at = BOND.iter().rposition(|(from, _)| self.bond >= *from);
        let (from, name) = BOND[at.unwrap_or(0)];
        let ratio = BOND.get(at.unwrap_or(0) + 1).map_or(1.0, |(next, _)| {
            (self.bond - from) as f32 / (next - from) as f32
        });
        (name, ratio)
    }

    /// Aproxima os dois; não há como perder o que já foi feito.
    pub const fn warm(&mut self, points: u32) {
        self.bond = self.bond.saturating_add(points);
    }

    /// Aplica uma escolha.
    pub fn apply(&mut self, message: PetMessage) {
        match message {
            PetMessage::Rename(name) => {
                self.name = name
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(NAME_LIMIT)
                    .collect();
            }
            PetMessage::SetCoat(coat) => self.choice.look.coat = coat,
            PetMessage::SetNeck(neck) => self.choice.look.neck = neck,
            PetMessage::SetGlasses(on) => self.choice.look.glasses = on,
            PetMessage::SetWreath(on) => self.choice.look.wreath = on,
            PetMessage::SetShown(on) => self.shown = on,
            PetMessage::SetPlace(place, on) => self.choice = self.choice.with(place, on),
        }
    }

    /// Formato `chave=valor` por linha.
    #[must_use]
    pub fn to_text(&self) -> String {
        let look = self.choice.look;
        let places: Vec<_> = PetPlace::ALL
            .into_iter()
            .filter(|place| self.choice.at(*place).is_some())
            .map(PetPlace::key)
            .collect();
        format!(
            "name={}\ncoat={}\nneck={}\nglasses={}\nwreath={}\nshown={}\nplaces={}\ngarden={}\nbond={}\nsince={}\n",
            self.display_name(),
            look.coat.key(),
            look.neck.key(),
            look.glasses,
            look.wreath,
            self.shown,
            places.join(","),
            self.choice.at(PetPlace::Garden).is_some(),
            self.bond,
            self.since.map(|day| day.to_string()).unwrap_or_default(),
        )
    }

    /// Lê o formato de [`Self::to_text`]; linhas desconhecidas ou inválidas são ignoradas.
    #[must_use]
    pub fn from_text(text: &str) -> Self {
        let mut pet = Self::default();
        for (key, value) in text.lines().filter_map(|line| line.split_once('=')) {
            match key {
                "name" => pet.apply(PetMessage::Rename(value.to_string())),
                "coat" => {
                    if let Some(coat) = PetCoat::ALL.into_iter().find(|c| c.key() == value) {
                        pet.choice.look.coat = coat;
                    }
                }
                "neck" => {
                    if let Some(neck) = Neckwear::ALL.into_iter().find(|n| n.key() == value) {
                        pet.choice.look.neck = neck;
                    }
                }
                "glasses" => pet.choice.look.glasses = value == "true",
                "wreath" => pet.choice.look.wreath = value == "true",
                "shown" => pet.shown = value != "false",
                "places" => {
                    // Lista gravada antes do Jardim não fala dele: vale o padrão.
                    let older = PetPlace::ALL.into_iter().filter(|p| *p != PetPlace::Garden);
                    for place in older {
                        let on = value.split(',').any(|known| known == place.key());
                        pet.choice = pet.choice.with(place, on);
                    }
                }
                "garden" => pet.choice = pet.choice.with(PetPlace::Garden, value == "true"),
                "bond" => pet.bond = value.parse().unwrap_or(0),
                "since" => pet.since = value.parse().ok(),
                _ => {}
            }
        }
        pet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn choices_are_read_back() {
        let mut pet = PetPrefs::default();
        for message in [
            PetMessage::Rename("Pipoca".to_string()),
            PetMessage::SetCoat(PetCoat::Tuxedo),
            PetMessage::SetNeck(Neckwear::Scarf),
            PetMessage::SetGlasses(true),
            PetMessage::SetPlace(PetPlace::Focus, false),
            PetMessage::SetPlace(PetPlace::Garden, false),
            PetMessage::SetShown(false),
        ] {
            pet.apply(message);
        }
        pet.warm(20);
        pet.since = NaiveDate::from_ymd_opt(2026, 12, 23);

        assert_eq!(PetPrefs::from_text(&pet.to_text()), pet);
    }

    #[test]
    fn every_pet_is_saved_by_a_stable_key() {
        for (key, coat) in [
            ("tuxedo", PetCoat::Tuxedo),
            ("gato_preto", PetCoat::Black),
            ("cachorro", PetCoat::Dog),
            ("coelho", PetCoat::Rabbit),
            ("capivara", PetCoat::Capybara),
            ("siames", PetCoat::Siamese),
            ("raposa", PetCoat::Fox),
            ("pinguim", PetCoat::Penguin),
            ("calopsita", PetCoat::Cockatiel),
            ("cometa", PetCoat::Comet),
            ("axolote", PetCoat::Axolotl),
        ] {
            let pet = PetPrefs::from_text(&format!("coat={key}\n"));
            assert_eq!(pet.choice.look.coat, coat);
            assert_eq!(PetPrefs::from_text(&pet.to_text()), pet);
        }
    }

    #[test]
    fn a_pet_saved_before_the_garden_shows_up_there() {
        let pet = PetPrefs::from_text("shown=true\nplaces=home,focus\n");
        assert!(pet.companion().at(PetPlace::Garden).is_some());
        assert_eq!(pet.companion().at(PetPlace::Shelf), None);
    }

    #[test]
    fn hiding_the_pet_keeps_the_places_chosen() {
        let mut pet = PetPrefs::default();
        pet.apply(PetMessage::SetPlace(PetPlace::Shelf, false));
        pet.apply(PetMessage::SetShown(false));
        assert_eq!(pet.companion().at(PetPlace::Home), None);

        pet.apply(PetMessage::SetShown(true));
        assert!(pet.companion().at(PetPlace::Home).is_some());
        assert_eq!(pet.companion().at(PetPlace::Shelf), None);
    }

    #[test]
    fn bond_moves_through_the_stages_and_stops_at_the_last() {
        let mut pet = PetPrefs::default();
        assert_eq!(pet.bond_stage(), ("Recém-chegado", 0.0));
        pet.warm(30);
        assert_eq!(pet.bond_stage(), ("Curioso", 0.5));
        pet.warm(u32::MAX);
        assert_eq!(pet.bond_stage(), ("Da família", 1.0));
    }

    #[test]
    fn empty_name_goes_back_to_the_first_one() {
        let mut pet = PetPrefs::default();
        pet.apply(PetMessage::Rename("  ".to_string()));
        assert_eq!(pet.display_name(), "Mochi");
        assert_eq!(PetPrefs::from_text(&pet.to_text()).name, "Mochi");
    }

    #[test]
    fn broken_text_falls_back_to_defaults() {
        let read = PetPrefs::from_text("coat=dragao\nneck=\nlixo\nbond=muitos");
        assert_eq!(read, PetPrefs::default());
    }
}
