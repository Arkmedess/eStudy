//! As poses, iguais para todos: cada uma monta o bicho a partir das peças do molde dele.

use std::fmt::Write as _;

use super::legs::{self, Seat};
use super::parts::{
    Aura, EDGE, Eyes, Gait, Head, INK, Mouth, Part, Pet, TailAt, limb, line, outline, shape, snore,
    spark,
};
use super::{PetPose, axolotl};
use crate::pet_motion::Moment;

const GROUND: &str =
    "<ellipse cx=\"60\" cy=\"113\" rx=\"36\" ry=\"4.5\" fill=\"#000\" opacity=\".13\"/>";

const CUSHION: &str = "<ellipse cx=\"66\" cy=\"114\" rx=\"70\" ry=\"13\" fill=\"#8fabc9\"/><ellipse cx=\"66\" cy=\"111\" rx=\"63\" ry=\"9\" fill=\"#b9cde2\"/>";

/// Corpo sentado, com o rabo na posição do instante.
fn seated(pet: &Pet, tail: TailAt, m: Moment) -> String {
    pet.tail(tail, m) + &legs::bird_feet(pet, (0.0, 0.0)) + &pet.body()
}

fn on_ledge(pet: &Pet, pose: Head, m: Moment) -> String {
    // As pernas balançam no ritmo do rabo, uma para cada lado.
    pet.tail(TailAt::Hanging, m)
        + &pet.body()
        + &legs::dangling(pet, f32::from(m.tail) * 2.0)
        + &pet.over(TailAt::Hanging, m)
        + &legs::resting(pet)
        + &pet.dressed_head(pose.at(m))
}

/// Ave dorme em pé, com a cabeça afundada no peito; a calopsita recolhe uma perna.
fn roosting(pet: &Pet, m: Moment) -> String {
    let breath = f32::from(m.step);
    // Asas e topete ficam quietos.
    let still = Moment {
        flair: 0,
        tail: 0,
        ..m
    };
    let (scale, sink, tucked) = if pet.build.seat == Seat::Perched {
        (0.98, "translate(0 9) rotate(9 60 60)", 9.0)
    } else {
        (0.86, "translate(0 4) rotate(5 60 66)", 0.0)
    };
    let pose = Head {
        transform: sink,
        eyes: Eyes::Closed,
        laid: true,
        ..Head::REST
    };
    let swell = breath.mul_add(0.008, 1.0);
    format!(
        "<g transform=\"translate({} {}) scale({scale})\">{GROUND}{}<g transform=\"translate(0 {}) scale(1 {swell})\">{}{}{}{}</g></g>{}{}",
        60.0_f32.mul_add(-scale, 66.0),
        112.0_f32.mul_add(-scale, 112.0),
        legs::bird_feet(pet, (tucked, 0.0)),
        112.0 * (1.0 - swell),
        pet.tail(TailAt::Rest, still),
        pet.body(),
        pet.over(TailAt::Rest, still),
        pet.dressed_head(pose.at(still)),
        snore((103.0 + breath, 37.0 - breath * 1.6), 9.0),
        snore((116.0 + breath * 1.4, 26.0 - breath * 2.2), 6.0),
    )
}

fn asleep(pet: &Pet, m: Moment) -> String {
    if pet.build.seat.is_bird() {
        return roosting(pet, m);
    }
    let pose = Head {
        transform: "translate(-9 30) rotate(-9 60 46) translate(8 7) scale(.86)",
        eyes: Eyes::Closed,
        ears: 6.0,
        laid: true,
        alone: true,
        ..Head::REST
    };
    // O peito sobe a partir do chão.
    let breath = f32::from(m.step);
    let swell = breath.mul_add(0.022, 1.0);
    let hand = pet.hand(46.0, 107.0, (10.0, 5.5));
    let snores = snore((92.0 + breath, 38.0 - breath * 1.6), 9.0)
        + &snore((106.0 + breath * 1.4, 28.0 - breath * 2.2), 6.0);
    if pet.build.stance.gait == Gait::Swim {
        return axolotl::curled(pet, m) + &pet.scruff(pose) + &pet.head(pose.at(m)) + &snores;
    }
    format!(
        "<ellipse cx=\"68\" cy=\"112\" rx=\"56\" ry=\"4.5\" fill=\"#000\" opacity=\".13\"/><g transform=\"translate(0 {}) scale(1 {swell})\">{}{}</g><g transform=\"translate(0 {})\">{}{}</g>{}{hand}{snores}",
        112.0 * (1.0 - swell),
        shape(
            "loaf",
            pet.build.loaf,
            &pet.fur,
            &(pet.underside((76.0, 113.0), (40.0, 19.0))
                + &(pet.build.marks)(&pet.fur, Part::Loaf)),
        ),
        pet.over(TailAt::Asleep, m),
        breath * -0.8,
        pet.scruff(pose),
        pet.head(pose.at(m)),
        pet.tail(TailAt::Asleep, m),
    )
}

