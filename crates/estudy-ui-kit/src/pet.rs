//! O pet do app: um SVG montado por bicho, acessórios e pose.
//!
//! Cada bicho é um molde (`parts::Build`) com as suas cores; as poses são as mesmas para todos.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex, PoisonError};

use estudy_domain::{Headwear, Rarity};
use iced::widget::svg;
use iced::{Element, Length};

use self::parts::{Build, Fur, Pet};
use crate::pet_motion::Moment;

mod axolotl;
mod capybara;
mod cat;
mod cockatiel;
mod comet;
mod dog;
mod fox;
mod hats;
mod legs;
mod lion;
mod nebula;
mod panda;
mod parts;
mod penguin;
mod poses;
mod rabbit;

/// Desenhos guardados; além disso o cofre recomeça, para trocas de roupa não acumularem memória.
const KEPT: usize = 96;

/// Quem é o pet: um gato, pela pelagem, ou outro bicho.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum PetCoat {
    /// Branco com manchas laranja e escura.
    #[default]
    Calico,
    /// Laranja rajado.
    Ginger,
    /// Preto de peito branco.
    Tuxedo,
    /// Cinza rajado.
    Gray,
    /// Gato todo preto, de olhos claros.
    Black,
    /// Cachorro caramelo.
    Dog,
    /// Coelho.
    Rabbit,
    /// Capivara.
    Capybara,
    /// Gato siamês, de máscara escura e olhos azuis.
    Siamese,
    /// Raposa.
    Fox,
    /// Pinguim de cachecol.
    Penguin,
    /// Urso-panda.
    Panda,
    /// Calopsita.
    Cockatiel,
    /// Leão.
    Lion,
    /// Cometa, o cão de rastro dourado.
    Comet,
    /// Nébula, a criatura de nuvem.
    Nebula,
    /// Axolote.
    Axolotl,
}

/// O que ele usa no pescoço.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum Neckwear {
    /// Nada.
    Bare,
    /// Coleira com guizo.
    #[default]
    Collar,
    /// Gravata-borboleta.
    Bow,
    /// Cachecol.
    Scarf,
    /// Lenço de pontas.
    Bandana,
    /// Colar de flores.
    Flowers,
    /// Corrente com uma lua e uma estrela.
    Moon,
    /// Gola de marinheiro com âncora.
    Sailor,
}

/// Aparência completa do pet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PetLook {
    /// Bicho e pelagem.
    pub coat: PetCoat,
    /// Pescoço.
    pub neck: Neckwear,
    /// Óculos de leitura.
    pub glasses: bool,
    /// Coroa de galhos com vaga-lumes; esconde o chapéu.
    pub wreath: bool,
    /// Item ganho em Conquistas.
    pub head: Option<Headwear>,
    /// Fica parado: animações desligadas.
    pub still: bool,
}

/// O que o pet está fazendo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PetPose {
    /// Sentado.
    Sit,
    /// Sentado numa borda, com as patas para fora.
    Ledge,
    /// Na borda, olhando para o ponteiro.
    LedgeLook,
    /// Lendo.
    Read,
    /// Dormindo.
    Sleep,
    /// Dormindo na almofada.
    Nap,
    /// Comemorando.
    Cheer,
    /// Bocejando.
    Yawn,
    /// Sentado, olhando para o lado.
    Look,
    /// Só a cabeça e as patas.
    Peek,
    /// Andando, de lado.
    Walk,
}

/// Onde o pet pode aparecer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PetPlace {
    /// Na borda da faixa da Início.
    Home,
    /// Na estante da Leitura.
    Shelf,
    /// Ao lado do relógio de foco.
    Focus,
    /// Sobre o aviso do que foi concluído.
    Cheer,
    /// Em telas sem nada.
    Empty,
    /// No Jardim, andando entre os canteiros.
    Garden,
}

/// O pet e os lugares em que ele aparece; viaja dentro do tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Companion {
    /// Aparência.
    pub look: PetLook,
    places: u8,
}

impl Default for Companion {
    fn default() -> Self {
        Self::EVERYWHERE
    }
}

