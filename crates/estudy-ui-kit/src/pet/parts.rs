//! Peças que todo bicho usa: traço, olhos, boca, óculos, acessórios e o molde de cada espécie.

use std::fmt::Write as _;

use super::legs::Seat;
use super::{Neckwear, PetLook, PetPose, hats};
use crate::pet_motion::{Lids, Moment};

pub(super) const INK: &str = "#4a372e";
const LIGHT_INK: &str = "#f6efe6";
const NAP_INK: &str = "#8a7d96";
/// Grossura do contorno; as cenas em volta não têm traço, então o do pet é fino.
pub(super) const EDGE: f32 = 1.9;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Pattern {
    Plain,
    Patches,
    Stripes,
    Muzzle,
    Mask,
}

/// Cores de um bicho.
pub(super) struct Fur {
    pub(super) base: &'static str,
    pub(super) left: &'static str,
    pub(super) right: &'static str,
    pub(super) belly: &'static str,
    pub(super) paw: &'static str,
    pub(super) ear: &'static str,
    /// Contorno do corpo: a própria pelagem, mais escura.
    pub(super) contour: &'static str,
    /// Íris clara, em quem tem a cara escura.
    pub(super) iris: Option<&'static str>,
    pub(super) pattern: Pattern,
}

impl Fur {
    /// Traço que aparece sobre a cara.
    pub(super) const fn ink(&self) -> &'static str {
        if self.iris.is_some() { LIGHT_INK } else { INK }
    }

    /// Almofada da sola: a cor da orelha por dentro.
    pub(super) const fn pad(&self) -> &'static str {
        self.ear
    }
}

/// Parte que pode ter manchas.
#[derive(Clone, Copy)]
pub(super) enum Part {
    Face,
    Body,
    Loaf,
    Flank,
}

/// Onde o rabo está em cada pose.
#[derive(Clone, Copy)]
pub(super) enum TailAt {
    Rest,
    Curious,
    Cheer,
    Low,
    Hanging,
    Asleep,
    Walk,
}

/// Olhos: distância do centro, altura e tamanho.
pub(super) struct EyeSpot {
    pub(super) apart: f32,
    pub(super) y: f32,
    pub(super) size: f32,
}

/// Como o bicho fica de quatro patas, de lado, nas medidas da pose de andar.
pub(super) struct Stance {
    pub(super) torso: &'static str,
    /// Centro e tamanho da cabeça.
    pub(super) head: (f32, f32),
    pub(super) skull: f32,
    /// Quanto a cara vira para a frente do caminho.
    pub(super) turn: f32,
    /// Onde nascem as patas de trás e da frente, e a que altura.
    pub(super) legs: (f32, f32),
    pub(super) hip: f32,
    /// Grossura das patas.
    pub(super) thick: f32,
    /// Quanto o jarrete dobra para trás; zero em quem anda de perna reta.
    pub(super) hock: f32,
    /// Quanto o rabo sai do lugar do molde.
    pub(super) tail: (f32, f32),
    /// Cor da canela, em quem tem meia.
    pub(super) sock: Option<&'static str>,
    pub(super) gait: Gait,
}

/// Jeito de andar.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Gait {
    /// Uma pata de cada lado por vez.
    Step,
    /// Aos pulos, com as patas de trás juntas.
    Hop,
    /// De pé, em duas patas, gingando.
    Waddle,
    /// Flutuando, sem tocar o chão.
    Hover,
    /// Nadando, de corpo esticado.
    Swim,
}