fn cheering(pet: &Pet, m: Moment) -> String {
    let mut art = seated(pet, TailAt::Cheer, m);
    art += &legs::soles(pet);
    let wave = f32::from(m.step) * 5.0;
    let (left, right) = (54.0 + wave, 59.0 - wave);
    let bird = pet.build.seat.is_bird();
    if bird {
        // Ave comemora de asas abertas.
        art += &pet.over(TailAt::Cheer, m);
    } else {
        art += &limb(
            &format!("M40 80C30 76 22 68 19 {}", left + 2.0),
            pet.sleeve(),
            10.0,
            pet.fur.contour,
        );
        art += &limb(
            &format!("M80 80C90 76 98 68 101 {}", right + 2.0),
            pet.sleeve(),
            10.0,
            pet.fur.contour,
        );
    }
    let pose = Head {
        eyes: Eyes::Happy,
        mouth: Mouth::Laugh,
        ..Head::REST
    };
    art += &pet.head(pose.at(m));
    if !bird {
        // As mãos passam na frente da juba e das orelhas compridas.
        art += &pet.hand(19.0, left, (8.0, 7.5));
        art += &pet.hand(101.0, right, (8.0, 7.5));
    }
    art += &pet.neck();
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

fn reading(pet: &Pet, m: Moment) -> String {
    let pose = Head {
        transform: "translate(0 2)",
        gaze: (0.0, 3.0),
        ..Head::REST
    };
    let mut art = seated(pet, TailAt::Rest, m)
        + &pet.over(TailAt::Rest, m)
        + &pet.head(pose.at(m))
        + &pet.neck();
    let _ = write!(
        art,
        "<path d=\"M24 84C38 79 52 81 60 88C68 81 82 79 96 84V111C82 107 68 108 60 114C52 108 38 107 24 111Z\" fill=\"#5a78a0\" {}/><path d=\"M29 84C41 81 53 83 60 89V109C52 104 41 103 29 106ZM91 84C79 81 67 83 60 89V109C68 104 79 103 91 106Z\" fill=\"#fdf8ee\" {}/><path d=\"M35 90q9-1 18 3M35 96q9-1 18 3M85 90q-9-1-18 3M85 96q-9-1-18 3\" fill=\"none\" {}/>",
        outline(INK),
        line(1.8, INK),
        line(1.4, "#b9a795"),
    );
    art += &leaf(m.leaf);
    art + &pet.hand(26.0, 97.0, (8.0, 6.5)) + &pet.hand(94.0, 97.0, (8.0, 6.5))
}

fn sitting(pet: &Pet, tail: TailAt, pose: Head, m: Moment) -> String {
    seated(pet, tail, m) + &legs::seated(pet) + &pet.over(tail, m) + &pet.dressed_head(pose.at(m))
}

/// Altura do pé de quem anda.
const FLOOR: f32 = 105.5;
/// As manchas do flanco vêm nas medidas do molde.
const FLANK: &str = "translate(15.3 5) scale(.86)";

/// Uma pata de quem anda, do quadril ao chão.
struct Leg {
    hip: (f32, f32),
    foot: (f32, f32),
    /// Meio comprimento do pé: longo no coelho, curto nos outros.
    sole: f32,
    /// Quanto dobra para trás no meio do caminho.
    hock: f32,
}

impl Leg {
    /// A canela, que termina dentro do pé.
    fn shin(&self) -> String {
        let ((x, y), (fx, fy)) = (self.hip, self.foot);
        format!(
            "M{x} {y}C{} {} {} {} {fx} {}",
            x + self.hock * 0.5,
            y + 9.0,
            fx - self.hock,
            fy - 13.0,
            fy - 4.0
        )
    }

    fn paw(&self, pet: &Pet) -> String {
        let (x, y) = (self.foot.0 + self.sole * 0.2, self.foot.1);
        format!(
            "<ellipse cx=\"{x}\" cy=\"{y}\" rx=\"{}\" ry=\"5.2\" fill=\"{}\" {}/><path d=\"M{} {}v2.8M{} {}v2.8\" fill=\"none\" {} opacity=\".55\"/>",
            self.sole,
            pet.fur.paw,
            line(1.8, pet.fur.contour),
            x + self.sole * 0.2,
            y + 1.4,
            x + self.sole * 0.58,
            y + 1.0,
            line(1.3, pet.fur.contour),
        )
    }
}

/// O corpo e as patas do lado de cá, num contorno só: sem emenda entre a pata e a barriga.
fn standing(pet: &Pet, legs: &[Leg]) -> String {
    let (fur, stance) = (&pet.fur, &pet.build.stance);
    let shins = |width: f32, color: &str| {
        let stroke = line(width, color);
        legs.iter().fold(String::new(), |mut art, leg| {
            let _ = write!(art, "<path d=\"{}\" fill=\"none\" {stroke}/>", leg.shin());
            art
        })
    };
    let socks = stance.sock.map_or_else(String::new, |sock| {
        legs.iter().fold(String::new(), |mut art, leg| {
            let (x, y) = leg.foot;
            let _ = write!(
                art,
                "<path d=\"M{} {}L{x} {}\" fill=\"none\" {}/>",
                x - leg.hock * 0.3,
                y - 9.0,
                y - 4.0,
                line(stance.thick, sock)
            );
            art
        })
    });
    format!(
        "{}<path d=\"{torso}\" fill=\"none\" {}/><clipPath id=\"flank\"><path d=\"{torso}\"/></clipPath><path d=\"{torso}\" fill=\"{}\"/><g clip-path=\"url(#flank)\">{}<g transform=\"{FLANK}\">{}</g></g>{}{socks}{}",
        shins(stance.thick + EDGE * 2.0, fur.contour),
        line(EDGE * 2.0, fur.contour),
        fur.base,
        pet.underside(
            (stance.legs.0.midpoint(stance.legs.1), stance.hip + 11.0),
            (26.0, 12.0)
        ) + &pet.underside((stance.legs.1 + 13.0, stance.hip + 4.0), (12.0, 14.0)),
        (pet.build.marks)(fur, Part::Flank),
        shins(stance.thick, pet.sleeve()),
        legs.iter().map(|leg| leg.paw(pet)).collect::<String>(),
        torso = stance.torso,
    )
}

/// Pata do outro lado: a mesma, na sombra.
fn far_leg(pet: &Pet, leg: &Leg) -> String {
    let (path, width) = (leg.shin(), pet.build.stance.thick);
    format!(
        "{}<path d=\"{path}\" fill=\"none\" {} opacity=\".22\"/>{}<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"4.6\" fill=\"{INK}\" opacity=\".22\"/>",
        limb(&path, pet.sleeve(), width, pet.fur.contour),
        line(width, INK),
        leg.paw(pet),
        leg.foot.0 + leg.sole * 0.2,
        leg.foot.1,
        leg.sole - 1.0,
    )
}

/// Cabeça de quem anda, com a cara virada para a frente do caminho.
fn leading_head(pet: &Pet, m: Moment) -> String {
    let stance = &pet.build.stance;
    let ((x, y), scale) = (stance.head, stance.skull);
    let pose = Head {
        turn: stance.turn,
        alone: true,
        ..Head::REST
    };
    format!(
        "<g transform=\"translate({} {}) scale({scale})\">{}{}</g>",
        60.0_f32.mul_add(-scale, x),
        47.0_f32.mul_add(-scale, y),
        pet.neck(),
        pet.head(pose.at(m)),
    )
}

/// O rabo, na anca de quem anda.
fn tail_behind(pet: &Pet, m: Moment) -> String {
    let (x, y) = pet.build.stance.tail;
    format!(
        "<g transform=\"translate({x} {y})\">{}</g>",
        pet.tail(TailAt::Walk, m)
    )
}

/// Quatro passos: as patas em diagonal vão juntas.
fn stepping(pet: &Pet, m: Moment) -> String {
    let (swing, rise) = match m.step {
        0 => (6.0, 0.0),
        1 => (0.0, 4.0),
        2 => (-6.0, 0.0),
        _ => (0.0, -4.0),
    };
    let stance = &pet.build.stance;
    let (hind, fore) = stance.legs;
    let leg = |x: f32, side: f32, hock: f32| Leg {
        hip: (x, stance.hip),
        foot: (x + swing * side, FLOOR - (rise * side).max(0.0)),
        sole: stance.thick * 0.7,
        hock,
    };
    let bob = if m.step % 2 == 1 { -1.4 } else { 0.0 };
    format!(
        "{}{}<g transform=\"translate(0 {bob})\">{}{}{}{}</g>",
        far_leg(pet, &leg(hind + 9.0, -1.0, stance.hock)),
        far_leg(pet, &leg(fore + 8.0, 1.0, 0.0)),
        tail_behind(pet, m),
        standing(pet, &[leg(hind, 1.0, stance.hock), leg(fore, -1.0, 0.0)]),
        pet.over(TailAt::Walk, m),
        leading_head(pet, m),
    )
}

/// Um pulo em quatro tempos: junta, empurra, voa e pousa.
fn hopping(pet: &Pet, m: Moment) -> String {
    let (lift, tilt, back, reach) = match m.step {
        0 => (0.0, 0.0, 0.0, 0.0),
        1 => (6.0, -9.0, -9.0, 4.0),
        2 => (10.0, 0.0, -12.0, 9.0),
        _ => (4.0, 8.0, 4.0, 4.0),
    };
    let stance = &pet.build.stance;
    let (hind, fore) = stance.legs;
    let front = |x: f32| Leg {
        hip: (x, stance.hip),
        foot: (x + reach, FLOOR),
        sole: 6.5,
        hock: 0.0,
    };
    let foot = Leg {
        hip: (hind - 4.0, 92.0),
        foot: (hind + back, FLOOR),
        sole: 13.0,
        hock: 0.0,
    };
    let thigh = format!(
        "<path d=\"M{} 74C{} 70 {} 82 {} 94\" fill=\"none\" {}/>",
        hind - 4.0,
        hind + 12.0,
        hind + 18.0,
        hind + 9.0,
        line(1.7, pet.fur.contour),
    );
    format!(
        "<g transform=\"translate(0 -{lift}) rotate({tilt} 66 92)\">{}{}{}{thigh}{}</g>",
        far_leg(pet, &front(fore + 8.0)),
        tail_behind(pet, m),
        standing(pet, &[foot, front(fore)]),
        leading_head(pet, m),
    )
}

/// De pé, jogando o peso de uma perna para a outra.
fn waddling(pet: &Pet, m: Moment) -> String {
    let (lean, lift) = match m.step {
        0 => (5.0_f32, 0.0),
        2 => (-5.0, 0.0),
        _ => (0.0, 2.5),
    };
    let head = Head {
        turn: 4.0,
        ..Head::REST
    };
    format!(
        "<g transform=\"translate(13 -3) rotate({lean} 60 108)\"><g transform=\"translate(0 -{lift})\">{}{}{}{}{}</g></g>",
        pet.tail(TailAt::Walk, m),
        legs::bird_feet(pet, (lean.max(0.0) * 0.8, (-lean).max(0.0) * 0.8)),
        pet.body(),
        pet.over(TailAt::Walk, m),
        pet.dressed_head(head.at(m)),
    )
}

/// Sentado no ar, inclinado para onde vai.
fn hovering(pet: &Pet, m: Moment) -> String {
    let bob = [0.0, 3.0, 5.0, 3.0][usize::from(m.step % 4)];
    format!(
        "<g transform=\"translate(13 {}) rotate(6 60 80)\">{}</g>",
        -4.0 - bob,
        sitting(
            pet,
            TailAt::Rest,
            Head {
                turn: 3.0,
                ..Head::REST
            },
            m
        )
    )
}

/// De quatro patas, de lado, indo para a direita.
fn walking(pet: &Pet, m: Moment) -> String {
    let art = match pet.build.stance.gait {
        Gait::Step => stepping(pet, m),
        Gait::Hop => hopping(pet, m),
        Gait::Waddle => waddling(pet, m),
        Gait::Hover => hovering(pet, m),
        Gait::Swim => axolotl::swimming(pet, &leading_head(pet, m), m),
    };
    // Dentro da bolha não há chão em que fazer sombra.
    let art = if pet.build.stance.gait == Gait::Swim {
        art
    } else {
        format!(
            "<ellipse cx=\"72\" cy=\"110\" rx=\"46\" ry=\"4\" fill=\"#000\" opacity=\".13\"/>{art}"
        )
    };
    if m.flip {
        format!("<g transform=\"translate(146 0) scale(-1 1)\">{art}</g>")
    } else {
        art
    }
}

fn peeking(pet: &Pet, m: Moment) -> String {
    // Chamando a atenção, bate uma pata de cada vez.
    let tap = f32::from(m.tail) * 2.5;
    let pose = Head {
        alone: true,
        // A cabeça pequena da calopsita desce até as mãos.
        transform: if pet.build.seat == Seat::Perched {
            "translate(0 9)"
        } else {
            ""
        },
        ..Head::REST
    };
    pet.head(pose.at(m))
        + &pet.hand(34.0, 74.0 - tap.max(0.0), (11.0, 7.0))
        + &pet.hand(86.0, 74.0 + tap.min(0.0), (11.0, 7.0))
}

/// A pose pronta. Um bicho menor encolhe em volta do ponto em que toca o chão.
pub(super) fn draw(pet: &Pet, pose: PetPose, m: Moment) -> String {
    let ground = match pose {
        PetPose::Ledge | PetPose::LedgeLook => (60.0, 111.0),
        PetPose::Peek => (60.0, 82.0),
        PetPose::Sleep | PetPose::Nap => (68.0, 112.0),
        PetPose::Walk => (73.0, 110.0),
        _ => (60.0, 113.0),
    };
    let on_floor = matches!(
        pose,
        PetPose::Sit | PetPose::Look | PetPose::Yawn | PetPose::Read | PetPose::Cheer
    );
    let in_bubble = pet.build.stance.gait == Gait::Swim;
    let art = match pose {
        // A bolha pousa na beirada, com ele sentado dentro.
        PetPose::Ledge if in_bubble => sitting(pet, TailAt::Rest, Head::REST, m),
        PetPose::LedgeLook if in_bubble => sitting(pet, TailAt::Curious, Head::CURIOUS, m),
        PetPose::Sit => sitting(pet, TailAt::Rest, Head::REST, m),
        PetPose::Look => sitting(pet, TailAt::Curious, Head::CURIOUS, m),
        PetPose::Yawn => {
            let pose = Head {
                transform: "translate(0 3) rotate(-7 60 68)",
                eyes: Eyes::Half,
                mouth: Mouth::Yawn,
                ears: 9.0,
                gape: 1.0 - f32::from(m.step) * 0.5,
                ..Head::REST
            };
            sitting(pet, TailAt::Low, pose, m)
                + &snore((96.0, 22.0), 8.0)
                + &snore((108.0, 6.0), 6.0)
        }
        PetPose::Ledge => on_ledge(pet, Head::REST, m),
        PetPose::LedgeLook => on_ledge(pet, Head::CURIOUS, m),
        PetPose::Read => reading(pet, m),
        PetPose::Sleep | PetPose::Nap => asleep(pet, m),
        PetPose::Cheer => cheering(pet, m),
        PetPose::Peek => peeking(pet, m),
        PetPose::Walk => walking(pet, m),
    };
    let around = pet
        .build
        .aura
        .map_or_else(Aura::default, |aura| aura(pose, m));
    let art = around.behind + &art + &around.front;
    let art = if let Some(place) = around.place {
        format!("<g transform=\"{place}\">{art}</g>")
    } else if on_floor {
        pet.sized(ground, GROUND.to_string() + &art)
    } else {
        pet.sized(ground, art)
    };
    if pose == PetPose::Nap {
        CUSHION.to_string() + &art
    } else {
        art
    }
}