impl Companion {
    /// O gato tricolor de coleira, em todos os lugares.
    pub const EVERYWHERE: Self = Self {
        look: PetLook {
            coat: PetCoat::Calico,
            neck: Neckwear::Collar,
            glasses: false,
            wreath: false,
            head: None,
            still: false,
        },
        places: u8::MAX,
    };

    /// A aparência dele naquele lugar; `None` se a pessoa o tirou de lá.
    #[must_use]
    pub const fn at(self, place: PetPlace) -> Option<PetLook> {
        if self.places & place.bit() == 0 {
            None
        } else {
            Some(self.look)
        }
    }

    /// Põe ou tira o pet de um lugar.
    #[must_use]
    pub const fn with(mut self, place: PetPlace, shown: bool) -> Self {
        if shown {
            self.places |= place.bit();
        } else {
            self.places &= !place.bit();
        }
        self
    }

    /// Liga ou desliga os movimentos.
    #[must_use]
    pub const fn moving(mut self, moving: bool) -> Self {
        self.look.still = !moving;
        self
    }

    /// Tira o pet do app.
    #[must_use]
    pub const fn away(mut self) -> Self {
        self.places = 0;
        self
    }
}

impl PetPlace {
    /// Todos os lugares, na ordem das opções.
    pub const ALL: [Self; 6] = [
        Self::Home,
        Self::Shelf,
        Self::Focus,
        Self::Cheer,
        Self::Garden,
        Self::Empty,
    ];

    const fn bit(self) -> u8 {
        1 << self as u8
    }

    /// Chave gravada nas preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Shelf => "shelf",
            Self::Focus => "focus",
            Self::Cheer => "cheer",
            Self::Empty => "empty",
            Self::Garden => "garden",
        }
    }

    /// Nome e o que ele faz ali.
    #[must_use]
    pub const fn label(self) -> (&'static str, &'static str) {
        match self {
            Self::Home => ("Início", "Sentado na borda da faixa"),
            Self::Shelf => ("Leitura", "Lendo na estante"),
            Self::Focus => ("Foco", "Dormindo ao lado do relógio"),
            Self::Cheer => ("Tarefa concluída", "Comemora em cima do aviso"),
            Self::Garden => ("Jardim", "Vai até a planta que você toca"),
            Self::Empty => ("Telas vazias", "Espia quando não há nada"),
        }
    }
}

impl PetLook {
    /// Do que ele se movimenta de especial: do bicho ou da coroa, o que for mais raro.
    pub(crate) const fn rarity(self) -> Rarity {
        match self.coat.rarity() {
            Rarity::Common if self.wreath => Rarity::Rare,
            rarity => rarity,
        }
    }
}

impl PetCoat {
    /// Todos os bichos, na ordem das opções.
    pub const ALL: [Self; 17] = [
        Self::Calico,
        Self::Ginger,
        Self::Tuxedo,
        Self::Gray,
        Self::Black,
        Self::Siamese,
        Self::Dog,
        Self::Rabbit,
        Self::Capybara,
        Self::Fox,
        Self::Penguin,
        Self::Panda,
        Self::Cockatiel,
        Self::Lion,
        Self::Comet,
        Self::Nebula,
        Self::Axolotl,
    ];

