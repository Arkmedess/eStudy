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
