//! O que o pet usa na cabeça, sobre a cara já desenhada.

use std::fmt::Write as _;

use estudy_domain::Headwear;

use super::parts::{INK, line, outline};

pub(super) fn draw(wear: Headwear) -> String {
    let ink = outline(INK);
    match wear {
        Headwear::Flower => flower(),
        Headwear::WoolHat => format!(
            "<path d=\"M34 30C35 12 48 8 60 8S85 12 86 30C70 24 50 24 34 30Z\" fill=\"#c96a52\" {ink}/><path d=\"M33 31C50 24 70 24 87 31L85 37C69 31 51 31 35 37Z\" fill=\"#f3e3cf\" {ink}/><circle cx=\"60\" cy=\"8.5\" r=\"5.6\" fill=\"#f3e3cf\" {ink}/>"
        ),
        Headwear::GradCap => format!(
            "<path d=\"M42 22v9q18 8 36 0v-9Z\" fill=\"#34414f\" {ink}/><path d=\"M60 5L95 17L60 29L25 17Z\" fill=\"#43546a\" {ink}/><path d=\"M60 17L86 21V36\" fill=\"none\" {}/><circle cx=\"86\" cy=\"38\" r=\"3.4\" fill=\"#e9a94b\"/>",
            line(2.0, "#e9a94b"),
        ),
        Headwear::StrawHat => format!(
            "<path d=\"M40 26C41 8 50 4 60 4S79 8 80 26Z\" fill=\"#ecc878\" {ink}/><path d=\"M40 20h40v7H40Z\" fill=\"#c9574f\" {ink}/><path d=\"M16 30C28 22 92 22 104 30C92 38 28 38 16 30Z\" fill=\"#ecc878\" {ink}/>"
        ),
        Headwear::Headphones => {
            let band = "M25 48C22 4 98 4 95 48";
            format!(
                "<path d=\"{band}\" fill=\"none\" {}/><path d=\"{band}\" fill=\"none\" {}/><path d=\"M18 40h11v22H18q-5-11 0-22ZM102 40H91v22h11q5-11 0-22Z\" fill=\"#5f8f8b\" {ink}/>",
                line(8.4, INK),
                line(4.0, "#5f8f8b"),
            )
        }
    }
}

/// Coroa trançada de galhos, com folhas, florzinhas e vaga-lumes que acendem em sequência.
pub(super) fn wreath(flair: u8) -> String {
    /// Altura da coroa naquele ponto da testa.
    fn band(x: f32) -> f32 {
        let across = (x - 60.0) / 31.0;
        4.0f32.mul_add(across * across, 23.0)
    }
    let vine = "M29 27Q60 19 91 27";
    let mut art = format!(
        "<path d=\"{vine}\" fill=\"none\" {}/><path d=\"{vine}\" fill=\"none\" {}/><path d=\"M29 25.5Q38 27.5 46 21.5T62 23T78 21.5T91 25.5\" fill=\"none\" {}/>",
        line(6.4, "#3a2618"),
        line(3.8, "#8a6340"),
        line(1.8, "#c79a68"),
    );
    for (slot, x) in (0_u8..).zip([31.0, 38.0, 45.0, 52.0, 60.0, 68.0, 75.0, 82.0, 89.0]) {
        let y = band(x);
        let lean = (x - 60.0) * 1.3;
        let up = slot % 2 == 0;
        let (turn, fill) = if up {
            (lean - 16.0, "#7fb45c")
        } else {
            (lean + 150.0, "#578f4c")
        };
        let _ = write!(
            art,
            "<path d=\"M0 0C-5 -4 -4 -10 0 -13C4 -10 5 -4 0 0Z\" fill=\"{fill}\" {} transform=\"translate({x} {y}) rotate({turn})\"/>",
            line(1.2, "#2f5a30"),
        );
    }
    for (x, fill) in [(41.0, "#f7c6dd"), (60.0, "#ffffff"), (79.0, "#f7c6dd")] {
        let _ = write!(art, "<g transform=\"translate({x} {})\">", band(x) + 1.0);
        for turn in [0, 72, 144, 216, 288] {
            let _ = write!(
                art,
                "<ellipse cy=\"-3\" rx=\"2.1\" ry=\"3\" fill=\"{fill}\" {} transform=\"rotate({turn})\"/>",
                line(0.7, "#8a5f78"),
            );
        }
        art += "<circle r=\"1.7\" fill=\"#f2b338\"/></g>";
    }
    for (slot, (x, y)) in (0_u8..).zip([
        (24.0, 13.0),
        (42.0, 5.0),
        (60.0, 9.0),
        (78.0, 4.0),
        (96.0, 13.0),
    ]) {
        // A luz corre de um lado para o outro; em repouso, todos brilham um pouco.
        let near = (flair % 8)
            .abs_diff(slot * 2)
            .min(8 - (flair % 8).abs_diff(slot * 2));
        let (halo, lamp) = if flair == 0 {
            (6.5, 0.34)
        } else {
            [(9.0, 0.6), (7.0, 0.42), (5.0, 0.2)][usize::from(near.min(2))]
        };
        let _ = write!(
            art,
            "<circle cx=\"{x}\" cy=\"{}\" r=\"{halo}\" fill=\"#ffe26a\" opacity=\"{lamp}\"/><g transform=\"translate({x} {y})\"><ellipse cx=\"-2.4\" cy=\"-1.6\" rx=\"2.9\" ry=\"1.4\" fill=\"#eef6ff\" transform=\"rotate(35 -2.4 -1.6)\"/><ellipse cx=\"2.4\" cy=\"-1.6\" rx=\"2.9\" ry=\"1.4\" fill=\"#eef6ff\" transform=\"rotate(-35 2.4 -1.6)\"/><ellipse cy=\"2.6\" rx=\"1.9\" ry=\"2.6\" fill=\"#fff3a0\" {}/><circle r=\"1.7\" fill=\"#33261c\"/></g>",
            y + 2.0,
            line(0.6, "#b98a1e"),
        );
    }
    art
}

fn flower() -> String {
    let mut art = "<g transform=\"translate(36 26)\">".to_string();
    for turn in [0, 72, 144, 216, 288] {
        let _ = write!(
            art,
            "<ellipse cx=\"0\" cy=\"-6.5\" rx=\"4.6\" ry=\"6.4\" fill=\"#f7a9bd\" {} transform=\"rotate({turn})\"/>",
            line(1.5, INK)
        );
    }
    let _ = write!(
        art,
        "<circle r=\"3.6\" fill=\"#f7d36b\" {}/></g>",
        line(1.4, INK)
    );
    art
}