    /// Identificador estável, gravado nas preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Calico => "calico",
            Self::Ginger => "ginger",
            Self::Tuxedo => "tuxedo",
            Self::Gray => "gray",
            Self::Black => "gato_preto",
            Self::Dog => "cachorro",
            Self::Rabbit => "coelho",
            Self::Capybara => "capivara",
            Self::Siamese => "siames",
            Self::Fox => "raposa",
            Self::Penguin => "pinguim",
            Self::Panda => "panda",
            Self::Cockatiel => "calopsita",
            Self::Lion => "leao",
            Self::Comet => "cometa",
            Self::Nebula => "nebula",
            Self::Axolotl => "axolote",
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Calico => "Tricolor",
            Self::Ginger => "Mel",
            Self::Tuxedo => "Nanquim",
            Self::Gray => "Fumaça",
            Self::Black => "Gato preto",
            Self::Dog => "Cachorro",
            Self::Rabbit => "Coelho",
            Self::Capybara => "Capivara",
            Self::Siamese => "Siamês",
            Self::Fox => "Raposa",
            Self::Penguin => "Pinguim",
            Self::Panda => "Panda",
            Self::Cockatiel => "Calopsita",
            Self::Lion => "Leão",
            Self::Comet => "Cometa",
            Self::Nebula => "Nébula",
            Self::Axolotl => "Axolote",
        }
    }

    /// Raridade, que decide o movimento próprio.
    #[must_use]
    pub const fn rarity(self) -> Rarity {
        match self {
            Self::Penguin | Self::Panda | Self::Cockatiel | Self::Lion => Rarity::Rare,
            Self::Comet | Self::Nebula | Self::Axolotl => Rarity::Legendary,
            _ => Rarity::Common,
        }
    }

    /// Cores e molde.
    const fn animal(self) -> (Fur, &'static Build) {
        match self {
            Self::Calico => (cat::CALICO, &cat::BUILD),
            Self::Ginger => (cat::GINGER, &cat::BUILD),
            Self::Tuxedo => (cat::TUXEDO, &cat::BUILD),
            Self::Gray => (cat::GRAY, &cat::BUILD),
            Self::Black => (cat::BLACK, &cat::BUILD),
            Self::Dog => (dog::FUR, &dog::BUILD),
            Self::Rabbit => (rabbit::FUR, &rabbit::BUILD),
            Self::Capybara => (capybara::FUR, &capybara::BUILD),
            Self::Siamese => (cat::SIAMESE, &cat::BUILD),
            Self::Fox => (fox::FUR, &fox::BUILD),
            Self::Penguin => (penguin::FUR, &penguin::BUILD),
            Self::Panda => (panda::FUR, &panda::BUILD),
            Self::Cockatiel => (cockatiel::FUR, &cockatiel::BUILD),
            Self::Lion => (lion::FUR, &lion::BUILD),
            Self::Comet => (comet::FUR, &comet::BUILD),
            Self::Nebula => (nebula::FUR, &nebula::BUILD),
            Self::Axolotl => (axolotl::FUR, &axolotl::BUILD),
        }
    }
}

impl Neckwear {
    /// Todas as opções.
    pub const ALL: [Self; 8] = [
        Self::Bare,
        Self::Collar,
        Self::Bow,
        Self::Scarf,
        Self::Bandana,
        Self::Flowers,
        Self::Moon,
        Self::Sailor,
    ];

    /// Chave gravada nas preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Bare => "bare",
            Self::Collar => "collar",
            Self::Bow => "bow",
            Self::Scarf => "scarf",
            Self::Bandana => "bandana",
            Self::Flowers => "flores",
            Self::Moon => "moon",
            Self::Sailor => "sailor",
        }
    }

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Bare => "Sem nada",
            Self::Collar => "Coleira",
            Self::Bow => "Laço",
            Self::Scarf => "Cachecol",
            Self::Bandana => "Bandana",
            Self::Flowers => "Flores",
            Self::Moon => "Lua",
            Self::Sailor => "Marinheiro",
        }
    }
}

impl PetPose {
    /// Todas as poses.
    pub const ALL: [Self; 11] = [
        Self::Sit,
        Self::Ledge,
        Self::LedgeLook,
        Self::Read,
        Self::Sleep,
        Self::Nap,
        Self::Cheer,
        Self::Yawn,
        Self::Look,
        Self::Peek,
        Self::Walk,
    ];

    /// Recorte do desenho: `x`, `y`, largura e altura.
    const fn frame(self) -> [f32; 4] {
        match self {
            Self::Ledge | Self::LedgeLook => [0.0, 0.0, 120.0, 146.0],
            Self::Peek => [0.0, 0.0, 120.0, 82.0],
            Self::Sleep => [0.0, 20.0, 130.0, 97.0],
            Self::Nap => [-6.0, 20.0, 142.0, 108.0],
            Self::Walk => [0.0, 0.0, 146.0, 116.0],
            Self::Sit | Self::Read | Self::Cheer | Self::Yawn | Self::Look => {
                [0.0, 0.0, 120.0, 120.0]
            }
        }
    }

    /// Altura do desenho para a largura dada.
    #[must_use]
    pub fn height(self, width: f32) -> f32 {
        let [_, _, w, h] = self.frame();
        width * h / w
    }