/// O molde de uma espécie; as poses só conhecem isto.
pub(super) struct Build {
    /// Quanto encolhe no quadro, para sobrar altura para orelhas compridas.
    pub(super) scale: Option<f32>,
    pub(super) body: &'static str,
    pub(super) loaf: &'static str,
    pub(super) stance: Stance,
    pub(super) seat: Seat,
    pub(super) eyes: EyeSpot,
    /// Quanto o acessório desce e alarga para assentar no pescoço.
    pub(super) neck: Option<(f32, f32)>,
    /// Quanto o chapéu desce para assentar na cabeça.
    pub(super) crown: f32,
    pub(super) marks: fn(&Fur, Part) -> String,
    /// Crânio e orelhas.
    pub(super) skull: fn(&Fur, &Head) -> String,
    /// Focinho, boca e bochechas.
    pub(super) snout: fn(&Fur, &Head) -> String,
    /// Rabo; vazio em quem não tem, e aí as orelhas abanam.
    pub(super) tail: fn(&Fur, TailAt, Moment) -> String,
    /// Cor dos braços e das pernas, em quem os tem diferentes do corpo.
    pub(super) sleeve: Option<&'static str>,
    /// O que ele tem por cima do corpo, sob a cabeça: asa ou capa.
    pub(super) over: Option<fn(&Fur, TailAt, Moment) -> String>,
    /// O que ele usa no pescoço quando a pessoa não escolheu nada além da coleira.
    pub(super) outfit: Option<fn() -> String>,
    /// O que anda em volta dele, nos raros e nos lendários.
    pub(super) aura: Option<fn(PetPose, Moment) -> Aura>,
}

/// Desenhos em volta do bicho, no quadro inteiro da pose.
#[derive(Default)]
pub(super) struct Aura {
    pub(super) behind: String,
    pub(super) front: String,
    /// Encaixe do conjunto no quadro, em quem não toca o chão.
    pub(super) place: Option<String>,
}

/// Um bicho pronto para ser desenhado.
pub(super) struct Pet {
    pub(super) look: PetLook,
    pub(super) fur: Fur,
    pub(super) build: &'static Build,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Eyes {
    Open,
    Happy,
    Closed,
    Half,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Mouth {
    Smile,
    Laugh,
    Yawn,
}

/// Como a cabeça está em cada pose.
#[derive(Clone, Copy)]
pub(super) struct Head {
    pub(super) transform: &'static str,
    pub(super) eyes: Eyes,
    pub(super) mouth: Mouth,
    /// Desvio da pupila.
    pub(super) gaze: (f32, f32),
    pub(super) ears: f32,
    /// Quanto a boca do bocejo está aberta.
    pub(super) gape: f32,
    /// Sem corpo embaixo: o contorno do queixo aparece inteiro.
    pub(super) alone: bool,
    /// Orelhas deitadas para trás.
    pub(super) laid: bool,
    /// O abano do rabo, para quem abana as orelhas.
    pub(super) sway: f32,
    /// Quanto a cara está virada para o lado.
    pub(super) turn: f32,
    /// Passo do movimento próprio do bicho.
    pub(super) flair: u8,
}

impl Head {
    pub(super) const REST: Self = Self {
        transform: "",
        eyes: Eyes::Open,
        mouth: Mouth::Smile,
        gaze: (0.0, 0.0),
        ears: 0.0,
        gape: 1.0,
        laid: false,
        alone: false,
        sway: 0.0,
        turn: 0.0,
        flair: 0,
    };
    pub(super) const CURIOUS: Self = Self {
        transform: "rotate(11 60 68)",
        gaze: (2.4, -1.2),
        ears: -3.0,
        ..Self::REST
    };

    /// Leva um desenho da cara para o lado em que ela está virada.
    pub(super) fn turned(&self, art: String) -> String {
        if self.turn == 0.0 {
            return art;
        }
        format!("<g transform=\"translate({} 0)\">{art}</g>", self.turn)
    }

