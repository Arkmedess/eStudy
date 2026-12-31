//! O que cada identificador do catálogo muda na aparência.

use estudy_ui_kit::{ClockFace, Neckwear, PetCoat, Scene, ShelfWood, ThemePreset};

use crate::shared::theme_thumb::WallArt;

/// Peça que o app sabe desenhar e equipar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Piece {
    /// Tema inteiro.
    Theme(ThemePreset),
    /// Fundo da Início fixo; `None` acompanha o tema.
    Wall(Option<WallArt>),
    /// Mostrador do foco.
    Clock(ClockFace),
    /// Pelagem.
    Pet(PetCoat),
    /// O que vai no pescoço.
    Neck(Neckwear),
    /// Óculos.
    Glasses,
    /// Coroa de vaga-lumes.
    Wreath,
    /// Madeira das estantes.
    Shelf(ShelfWood),
}

const PIECES: &[(&str, Piece)] = &[
    ("tema_oliva", Piece::Theme(ThemePreset::OlivaOrganico)),
    ("tema_menta", Piece::Theme(ThemePreset::EstudyMenta)),
    ("tema_cyber", Piece::Theme(ThemePreset::CyberMinimalist)),
    ("tema_amber", Piece::Theme(ThemePreset::SolarAmber)),
    ("tema_sakura", Piece::Theme(ThemePreset::VelvetSakura)),
    ("tema_lavanda", Piece::Theme(ThemePreset::Lavanda)),
    ("tema_barro", Piece::Theme(ThemePreset::Barro)),
    ("tema_aquario", Piece::Theme(ThemePreset::Aquario)),
    ("tema_navegacao", Piece::Theme(ThemePreset::Navegacao)),
    ("tema_fliperama", Piece::Theme(ThemePreset::Fliperama)),
    ("fundo_tema", Piece::Wall(None)),
    ("fundo_colinas", Piece::Wall(Some(WallArt::Hills))),
    ("fundo_mar", Piece::Wall(Some(WallArt::Scene(Scene::Sea)))),
    (
        "fundo_cidade",
        Piece::Wall(Some(WallArt::Scene(Scene::City))),
    ),
    ("fundo_cafe", Piece::Wall(Some(WallArt::Scene(Scene::Cafe)))),
    (
        "fundo_cerejeiras",
        Piece::Wall(Some(WallArt::Scene(Scene::Cherry))),
    ),
    ("fundo_papel", Piece::Wall(Some(WallArt::Paper))),
    ("fundo_liso", Piece::Wall(Some(WallArt::Plain))),
    (
        "fundo_floresta",
        Piece::Wall(Some(WallArt::Scene(Scene::Forest))),
    ),
    ("fundo_neve", Piece::Wall(Some(WallArt::Scene(Scene::Snow)))),
    (
        "fundo_aurora",
        Piece::Wall(Some(WallArt::Scene(Scene::Aurora))),
    ),
    (
        "fundo_recife",
        Piece::Wall(Some(WallArt::Scene(Scene::Reef))),
    ),
    (
        "fundo_carta",
        Piece::Wall(Some(WallArt::Scene(Scene::Chart))),
    ),
    (
        "fundo_fliperama",
        Piece::Wall(Some(WallArt::Scene(Scene::Arcade))),
    ),
    ("relogio_marcas", Piece::Clock(ClockFace::Marks)),
    ("relogio_anel", Piece::Clock(ClockFace::Ring)),
    ("relogio_orbita", Piece::Clock(ClockFace::Orbit)),
    ("relogio_cozinha", Piece::Clock(ClockFace::Kitchen)),
    ("relogio_flor", Piece::Clock(ClockFace::Flower)),
    ("relogio_folhas", Piece::Clock(ClockFace::Leaves)),
    ("relogio_neve", Piece::Clock(ClockFace::Snowflake)),
    ("relogio_velas", Piece::Clock(ClockFace::Candles)),
    ("relogio_vinil", Piece::Clock(ClockFace::Vinyl)),
    ("relogio_luas", Piece::Clock(ClockFace::Moons)),
    ("relogio_trem", Piece::Clock(ClockFace::Train)),
    ("relogio_carpas", Piece::Clock(ClockFace::Koi)),
    ("relogio_ampulheta", Piece::Clock(ClockFace::Hourglass)),
    ("relogio_eclipse", Piece::Clock(ClockFace::Eclipse)),
    ("relogio_bolhas", Piece::Clock(ClockFace::Bubbles)),
    ("relogio_ventos", Piece::Clock(ClockFace::Compass)),
    ("relogio_ficha", Piece::Clock(ClockFace::Coin)),
    ("gato_tricolor", Piece::Pet(PetCoat::Calico)),
    ("gato_laranja", Piece::Pet(PetCoat::Ginger)),
    ("gato_smoking", Piece::Pet(PetCoat::Tuxedo)),
    ("gato_cinza", Piece::Pet(PetCoat::Gray)),
    ("gato_preto", Piece::Pet(PetCoat::Black)),
    ("gato_siames", Piece::Pet(PetCoat::Siamese)),
    ("cachorro", Piece::Pet(PetCoat::Dog)),
    ("coelho", Piece::Pet(PetCoat::Rabbit)),
    ("capivara", Piece::Pet(PetCoat::Capybara)),
    ("raposa", Piece::Pet(PetCoat::Fox)),
    ("pinguim", Piece::Pet(PetCoat::Penguin)),
    ("panda", Piece::Pet(PetCoat::Panda)),
    ("calopsita", Piece::Pet(PetCoat::Cockatiel)),
    ("leao", Piece::Pet(PetCoat::Lion)),
    ("axolote", Piece::Pet(PetCoat::Axolotl)),
    ("cometa", Piece::Pet(PetCoat::Comet)),
    ("nebula", Piece::Pet(PetCoat::Nebula)),
    ("acessorio_coleira", Piece::Neck(Neckwear::Collar)),
    ("acessorio_laco", Piece::Neck(Neckwear::Bow)),
    ("acessorio_cachecol", Piece::Neck(Neckwear::Scarf)),
    ("acessorio_bandana", Piece::Neck(Neckwear::Bandana)),
    ("acessorio_flores", Piece::Neck(Neckwear::Flowers)),
    ("acessorio_lua", Piece::Neck(Neckwear::Moon)),
    ("acessorio_marinheiro", Piece::Neck(Neckwear::Sailor)),
    ("acessorio_oculos", Piece::Glasses),
    ("acessorio_coroa", Piece::Wreath),
    ("tabua_madeira", Piece::Shelf(ShelfWood::Theme)),
    ("tabua_areia", Piece::Shelf(ShelfWood::Sand)),
    ("tabua_rosada", Piece::Shelf(ShelfWood::Rose)),
    ("tabua_anil", Piece::Shelf(ShelfWood::Indigo)),
    ("tabua_nogueira", Piece::Shelf(ShelfWood::Walnut)),
    ("tabua_musgo", Piece::Shelf(ShelfWood::Moss)),
    ("tabua_ebano", Piece::Shelf(ShelfWood::Ebony)),
    ("tabua_coral", Piece::Shelf(ShelfWood::Coral)),
    ("tabua_neon", Piece::Shelf(ShelfWood::Neon)),
];

/// Peça do item; `None` para conjunto ou item que saiu do app.
#[must_use]
pub fn piece_of(key: &str) -> Option<Piece> {
    let found = PIECES.iter().find(|(known, _)| *known == key);
    found.map(|(_, piece)| *piece)
}

/// Identificador da peça no catálogo.
pub(crate) fn key_of(piece: Piece) -> Option<&'static str> {
    let found = PIECES.iter().find(|(_, known)| *known == piece);
    found.map(|(key, _)| *key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use estudy_domain::{CATALOG, find_item};

    #[test]
    fn everything_for_sale_can_be_delivered() {
        for item in CATALOG {
            let piece = piece_of(item.key);
            assert!(piece.is_some(), "{}", item.key);
            if let Some(Piece::Pet(coat)) = piece {
                assert_eq!(coat.rarity(), item.rarity, "{}", item.key);
            }
        }
        for (key, piece) in PIECES {
            assert!(find_item(key).is_some(), "{key}");
            assert_eq!(key_of(*piece), Some(*key));
        }
    }
}
