//! O pet do app: um SVG montado por pelagem, acessórios e pose.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::sync::{LazyLock, Mutex, PoisonError};

use iced::widget::svg;

use crate::pet_motion::{Lids, Moment};

const INK: &str = "#3b2c25";
const NAP_INK: &str = "#8a7d96";
/// Desenhos guardados; além disso o cofre recomeça, para trocas de roupa não acumularem memória.
const KEPT: usize = 96;

/// Pelagem do gato.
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
}

/// Aparência completa do pet.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct PetLook {
    /// Pelagem.
    pub coat: PetCoat,
    /// Pescoço.
    pub neck: Neckwear,
    /// Óculos de leitura.
    pub glasses: bool,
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

impl PetCoat {
    /// Todas as pelagens.
    pub const ALL: [Self; 4] = [Self::Calico, Self::Ginger, Self::Tuxedo, Self::Gray];

    /// Chave gravada nas preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Calico => "calico",
            Self::Ginger => "ginger",
            Self::Tuxedo => "tuxedo",
            Self::Gray => "gray",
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
        }
    }

    const fn fur(self) -> Fur {
        match self {
            Self::Calico => Fur {
                base: "#fdf8ef",
                left: "#e8945a",
                right: "#4a3d36",
                belly: "#fffdf8",
                ear: "#f4b6ac",
                pattern: Pattern::Patches,
            },
            Self::Ginger => Fur {
                base: "#f0ab66",
                left: "#d9863f",
                right: "#d9863f",
                belly: "#fde7c8",
                ear: "#f7b9a6",
                pattern: Pattern::Stripes,
            },
            Self::Tuxedo => Fur {
                base: "#4b4450",
                left: "#4b4450",
                right: "#4b4450",
                belly: "#fbf6ee",
                ear: "#e59aa6",
                pattern: Pattern::Muzzle,
            },
            Self::Gray => Fur {
                base: "#b9b6bd",
                left: "#9b97a1",
                right: "#9b97a1",
                belly: "#eeecef",
                ear: "#f2b4b4",
                pattern: Pattern::Stripes,
            },
        }
    }
}

impl Neckwear {
    /// Todas as opções.
    pub const ALL: [Self; 4] = [Self::Bare, Self::Collar, Self::Bow, Self::Scarf];