    /// A mesma cabeça no instante `m`.
    pub(super) fn at(self, m: Moment) -> Self {
        let eyes = match (m.lids, self.eyes) {
            (Lids::Shut, Eyes::Open) => Eyes::Closed,
            (Lids::Peek, Eyes::Closed) => Eyes::Half,
            (_, eyes) => eyes,
        };
        Self {
            eyes,
            sway: f32::from(m.tail),
            flair: m.flair,
            gaze: (
                self.gaze.0 + f32::from(m.gaze.0) * 1.8,
                self.gaze.1 + f32::from(m.gaze.1) * 1.5,
            ),
            ears: self.ears - if m.perk { 4.0 } else { 0.0 },
            ..self
        }
    }
}

pub(super) fn line(width: f32, color: &str) -> String {
    format!(
        "stroke=\"{color}\" stroke-width=\"{width}\" stroke-linejoin=\"round\" stroke-linecap=\"round\""
    )
}

pub(super) fn outline(color: &str) -> String {
    line(EDGE, color)
}

/// Membro ou rabo: um traço grosso por baixo faz o contorno.
pub(super) fn limb(path: &str, fill: &str, width: f32, contour: &str) -> String {
    format!(
        "<path d=\"{path}\" fill=\"none\" {}/><path d=\"{path}\" fill=\"none\" {}/>",
        line(width + EDGE * 2.0, contour),
        line(width, fill),
    )
}

pub(super) fn paw(x: f32, y: f32, fur: &Fur, (rx, ry): (f32, f32)) -> String {
    format!(
        "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\" {}/><path d=\"M{} {toes}v3.4M{} {toes}v3.4\" fill=\"none\" {} opacity=\".55\"/>",
        fur.paw,
        line(1.8, fur.contour),
        x - 2.6,
        x + 2.6,
        line(1.3, fur.contour),
        toes = y + 1.2,
    )
}

/// Forma com manchas recortadas por dentro, sombra do lado oposto à luz e contorno por fora.
pub(super) fn shape(id: &str, path: &str, fur: &Fur, marks: &str) -> String {
    format!(
        "<clipPath id=\"{id}\"><path d=\"{path}\"/></clipPath><path d=\"{path}\" fill=\"{}\"/><g clip-path=\"url(#{id})\">{marks}<path d=\"{path}\" transform=\"translate(-3 -3)\" fill=\"none\" {} opacity=\".13\"/></g><path d=\"{path}\" fill=\"none\" {}/>",
        fur.base,
        line(11.0, fur.contour),
        outline(fur.contour),
    )
}

/// O mesmo desenho dos dois lados: o da direita é o espelho, com as cores e os giros dados.
pub(super) fn mirrored(left: &str, right: &str) -> String {
    format!("{left}<g transform=\"translate(120 0) scale(-1 1)\">{right}</g>")
}

/// Caminho do rabo: para dentro, parado ou para fora.
pub(super) const fn swing(tail: [&'static str; 3], m: Moment) -> &'static str {
    match m.tail {
        ..0 => tail[0],
        0 => tail[1],
        1.. => tail[2],
    }
}

fn eye(x: f32, fur: &Fur, head: &Head, spot: &EyeSpot) -> String {
    let (y, size) = (spot.y, spot.size);
    let ink = fur.ink();
    match head.eyes {
        Eyes::Open => {
            let (dx, dy) = head.gaze;
            let iris = fur.iris.map_or_else(String::new, |iris| {
                format!("<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"6.6\" ry=\"7.2\" fill=\"{iris}\"/>")
            });
            format!(
                "{iris}<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#2a1e19\"/><circle cx=\"{}\" cy=\"{}\" r=\"{}\" fill=\"#fff\"/>",
                x + dx,
                y + dy,
                4.2 * size,
                5.1 * size,
                x + dx + 1.5,
                y + dy - 1.9,
                1.7 * size,
            )
        }
        Eyes::Happy => format!(
            "<path d=\"M{} {}q5-7 10 0\" fill=\"none\" {}/>",
            x - 5.0,
            y + 1.5,
            line(2.6, ink)
        ),
        Eyes::Closed => format!(
            "<path d=\"M{} {y}q5 4.5 10 0\" fill=\"none\" {}/>",
            x - 5.0,
            line(2.4, ink)
        ),
        Eyes::Half => format!(
            "<path d=\"M{} {y}a4.6 4.6 0 0 0 9.2 0Z\" fill=\"{}\"/><path d=\"M{} {y}h12\" fill=\"none\" {}/>",
            x - 4.6,
            fur.iris.unwrap_or("#2a1e19"),
            x - 6.0,
            line(2.4, ink),
        ),
    }
}

/// Boca na altura `y`.
pub(super) fn mouth(head: &Head, y: f32, ink: &str) -> String {
    match head.mouth {
        Mouth::Smile => format!(
            "<path d=\"M52.5 {y}q3.8 4.6 7.5-1q3.7 5.6 7.5 1\" fill=\"none\" {}/>",
            line(1.9, ink)
        ),
        Mouth::Laugh => format!(
            "<path d=\"M53.5 {y}q6.5 14 13 0q-6.5 3-13 0Z\" fill=\"#a94c48\" {}/>",
            line(2.0, ink)
        ),
        Mouth::Yawn => format!(
            "<ellipse cx=\"60\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"#a94c48\" {}/>",
            y + 4.0,
            2.2 + 2.4 * head.gape,
            1.4 + 4.4 * head.gape,
            line(2.0, ink)
        ),
    }
}

/// Bochechas rosadas a `apart` do centro.
pub(super) fn blush(apart: f32, y: f32) -> String {
    [60.0 - apart, 60.0 + apart]
        .map(|x| {
            format!(
                "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"5\" ry=\"3\" fill=\"#f39a92\" opacity=\".55\"/>"
            )
        })
        .concat()
}

fn glasses(fur: &Fur, spot: &EyeSpot) -> String {
    const LENS: f32 = 9.5;
    let rim = if fur.iris.is_none() {
        "#6a4630"
    } else {
        "#c9925c"
    };
    let bridge = spot.apart - LENS;
    format!(
        "<g fill=\"#ffffff\" fill-opacity=\".19\" {}><circle cx=\"{}\" cy=\"{y}\" r=\"{LENS}\"/><circle cx=\"{}\" cy=\"{y}\" r=\"{LENS}\"/><path d=\"M{} {}q{bridge}-4 {} 0\" fill=\"none\"/></g>",
        line(2.2, rim),
        60.0 - spot.apart,
        60.0 + spot.apart,
        60.0 - bridge,
        spot.y - 1.0,
        bridge * 2.0,
        y = spot.y,
    )
}

fn neckwear(wear: Neckwear) -> String {
    match wear {
        Neckwear::Bare => String::new(),
        Neckwear::Collar => format!(
            "<path d=\"M38 69q22 12 44 0l-1 6q-21 12-42 0Z\" fill=\"#4e6b52\" {}/><circle cx=\"60\" cy=\"81\" r=\"4.6\" fill=\"#f2c355\" {}/>",
            line(2.0, INK),
            line(1.8, INK),
        ),
        Neckwear::Bow => format!(
            "<path d=\"M60 76l-15-8v17ZM60 76l15-8v17Z\" fill=\"#c9574f\" {o}/><circle cx=\"60\" cy=\"76\" r=\"4.6\" fill=\"#c9574f\" {o}/>",
            o = outline(INK),
        ),
        Neckwear::Scarf => format!(
            "<path d=\"M36 67q24 13 48 0l3 9q-27 15-54 0Z\" fill=\"#5f8f8b\" {o}/><path d=\"M70 78l13-2 3 24-12 2Z\" fill=\"#5f8f8b\" {o}/><path d=\"M73 97l11-2\" fill=\"none\" {}/>",
            line(2.0, "#f3e3cf"),
            o = outline(INK),
        ),
        Neckwear::Bandana => format!(
            "<path d=\"M37 68q23 12 46 0l-3 8q-7 12-20 19q-13-7-20-19Z\" fill=\"#c8624c\" {}/><g fill=\"#fbe9d2\"><circle cx=\"49\" cy=\"78\" r=\"1.7\"/><circle cx=\"60\" cy=\"81\" r=\"1.7\"/><circle cx=\"71\" cy=\"78\" r=\"1.7\"/><circle cx=\"54.5\" cy=\"86\" r=\"1.7\"/><circle cx=\"65.5\" cy=\"86\" r=\"1.7\"/></g>",
            outline(INK),
        ),
        Neckwear::Flowers => garland(),
        Neckwear::Moon => format!(
            "<path d=\"M39 69q21 13 42 0\" fill=\"none\" {chain}/><path d=\"M39 69q21 13 42 0\" fill=\"none\" {gold}/><path d=\"M63.500 75.500a7 7 0 1 0 4 9.500a5.600 5.600 0 0 1-4-9.500Z\" fill=\"#f6d27a\" {thin}/>{star}",
            chain = line(3.4, INK),
            gold = line(1.6, "#f2c355"),
            thin = line(1.6, INK),
            star = spark((68.0, 79.5), 3.6, "#fff3c4"),
        ),
        Neckwear::Sailor => format!(
            "<path d=\"M37 68q23 12 46 0l3 9q-10 9-19 9l-7-6l-7 6q-9 0-19-9Z\" fill=\"#35557e\" {o}/><path d=\"M38.500 76q8 6 14.500 6l7-6l7 6q6.500 0 14.500-6\" fill=\"none\" {trim}/><path d=\"M60 80l-7 11l7-3l7 3Z\" fill=\"#c9574f\" {o}/><circle cx=\"60\" cy=\"81\" r=\"3.200\" fill=\"#c9574f\" {thin}/>",
            o = outline(INK),
            trim = line(1.6, "#fdf6ea"),
            thin = line(1.6, INK),
        ),
    }
}

/// Ramo fechado com cinco flores.
fn garland() -> String {
    let mut art = format!(
        "<path d=\"M38 69q22 14 44 0\" fill=\"none\" {}/>",
        line(3.6, "#5f7f54")
    );
    for (x, y, petals) in [
        (39.5, 71.0, "#f3cf72"),
        (49.0, 75.5, "#f0a3b8"),
        (60.0, 77.5, "#fdf6ea"),
        (71.0, 75.5, "#b9a3d8"),
        (80.5, 71.0, "#f3cf72"),
    ] {
        for turn in [0, 72, 144, 216, 288] {
            let _ = write!(
                art,
                "<ellipse cx=\"{x}\" cy=\"{}\" rx=\"2.5\" ry=\"3\" fill=\"{petals}\" {} transform=\"rotate({turn} {x} {y})\"/>",
                y - 3.2,
                line(0.9, INK),
            );
        }
        let _ = write!(
            art,
            "<circle cx=\"{x}\" cy=\"{y}\" r=\"2.2\" fill=\"#d99a45\"/>"
        );
    }
    art
}

pub(super) fn snore((x, y): (f32, f32), size: f32) -> String {
    format!(
        "<path d=\"M{x} {y}h{size}l-{size} {size}h{size}\" fill=\"none\" {}/>",
        line(2.2, NAP_INK)
    )
}

pub(super) fn spark((x, y): (f32, f32), r: f32, color: &str) -> String {
    format!(
        "<path d=\"M{x} {}Q{x} {y} {} {y}Q{x} {y} {x} {}Q{x} {y} {} {y}Q{x} {y} {x} {}Z\" fill=\"{color}\"/>",
        y - r,
        x + r,
        y + r,
        x - r,
        y - r,
    )
}

impl Pet {
    /// Cor dos membros.
    pub(super) fn sleeve(&self) -> &'static str {
        self.build.sleeve.unwrap_or(self.fur.base)
    }

    pub(super) fn of(look: PetLook) -> Self {
        let (fur, build) = look.coat.animal();
        Self { look, fur, build }
    }

    pub(super) fn head(&self, head: Head) -> String {
        let (fur, spot) = (&self.fur, &self.build.eyes);
        let mut face = eye(60.0 - spot.apart, fur, &head, spot)
            + &eye(60.0 + spot.apart, fur, &head, spot)
            + &(self.build.snout)(fur, &head);
        if self.look.glasses {
            face += &glasses(fur, spot);
        }
        let worn = if self.look.wreath {
            Some(hats::wreath(head.flair))
        } else {
            self.look.head.map(hats::draw)
        };
        let hat = worn.map_or_else(String::new, |art| {
            format!(
                "<g transform=\"translate({} {})\">{art}</g>",
                head.turn, self.build.crown
            )
        });
        format!(
            "<g transform=\"{}\">{}{}{hat}</g>",
            head.transform,
            (self.build.skull)(fur, &head),
            head.turned(face),
        )
    }

    /// Cabeça e acessório. No pinguim, sem pescoço, o acessório passa por cima da máscara.
    pub(super) fn dressed_head(&self, head: Head) -> String {
        if self.build.seat == Seat::Webbed {
            self.head(head) + &self.neck()
        } else {
            self.neck() + &self.head(head)
        }
    }

    pub(super) fn neck(&self) -> String {
        // A coleira comum, que já vem no app, dá lugar à peça própria do bicho.
        let plain = matches!(self.look.neck, Neckwear::Bare | Neckwear::Collar);
        if let Some(own) = self.build.outfit.filter(|_| plain) {
            return own();
        }
        let art = neckwear(self.look.neck);
        let Some((drop, wide)) = self.build.neck.filter(|_| !art.is_empty()) else {
            return art;
        };
        format!(
            "<g transform=\"translate({} {drop}) scale({wide} 1)\">{art}</g>",
            60.0 * (1.0 - wide),
        )
    }

    /// O que ele usa no pescoço, visto de quem está deitado: vira para o lado do corpo.
    pub(super) fn scruff(&self, pose: Head) -> String {
        format!(
            "<g transform=\"{}\"><g transform=\"rotate(-52 60 47)\">{}</g></g>",
            pose.transform,
            self.neck(),
        )
    }

    /// Mancha da cor da barriga, para quem está de lado.
    pub(super) fn underside(&self, (x, y): (f32, f32), (rx, ry): (f32, f32)) -> String {
        format!(
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\"/>",
            self.fur.belly
        )
    }

    pub(super) fn body(&self) -> String {
        let fur = &self.fur;
        let marks = (self.build.marks)(fur, Part::Body)
            + &format!(
                "<ellipse cx=\"60\" cy=\"98\" rx=\"17\" ry=\"24\" fill=\"{}\"/><ellipse cx=\"60\" cy=\"67\" rx=\"29\" ry=\"13\" fill=\"{}\" opacity=\".16\"/>",
                fur.belly, fur.contour,
            );
        shape("body", self.build.body, fur, &marks)
    }

    pub(super) fn over(&self, at: TailAt, m: Moment) -> String {
        self.build
            .over
            .map_or_else(String::new, |draw| draw(&self.fur, at, m))
    }

    pub(super) fn tail(&self, at: TailAt, m: Moment) -> String {
        (self.build.tail)(&self.fur, at, m)
    }

    pub(super) fn paw(&self, x: f32, y: f32, size: (f32, f32)) -> String {
        paw(x, y, &self.fur, size)
    }

    /// Mão que segura ou acena; a ave usa a ponta da asa, e não o pé.
    pub(super) fn hand(&self, x: f32, y: f32, (rx, ry): (f32, f32)) -> String {
        if !self.build.seat.is_bird() {
            return self.paw(x, y, (rx, ry));
        }
        format!(
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{rx}\" ry=\"{ry}\" fill=\"{}\" {}/>",
            self.fur.right,
            line(1.8, self.fur.contour),
        )
    }

    /// Encolhe o desenho em volta de `anchor`, o ponto em que ele toca o chão.
    pub(super) fn sized(&self, (x, y): (f32, f32), art: String) -> String {
        let Some(scale) = self.build.scale else {
            return art;
        };
        format!(
            "<g transform=\"translate({} {}) scale({scale})\">{art}</g>",
            x * (1.0 - scale),
            y * (1.0 - scale),
        )
    }
}