    /// Quanto do desenho fica acima da borda em que ele está sentado.
    #[must_use]
    pub fn above_ledge(self, width: f32) -> f32 {
        let [_, _, w, h] = self.frame();
        let seat = match self {
            Self::Ledge | Self::LedgeLook => 111.0,
            _ => h - 4.0,
        };
        width * seat / w
    }
}

/// Documento SVG completo da pose no instante `moment`.
#[must_use]
pub fn pet_svg(look: PetLook, pose: PetPose, moment: Moment) -> String {
    let [x, y, w, h] = pose.frame();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\">{}</svg>",
        poses::draw(&Pet::of(look), pose, moment)
    )
}

type Drawn = HashMap<(PetLook, PetPose, Moment), svg::Handle>;

static DRAWN: LazyLock<Mutex<Drawn>> = LazyLock::new(Mutex::default);

pub(crate) fn pet_handle(look: PetLook, pose: PetPose, m: Moment) -> svg::Handle {
    let mut drawn = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    if drawn.len() >= KEPT && !drawn.contains_key(&(look, pose, m)) {
        drawn.clear();
    }
    drawn
        .entry((look, pose, m))
        .or_insert_with(|| svg::Handle::from_memory(pet_svg(look, pose, m).into_bytes()))
        .clone()
}

/// O pet espiando, parado; `opacity` menor que um mostra um item ainda não ganho.
#[must_use]
pub fn view_pet_sample<'a, Message: 'a>(
    look: PetLook,
    width: f32,
    opacity: f32,
) -> Element<'a, Message> {
    svg(pet_handle(look, PetPose::Peek, Moment::default()))
        .width(Length::Fixed(width))
        .height(Length::Fixed(PetPose::Peek.height(width)))
        .opacity(opacity)
        .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pet_motion::Lids;

    #[test]
    fn every_look_and_pose_is_a_balanced_document() {
        for coat in PetCoat::ALL {
            for neck in Neckwear::ALL {
                let look = PetLook {
                    coat,
                    neck,
                    glasses: true,
                    wreath: false,
                    head: Some(Headwear::StrawHat),
                    still: false,
                };
                let busy = Moment {
                    step: 1,
                    leaf: 2,
                    lids: Lids::Shut,
                    tail: 1,
                    gaze: (1, -1),
                    perk: true,
                    flip: true,
                    flair: 5,
                };
                let frames = PetPose::ALL
                    .into_iter()
                    .flat_map(|pose| [(pose, Moment::default()), (pose, busy)]);
                for (pose, moment) in frames {
                    let art = pet_svg(look, pose, moment);
                    let opened = art.matches("<g").count();
                    assert_eq!(opened, art.matches("</g>").count(), "{coat:?} {pose:?}");
                    assert_eq!(art.matches('"').count() % 2, 0, "{coat:?} {pose:?}");
                    assert!(
                        art.contains("fill-opacity=\".19\""),
                        "faltam os óculos em {pose:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn the_firefly_wreath_hides_the_hat_and_lights_up_in_turn() {
        let look = PetLook {
            wreath: true,
            head: Some(Headwear::StrawHat),
            ..PetLook::default()
        };
        assert_eq!(look.rarity(), Rarity::Rare);
        let lit = |flair| {
            let moment = Moment {
                flair,
                ..Moment::default()
            };
            pet_svg(look, PetPose::Sit, moment)
        };
        assert!(lit(0).contains("#ffe26a"));
        assert!(!lit(0).contains("#ecc878"), "o chapéu de palha apareceu");
        assert_ne!(lit(1), lit(4));
    }

    #[test]
    fn leaving_one_place_keeps_the_others() {
        let pet = Companion::default().with(PetPlace::Focus, false);
        assert_eq!(pet.at(PetPlace::Focus), None);
        assert_eq!(pet.at(PetPlace::Home), Some(PetLook::default()));
        assert_eq!(
            pet.with(PetPlace::Focus, true).at(PetPlace::Focus),
            Some(PetLook::default())
        );
        assert!(
            PetPlace::ALL
                .into_iter()
                .all(|p| pet.away().at(p).is_none())
        );
    }
}
