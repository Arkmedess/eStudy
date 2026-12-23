//! Enfeites do Jardim ganhos em Conquistas. Nascem com o pé na origem, como as plantas.

use estudy_domain::Ornament;

use crate::plants::Pen;

const INK: &str = "#3b2c25";
const OUTLINE: f32 = 2.4;

/// Recorte que cabe qualquer enfeite: `x`, `y`, largura e altura.
pub(crate) const FRAME: [f32; 4] = [-54.0, -100.0, 108.0, 108.0];

fn part(pen: &mut Pen, path: &str, color: &str) {
    pen.fill(path, color);
    pen.line(path, INK, OUTLINE);
}

pub(crate) fn draw(pen: &mut Pen, ornament: Ornament) {
    match ornament {
        Ornament::Lantern => lantern(pen),
        Ornament::Bench => bench(pen),
        Ornament::Birdhouse => birdhouse(pen),
        Ornament::Pond => pond(pen),
    }
}

fn shade(pen: &mut Pen, reach: f32) {
    pen.0.push_str("<g opacity=\".16\">");
    pen.oval((0.0, 1.0), (reach, 5.0), "#000000");
    pen.0.push_str("</g>");
}

fn lantern(pen: &mut Pen) {
    shade(pen, 30.0);
    part(pen, "M-14 -34H14L18 0H-18Z", "#a9a79f");
    part(pen, "M-18 -68H18V-34H-18Z", "#a9a79f");
    part(pen, "M-16 -82H16L22 -68H-22Z", "#a9a79f");
    part(pen, "M-6 -82q6 -14 12 0Z", "#a9a79f");
    part(pen, "M-11 -62H11V-40H-11Z", "#ffd878");
}

fn bench(pen: &mut Pen) {
    shade(pen, 46.0);
    part(pen, "M-36 -24h8V0h-8ZM28 -24h8V0h-8Z", "#8a6446");
    part(pen, "M-40 -64H40v9H-40ZM-40 -50H40v9H-40Z", "#b98557");
    part(pen, "M-44 -34H44v10H-44Z", "#cf9b6b");
}

fn birdhouse(pen: &mut Pen) {
    shade(pen, 18.0);
    part(pen, "M-4 -42H4V0H-4Z", "#8a6446");
    part(pen, "M-24 -72H24V-36H-24Z", "#e9b98a");
    part(pen, "M-32 -70L0 -96L32 -70Z", "#c96a52");
    pen.dot(0.0, -56.0, 8.0, INK);
    part(pen, "M-2 -43h4v6h-4Z", "#8a6446");
}

fn pond(pen: &mut Pen) {
    part(
        pen,
        "M-48 -22C-48 -42 -24 -46 0 -46S48 -42 48 -22S24 0 0 0S-48 -2 -48 -22Z",
        "#a9a79f",
    );
    part(
        pen,
        "M-38 -22C-38 -36 -20 -38 0 -38S38 -36 38 -22S18 -7 0 -7S-38 -8 -38 -22Z",
        "#8cc4d6",
    );
    pen.line("M-26 -24q8 -4 16 0M6 -16q8 -4 16 0", "#ffffff", OUTLINE);
    part(pen, "M10 -28a10 5 0 1 0 12 -3l-5 3Z", "#6d9c5e");
}