    /// Chave gravada nas preferências.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Bare => "bare",
            Self::Collar => "collar",
            Self::Bow => "bow",
            Self::Scarf => "scarf",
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
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Pattern {
    Patches,
    Stripes,
    Muzzle,
}

struct Fur {
    base: &'static str,
    left: &'static str,
    right: &'static str,
    belly: &'static str,
    ear: &'static str,
    pattern: Pattern,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Eyes {
    Open,
    Happy,
    Closed,
    Half,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mouth {
    Smile,
    Laugh,
    Yawn,
}

/// Como a cabeça está em cada pose.
#[derive(Clone, Copy)]
struct Head {
    transform: &'static str,
    eyes: Eyes,
    mouth: Mouth,
    /// Desvio da pupila.
    gaze: (f32, f32),
    ears: f32,
    /// Quanto a boca do bocejo está aberta.
    gape: f32,
}

impl Head {
    const REST: Self = Self {
        transform: "",
        eyes: Eyes::Open,
        mouth: Mouth::Smile,
        gaze: (0.0, 0.0),
        ears: 0.0,
        gape: 1.0,
    };
    const CURIOUS: Self = Self {
        transform: "rotate(11 60 68)",
        gaze: (2.4, -1.2),
        ears: -3.0,
        ..Self::REST
    };

    /// A mesma cabeça no instante `m`.
    fn at(self, m: Moment) -> Self {
        let eyes = match (m.lids, self.eyes) {
            (Lids::Shut, Eyes::Open) => Eyes::Closed,
            (Lids::Peek, Eyes::Closed) => Eyes::Half,
            (_, eyes) => eyes,
        };
        Self {
            eyes,
            gaze: (
                self.gaze.0 + f32::from(m.gaze.0) * 1.8,
                self.gaze.1 + f32::from(m.gaze.1) * 1.5,
            ),
            ears: self.ears - if m.perk { 4.0 } else { 0.0 },
            ..self
        }
    }
}

fn line(width: f32, color: &str) -> String {
    format!(
        "stroke=\"{color}\" stroke-width=\"{width}\" stroke-linejoin=\"round\" stroke-linecap=\"round\""
    )
}

fn outline() -> String {
    line(2.4, INK)
}

/// Membro ou rabo: um traço grosso por baixo faz o contorno.
fn limb(path: &str, fill: &str, width: f32) -> String {
    format!(
        "<path d=\"{path}\" fill=\"none\" {}/><path d=\"{path}\" fill=\"none\" {}/>",
        line(width + 4.6, INK),
        line(width, fill),
    )
}

fn paw(x: f32, y: f32, fill: &str, (rx, ry): (f32, f32)) -> String {
    format!(
        "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{fill}\" {}/><path d=\"M{} {toes}v3.4M{} {toes}v3.4\" fill=\"none\" {} opacity=\".55\"/>",
        line(2.2, INK),
        x - 2.6,
        x + 2.6,
        line(1.3, INK),
        toes = y + 1.2,
    )
}

const FACE: &str = "M60 19C81 19 93 31 93 47C93 63 80 73 60 73S27 63 27 47C27 31 39 19 60 19Z";
const BODY: &str = "M60 58C40 58 31 80 31 96C31 109 41 112 60 112S89 109 89 96C89 80 80 58 60 58Z";
const LOAF: &str =
    "M32 88C32 66 52 56 76 58C104 60 118 76 118 92C118 108 102 112 74 112S32 108 32 88Z";
const GROUND: &str =
    "<ellipse cx=\"60\" cy=\"113\" rx=\"36\" ry=\"4.5\" fill=\"#000\" opacity=\".13\"/>";

fn ears(fur: &Fur, tilt: f32) -> String {
    let ear = |fill: &str| {
        format!(
            "<path d=\"M31 38C28 22 29 9 35 8C41 7 50 17 56 22Z\" fill=\"{fill}\" {}/><path d=\"M35 31C34 22 34 15 37 15C40 15 45 20 48 23Z\" fill=\"{}\"/>",
            outline(),
            fur.ear,
        )
    };
    format!(
        "<g transform=\"rotate({} 40 30)\">{}</g><g transform=\"rotate({tilt} 80 30)\"><g transform=\"translate(120 0) scale(-1 1)\">{}</g></g>",
        -tilt,
        ear(fur.left),
        ear(fur.right),
    )
}

fn face_marks(fur: &Fur) -> String {
    match fur.pattern {
        Pattern::Patches => format!(
            "<path d=\"M20 12H58C57 24 50 37 40 41C34 43 28 42 20 44Z\" fill=\"{}\"/><path d=\"M100 12H66C68 25 76 36 86 37C92 38 96 36 100 36Z\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        Pattern::Stripes => format!(
            "<path d=\"M52 19q1 7 2 12M60 18v14M68 19q-1 7-2 12M26 46q7 0 11 2M26 55q7-1 10 0M94 46q-7 0-11 2M94 55q-7-1-10 0\" fill=\"none\" {}/>",
            line(4.0, fur.left),
        ),
        Pattern::Muzzle => format!(
            "<path d=\"M60 49C53 54 45 60 45 67C45 75 75 75 75 67C75 60 67 54 60 49Z\" fill=\"{}\"/>",
            fur.belly,
        ),
    }
}

fn eye(x: f32, head: &Head, dark: bool) -> String {
    const Y: f32 = 47.0;
    let ink = if dark { "#f6efe6" } else { INK };
    match head.eyes {
        Eyes::Open => {
            let (dx, dy) = head.gaze;
            let iris = if dark {
                format!("<ellipse cx=\"{x}\" cy=\"{Y}\" rx=\"6.6\" ry=\"7.2\" fill=\"#f2cf63\"/>")
            } else {
                String::new()
            };
            format!(
                "{iris}<ellipse cx=\"{}\" cy=\"{}\" rx=\"4.2\" ry=\"5.1\" fill=\"#2a1e19\"/><circle cx=\"{}\" cy=\"{}\" r=\"1.7\" fill=\"#fff\"/>",
                x + dx,
                Y + dy,
                x + dx + 1.5,
                Y + dy - 1.9,
            )
        }
        Eyes::Happy => format!(
            "<path d=\"M{} 48.5q5-7 10 0\" fill=\"none\" {}/>",
            x - 5.0,
            line(2.6, ink)
        ),
        Eyes::Closed => format!(
            "<path d=\"M{} 47q5 4.5 10 0\" fill=\"none\" {}/>",
            x - 5.0,
            line(2.4, ink)
        ),
        Eyes::Half => format!(
            "<path d=\"M{} 47a4.6 4.6 0 0 0 9.2 0Z\" fill=\"{}\"/><path d=\"M{} 47h12\" fill=\"none\" {}/>",
            x - 4.6,
            if dark { "#f2cf63" } else { "#2a1e19" },
            x - 6.0,
            line(2.4, ink),
        ),
    }
}

fn features(fur: &Fur, head: &Head) -> String {
    let dark = fur.pattern == Pattern::Muzzle;
    let mouth = match head.mouth {
        Mouth::Smile => format!(
            "<path d=\"M52.5 59.5q3.8 4.6 7.5-1q3.7 5.6 7.5 1\" fill=\"none\" {}/>",
            line(1.9, INK)
        ),
        Mouth::Laugh => format!(
            "<path d=\"M53.5 59.5q6.5 14 13 0q-6.5 3-13 0Z\" fill=\"#a94c48\" {}/>",
            line(2.0, INK)
        ),
        Mouth::Yawn => format!(
            "<ellipse cx=\"60\" cy=\"63.5\" rx=\"{}\" ry=\"{}\" fill=\"#a94c48\" {}/>",
            2.2 + 2.4 * head.gape,
            1.4 + 4.4 * head.gape,
            line(2.0, INK)
        ),
    };
    format!(
        "{}{}<ellipse cx=\"38.5\" cy=\"56\" rx=\"5\" ry=\"3\" fill=\"#f39a92\" opacity=\".55\"/><ellipse cx=\"81.5\" cy=\"56\" rx=\"5\" ry=\"3\" fill=\"#f39a92\" opacity=\".55\"/><path d=\"M56.4 53.5h7.2q-1.2 3.6-3.6 3.8-2.4-.2-3.6-3.8Z\" fill=\"#d5736f\" {}/>{mouth}<path d=\"M37 56l-15-2M37 61l-14 3M83 56l15-2M83 61l14 3\" fill=\"none\" {}/>",
        eye(46.5, head, dark),
        eye(73.5, head, dark),
        line(1.4, INK),
        line(1.4, if dark { "#cfc6d2" } else { "#9a857a" }),
    )
}

fn glasses() -> String {
    format!(
        "<g fill=\"#ffffff\" fill-opacity=\".19\" {}><circle cx=\"46.5\" cy=\"47\" r=\"9.5\"/><circle cx=\"73.5\" cy=\"47\" r=\"9.5\"/><path d=\"M56 46q4-4 8 0\" fill=\"none\"/></g>",
        line(2.2, "#6a4630"),
    )
}

fn head(look: PetLook, head: Head) -> String {
    let fur = look.coat.fur();
    format!(
        "<g transform=\"{}\">{}<clipPath id=\"face\"><path d=\"{FACE}\"/></clipPath><path d=\"{FACE}\" fill=\"{}\"/><g clip-path=\"url(#face)\">{}</g><path d=\"{FACE}\" fill=\"none\" {}/>{}{}</g>",
        head.transform,
        ears(&fur, head.ears),
        fur.base,
        face_marks(&fur),
        outline(),
        features(&fur, &head),
        if look.glasses {
            glasses()
        } else {
            String::new()
        },
    )
}

fn neck(wear: Neckwear) -> String {
    match wear {
        Neckwear::Bare => String::new(),
        Neckwear::Collar => format!(
            "<path d=\"M38 69q22 12 44 0l-1 6q-21 12-42 0Z\" fill=\"#4e6b52\" {}/><circle cx=\"60\" cy=\"81\" r=\"4.6\" fill=\"#f2c355\" {}/>",
            line(2.0, INK),
            line(1.8, INK),
        ),
        Neckwear::Bow => format!(
            "<path d=\"M60 76l-15-8v17ZM60 76l15-8v17Z\" fill=\"#c9574f\" {o}/><circle cx=\"60\" cy=\"76\" r=\"4.6\" fill=\"#c9574f\" {o}/>",
            o = outline(),
        ),
        Neckwear::Scarf => format!(
            "<path d=\"M36 67q24 13 48 0l3 9q-27 15-54 0Z\" fill=\"#5f8f8b\" {o}/><path d=\"M70 78l13-2 3 24-12 2Z\" fill=\"#5f8f8b\" {o}/><path d=\"M73 97l11-2\" fill=\"none\" {}/>",
            line(2.0, "#f3e3cf"),
            o = outline(),
        ),
    }
}

fn body(fur: &Fur) -> String {
    let marks = match fur.pattern {
        Pattern::Patches => format!(
            "<ellipse cx=\"34\" cy=\"96\" rx=\"14\" ry=\"17\" fill=\"{}\"/><ellipse cx=\"88\" cy=\"84\" rx=\"13\" ry=\"15\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        Pattern::Stripes => format!(
            "<path d=\"M30 84q9 0 13 4M29 96q9 0 12 3M90 84q-9 0-13 4M91 96q-9 0-12 3\" fill=\"none\" {}/>",
            line(4.4, fur.left),
        ),
        Pattern::Muzzle => String::new(),
    };
    format!(
        "<clipPath id=\"body\"><path d=\"{BODY}\"/></clipPath><path d=\"{BODY}\" fill=\"{}\"/><g clip-path=\"url(#body)\">{marks}<ellipse cx=\"60\" cy=\"98\" rx=\"17\" ry=\"24\" fill=\"{}\"/></g><path d=\"{BODY}\" fill=\"none\" {}/>",
        fur.base,
        fur.belly,
        outline(),
    )
}

fn snore((x, y): (f32, f32), size: f32) -> String {
    format!(
        "<path d=\"M{x} {y}h{size}l-{size} {size}h{size}\" fill=\"none\" {}/>",
        line(2.2, NAP_INK)
    )
}

fn spark((x, y): (f32, f32), r: f32, color: &str) -> String {
    format!(
        "<path d=\"M{x} {}Q{x} {y} {} {y}Q{x} {y} {x} {}Q{x} {y} {} {y}Q{x} {y} {x} {}Z\" fill=\"{color}\"/>",
        y - r,
        x + r,
        y + r,
        x - r,
        y - r,
    )
}

/// Corpo sentado, com o rabo na posição do instante.
fn seated(fur: &Fur, tail: [&str; 3], m: Moment) -> String {
    format!(
        "{GROUND}{}{}",
        limb(swing(tail, m), fur.right, 9.5),
        body(fur)
    )
}

/// Caminho do rabo: para dentro, parado ou para fora.
const fn swing(tail: [&str; 3], m: Moment) -> &str {
    match m.tail {
        ..0 => tail[0],
        0 => tail[1],
        1.. => tail[2],
    }
}

fn front_paws(fur: &Fur) -> String {
    paw(48.0, 108.0, fur.belly, (9.0, 6.0)) + &paw(72.0, 108.0, fur.belly, (9.0, 6.0))
}

const TAIL: [&str; 3] = [
    "M82 104C98 108 104 92 94 82C89 76 89 69 94 66",
    "M82 104C101 108 111 93 101 82C96 76 98 70 104 68",
    "M82 104C102 108 116 96 108 84C104 77 107 71 113 70",
];
const CURIOUS_TAIL: [&str; 3] = [
    "M82 104C101 108 107 91 102 78",
    "M82 104C104 108 112 90 108 76",
    "M82 104C106 107 115 93 110 79",
];
const CHEER_TAIL: [&str; 3] = [
    "M82 102C98 100 103 83 95 68",
    "M82 102C102 100 108 82 100 66",
    "M82 102C104 101 113 84 106 68",
];
const LOW_TAIL: [&str; 3] = [
    "M82 106C96 112 107 104 104 95",
    "M82 106C98 112 110 106 108 98",
    "M82 106C100 111 113 108 113 101",
];
const HANGING_TAIL: [&str; 3] = [
    "M80 105C98 107 99 118 92 126C87 133 92 139 98 137",
    "M80 105C100 106 104 118 98 126C93 133 100 138 106 134",
    "M80 105C102 105 109 116 105 125C101 132 107 136 113 131",
];
const ASLEEP_TAIL: [&str; 3] = [
    "M112 100C104 112 80 112 58 109",
    "M112 100C104 112 80 112 58 107",
    "M112 100C104 111 80 110 58 103",
];

fn on_ledge(look: PetLook, pose: Head, m: Moment) -> String {
    let fur = look.coat.fur();
    let mut art = limb(swing(HANGING_TAIL, m), fur.right, 9.5)
        + &body(&fur)
        + &head(look, pose.at(m))
        + &neck(look.neck);
    // As patas balançam no ritmo do rabo, uma para cada lado.
    for (x, side) in [(47.0, -1.0), (73.0, 1.0)] {
        let foot = x + side * f32::from(m.tail) * 2.0;
        art += &limb(&format!("M{x} 103L{foot} 119"), fur.base, 10.0);
        art += &paw(foot, 120.0, fur.belly, (8.5, 6.0));
    }
    art
}

fn asleep(look: PetLook, m: Moment) -> String {
    let fur = look.coat.fur();
    let marks = match fur.pattern {
        Pattern::Patches => format!(
            "<ellipse cx=\"96\" cy=\"66\" rx=\"20\" ry=\"17\" fill=\"{}\"/><ellipse cx=\"66\" cy=\"56\" rx=\"13\" ry=\"12\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        Pattern::Stripes => format!(
            "<path d=\"M70 58q2 10 0 16M84 59q2 10 0 17M98 65q0 9-3 15\" fill=\"none\" {}/>",
            line(4.6, fur.left),
        ),
        Pattern::Muzzle => String::new(),
    };
    let pose = Head {
        transform: "translate(-9 30) rotate(-9 60 46) translate(8 7) scale(.86)",
        eyes: Eyes::Closed,
        ears: 6.0,
        ..Head::REST
    };
    // O peito sobe a partir do chão.
    let breath = f32::from(m.step);
    let swell = breath.mul_add(0.022, 1.0);
    format!(
        "<ellipse cx=\"68\" cy=\"112\" rx=\"56\" ry=\"4.5\" fill=\"#000\" opacity=\".13\"/><clipPath id=\"loaf\"><path d=\"{LOAF}\"/></clipPath><g transform=\"translate(0 {}) scale(1 {swell})\"><path d=\"{LOAF}\" fill=\"{}\"/><g clip-path=\"url(#loaf)\">{marks}</g><path d=\"{LOAF}\" fill=\"none\" {}/></g><g transform=\"translate(0 {})\">{}</g>{}{}{}{}",
        112.0 * (1.0 - swell),
        fur.base,
        outline(),
        breath * -0.8,
        head(look, pose.at(m)),
        limb(swing(ASLEEP_TAIL, m), fur.right, 9.5),
        paw(46.0, 107.0, fur.belly, (10.0, 5.5)),
        snore((92.0 + breath, 38.0 - breath * 1.6), 9.0),
        snore((106.0 + breath * 1.4, 28.0 - breath * 2.2), 6.0),
    )
}

fn cheering(look: PetLook, m: Moment) -> String {
    let fur = look.coat.fur();
    let mut art = seated(&fur, CHEER_TAIL, m);
    art += &paw(46.0, 109.0, fur.belly, (9.0, 6.0));
    art += &paw(74.0, 109.0, fur.belly, (9.0, 6.0));
    let wave = f32::from(m.step) * 5.0;
    let (left, right) = (54.0 + wave, 59.0 - wave);
    art += &limb(
        &format!("M40 80C30 76 22 68 19 {}", left + 2.0),
        fur.base,
        10.0,
    );
    art += &limb(
        &format!("M80 80C90 76 98 68 101 {}", right + 2.0),
        fur.base,
        10.0,
    );
    art += &paw(19.0, left, fur.belly, (8.0, 7.5));
    art += &paw(101.0, right, fur.belly, (8.0, 7.5));
    let pose = Head {
        eyes: Eyes::Happy,
        mouth: Mouth::Laugh,
        ..Head::REST
    };
    art += &head(look, pose.at(m));
    art += &neck(look.neck);
    for (at, r, color) in [
        ((12.0, 26.0), 7.0, "#e9a94b"),
        ((108.0, 28.0), 5.5, "#7fb08a"),
        ((104.0, 8.0), 4.0, "#d98a9e"),
        ((20.0, 6.0), 3.6, "#8fb4d3"),
    ] {
        art += &spark(at, r, color);
    }
    art
}

/// Folha virando, do lado direito para o esquerdo.
fn leaf(step: u8) -> String {
    let (x, y) = match step {
        1 => (84.0, 72.0),
        2 => (68.0, 70.0),
        3 => (36.0, 72.0),
        _ => return String::new(),
    };
    format!(
        "<path d=\"M60 89L{x} {y}V{}L60 109Z\" fill=\"#fffaf0\" {}/>",
        y + 20.0,
        line(1.8, INK)
    )
}

fn reading(look: PetLook, m: Moment) -> String {
    let fur = look.coat.fur();
    let pose = Head {
        transform: "translate(0 2)",
        gaze: (0.0, 3.0),
        ..Head::REST
    };
    let mut art = seated(&fur, TAIL, m) + &head(look, pose.at(m)) + &neck(look.neck);
    let _ = write!(
        art,
        "<path d=\"M24 84C38 79 52 81 60 88C68 81 82 79 96 84V111C82 107 68 108 60 114C52 108 38 107 24 111Z\" fill=\"#5a78a0\" {}/><path d=\"M29 84C41 81 53 83 60 89V109C52 104 41 103 29 106ZM91 84C79 81 67 83 60 89V109C68 104 79 103 91 106Z\" fill=\"#fdf8ee\" {}/><path d=\"M35 90q9-1 18 3M35 96q9-1 18 3M85 90q-9-1-18 3M85 96q-9-1-18 3\" fill=\"none\" {}/>",
        outline(),
        line(1.8, INK),
        line(1.4, "#b9a795"),
    );
    art += &leaf(m.leaf);
    art + &paw(26.0, 97.0, fur.belly, (8.0, 6.5)) + &paw(94.0, 97.0, fur.belly, (8.0, 6.5))
}

fn sitting(look: PetLook, tail: [&str; 3], pose: Head, m: Moment) -> String {
    let fur = look.coat.fur();
    seated(&fur, tail, m) + &front_paws(&fur) + &neck(look.neck) + &head(look, pose.at(m))
}

const FLANK: &str =
    "M30 80C30 62 46 57 68 57H92C110 57 118 66 118 80C118 94 108 99 92 99H54C38 99 30 94 30 80Z";

/// De lado, indo para a direita; as patas alternam em quatro passos.
fn walking(look: PetLook, m: Moment) -> String {
    let fur = look.coat.fur();
    let (swing, rise) = match m.step {
        0 => (7.0, 0.0),
        1 => (0.0, 3.0),
        2 => (-7.0, 0.0),
        _ => (0.0, -3.0),
    };
    let leg = |x: f32, side: f32, fill: &str| {
        let foot = x + swing * side;
        let up = (rise * side).max(0.0);
        limb(&format!("M{x} 90Q{x} 100 {foot} {}", 106.0 - up), fill, 9.0)
    };
    let bob = if m.step % 2 == 1 { -1.6 } else { 0.0 };
    let marks = match fur.pattern {
        Pattern::Patches => format!(
            "<ellipse cx=\"48\" cy=\"66\" rx=\"17\" ry=\"14\" fill=\"{}\"/><ellipse cx=\"84\" cy=\"60\" rx=\"12\" ry=\"9\" fill=\"{}\"/>",
            fur.left, fur.right,
        ),
        Pattern::Stripes => format!(
            "<path d=\"M48 58q3 9 0 15M62 57q3 9 0 16M76 57q3 9 0 14\" fill=\"none\" {}/>",
            line(4.4, fur.left),
        ),
        Pattern::Muzzle => String::new(),
    };
    let tail = if m.step < 2 {
        "M36 74C20 72 12 58 20 44"
    } else {
        "M36 74C18 74 8 62 14 47"
    };
    let art = format!(
        "<ellipse cx=\"76\" cy=\"110\" rx=\"50\" ry=\"4\" fill=\"#000\" opacity=\".13\"/>{far}<g transform=\"translate(0 {bob})\">{tail}<clipPath id=\"flank\"><path d=\"{FLANK}\"/></clipPath><path d=\"{FLANK}\" fill=\"{base}\"/><g clip-path=\"url(#flank)\">{marks}</g><path d=\"{FLANK}\" fill=\"none\" {o}/></g>{near}<g transform=\"translate(52 {head_y}) scale(.84)\">{neck}{head}</g>",
        far = leg(54.0, -1.0, fur.right) + &leg(104.0, 1.0, fur.right),
        tail = limb(tail, fur.right, 9.5),
        base = fur.base,
        o = outline(),
        near = leg(44.0, 1.0, fur.base) + &leg(92.0, -1.0, fur.base),
        head_y = 4.0 + bob,
        neck = neck(look.neck),
        head = head(look, Head::REST.at(m)),
    );
    if m.flip {
        format!("<g transform=\"translate(146 0) scale(-1 1)\">{art}</g>")
    } else {
        art
    }
}

fn peeking(look: PetLook, m: Moment) -> String {
    let fur = look.coat.fur();
    // Chamando a atenção, bate uma pata de cada vez.
    let tap = f32::from(m.tail) * 2.5;
    head(look, Head::REST.at(m))
        + &paw(34.0, 74.0 - tap.max(0.0), fur.belly, (11.0, 7.0))
        + &paw(86.0, 74.0 + tap.min(0.0), fur.belly, (11.0, 7.0))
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

    fn art(self, look: PetLook, m: Moment) -> String {
        match self {
            Self::Sit => sitting(look, TAIL, Head::REST, m),
            Self::Look => sitting(look, CURIOUS_TAIL, Head::CURIOUS, m),
            Self::Yawn => {
                let pose = Head {
                    transform: "translate(0 3) rotate(-7 60 68)",
                    eyes: Eyes::Half,
                    mouth: Mouth::Yawn,
                    ears: 9.0,
                    gape: 1.0 - f32::from(m.step) * 0.5,
                    ..Head::REST
                };
                sitting(look, LOW_TAIL, pose, m)
                    + &snore((96.0, 22.0), 8.0)
                    + &snore((108.0, 6.0), 6.0)
            }
            Self::Ledge => on_ledge(look, Head::REST, m),
            Self::LedgeLook => on_ledge(look, Head::CURIOUS, m),
            Self::Read => reading(look, m),
            Self::Sleep => asleep(look, m),
            Self::Nap => format!(
                "<ellipse cx=\"66\" cy=\"114\" rx=\"70\" ry=\"13\" fill=\"#8fabc9\"/><ellipse cx=\"66\" cy=\"111\" rx=\"63\" ry=\"9\" fill=\"#b9cde2\"/>{}",
                asleep(look, m)
            ),
            Self::Cheer => cheering(look, m),
            Self::Peek => peeking(look, m),
            Self::Walk => walking(look, m),
        }
    }
}

/// Documento SVG completo da pose no instante `moment`.
#[must_use]
pub fn pet_svg(look: PetLook, pose: PetPose, moment: Moment) -> String {
    let [x, y, w, h] = pose.frame();
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"{x} {y} {w} {h}\">{}</svg>",
        pose.art(look, moment)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_look_and_pose_is_a_balanced_document() {
        for coat in PetCoat::ALL {
            for neck in Neckwear::ALL {
                let look = PetLook {
                    coat,
                    neck,
                    glasses: true,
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
                };
                let frames = PetPose::ALL
                    .into_iter()
                    .flat_map(|pose| [(pose, Moment::default()), (pose, busy)]);
                for (pose, moment) in frames {
                    let art = pet_svg(look, pose, moment);
                    let opened = art.matches("<g").count();
                    assert_eq!(opened, art.matches("</g>").count(), "{coat:?} {pose:?}");
                    assert_eq!(art.matches('"').count() % 2, 0, "{coat:?} {pose:?}");
                    assert!(art.contains("#6a4630"), "faltam os óculos em {pose:?}");
                }
            }
        }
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
