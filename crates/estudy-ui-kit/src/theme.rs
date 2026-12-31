//! Tokens visuais, os presets WCAG 2.2 AA e slots cosméticos do eStudy.

use iced::gradient::Linear;
use iced::overlay::menu;
use iced::widget::{button, container, pick_list, scrollable, slider, text_input};
use iced::{Background, Border, Color, Font, Gradient, Radians, Shadow, Vector, border};

use crate::fonts::{FONT_MONO_MEDIUM, FONT_SANS_BOLD, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM};
use crate::pet::Companion;
use crate::scene::Scene;

/// Unidade base de espaçamento (`4px`).
pub const SPACE_1: f32 = 4.0;
/// Espaçamento compacto (`8px`).
pub const SPACE_2: f32 = 8.0;
/// Espaçamento padrão entre controles (`12px`).
pub const SPACE_3: f32 = 12.0;
/// Padding interno de painéis/cartões (`16px`).
pub const SPACE_4: f32 = 16.0;
/// Padding generoso para cartões principais (`20px`).
pub const SPACE_5: f32 = 20.0;
/// Margem entre colunas principais (`24px`).
pub const SPACE_6: f32 = 24.0;
/// Espaçamento amplo de seção (`32px`).
pub const SPACE_8: f32 = 32.0;

/// Altura fixa da barra superior discreta legada (`50px`).
pub const TOPBAR_HEIGHT: f32 = 50.0;
/// Largura padrão da barra lateral principal expandida (`216px`).
pub const SIDEBAR_WIDTH: f32 = 216.0;
/// Largura da barra lateral principal recolhida em trilho limpo de ícones (`58px`).
pub const SIDEBAR_COMPACT_WIDTH: f32 = 58.0;

/// Raio amplo e orgânico de gavetas flutuantes (`20px`).
pub const RADIUS_DRAWER: f32 = 20.0;
/// Raio amplo e orgânico de cartões principais (`16px`).
pub const RADIUS_CARD: f32 = 16.0;

/// Recuo entre a borda de um bloco e o conteúdo (`DESIGN.md` §2.1).
pub const INSET_BLOCK: f32 = 16.0;
/// Recuo de colunas estreitas, `[vertical, horizontal]`.
pub const INSET_COLUMN: [f32; 2] = [12.0, 8.0];
/// Recuo do texto em cartões.
pub const INSET_CARD: [f32; 2] = [12.0, 14.0];
/// Recuo do texto em compromissos, faixas e botões com texto.
pub const INSET_CHIP: [f32; 2] = [10.0, 14.0];
/// Raio externo de painéis e gavetas (`12px`).
pub const RADIUS_PANEL: f32 = 12.0;
/// Raio de controles internos (`10px`, mantendo concentricidade).
pub const RADIUS_CONTROL: f32 = 10.0;
/// Raio de badges e chips compactos (`6px`).
pub const RADIUS_CHIP: f32 = 6.0;
/// Raio completo para pílulas, tags e seletores segmentados (`999px`).
pub const RADIUS_PILL: f32 = 999.0;

/// Mostrador do relógio de foco.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ClockFace {
    /// Anel com marcas de minuto.
    Marks,
    /// Anel liso.
    Ring,
    /// Lua em órbita.
    Orbit,
    /// Temporizador de cozinha.
    Kitchen,
    /// Doze pétalas.
    Flower,
    /// Coroa de folhas.
    Leaves,
    /// Cristal de neve de seis pontas.
    Snowflake,
    /// Bolo com doze velas.
    Candles,
    /// Disco de vinil.
    Vinyl,
    /// Doze fases da lua.
    Moons,
    /// Trenzinho em volta do mostrador.
    Train,
    /// Lago com duas carpas.
    Koi,
    /// Ampulheta de areia estelar.
    Hourglass,
    /// Eclipse do sol, com a coroa.
    Eclipse,
    /// Bolhas de ar.
    Bubbles,
    /// Rosa dos ventos.
    Compass,
    /// Ficha de fliperama.
    Coin,
}

impl ClockFace {
    /// Todos os mostradores.
    pub const ALL: [Self; 17] = [
        Self::Marks,
        Self::Ring,
        Self::Orbit,
        Self::Kitchen,
        Self::Flower,
        Self::Leaves,
        Self::Snowflake,
        Self::Candles,
        Self::Vinyl,
        Self::Moons,
        Self::Train,
        Self::Koi,
        Self::Hourglass,
        Self::Eclipse,
        Self::Bubbles,
        Self::Compass,
        Self::Coin,
    ];

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Marks => "Marcas",
            Self::Ring => "Anel liso",
            Self::Orbit => "Órbita",
            Self::Kitchen => "Cozinha",
            Self::Flower => "Flor",
            Self::Leaves => "Folhas",
            Self::Snowflake => "Cristal de neve",
            Self::Candles => "Velas",
            Self::Vinyl => "Vinil",
            Self::Moons => "Fases da lua",
            Self::Train => "Trenzinho",
            Self::Koi => "Carpas",
            Self::Hourglass => "Ampulheta",
            Self::Eclipse => "Eclipse",
            Self::Bubbles => "Bolhas",
            Self::Compass => "Rosa dos ventos",
            Self::Coin => "Ficha",
        }
    }
}

/// Presets oficiais de tema do eStudy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemePreset {
    /// Oliva Orgânico (padrão acolhedor).
    OlivaOrganico,
    /// eStudy Menta.
    EstudyMenta,
    /// Cyber Minimalist.
    CyberMinimalist,
    /// Solar Amber.
    SolarAmber,
    /// Velvet Sakura.
    VelvetSakura,
    /// Lavanda, vendido na loja.
    Lavanda,
    /// Barro, vendido na loja.
    Barro,
    /// Aquário: vidro, bolhas e um recife no topo.
    Aquario,
    /// Carta náutica: pergaminho, serifa e tinta.
    Navegacao,
    /// Fliperama: néon, pontos e letra de máquina.
    Fliperama,
}

impl ThemePreset {
    /// Presets que vêm com o app.
    pub const ALL: [Self; 5] = [
        Self::OlivaOrganico,
        Self::EstudyMenta,
        Self::CyberMinimalist,
        Self::SolarAmber,
        Self::VelvetSakura,
    ];

    /// Presets que só entram depois de comprados na loja.
    pub const PAID: [Self; 5] = [
        Self::Lavanda,
        Self::Barro,
        Self::Aquario,
        Self::Navegacao,
        Self::Fliperama,
    ];

    /// Nome legível exibido na interface.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OlivaOrganico => "Jardim de oliva",
            Self::EstudyMenta => "Beira-mar",
            Self::CyberMinimalist => "Noite de estudo",
            Self::SolarAmber => "Café da tarde",
            Self::VelvetSakura => "Cerejeira",
            Self::Lavanda => "Lavanda",
            Self::Barro => "Barro",
            Self::Aquario => "Aquário",
            Self::Navegacao => "Carta náutica",
            Self::Fliperama => "Fliperama",
        }
    }

    /// Mostrador que combina com o tema.
    #[must_use]
    pub const fn clock(self) -> ClockFace {
        match self {
            Self::OlivaOrganico | Self::Barro => ClockFace::Marks,
            Self::EstudyMenta | Self::Lavanda => ClockFace::Ring,
            Self::CyberMinimalist => ClockFace::Orbit,
            Self::SolarAmber => ClockFace::Kitchen,
            Self::VelvetSakura => ClockFace::Flower,
            Self::Aquario => ClockFace::Bubbles,
            Self::Navegacao => ClockFace::Compass,
            Self::Fliperama => ClockFace::Coin,
        }
    }

    /// Cena da faixa da Início; sem cena, valem as colinas, desenhadas pela própria tela.
    #[must_use]
    pub const fn scene(self) -> Option<Scene> {
        match self {
            Self::OlivaOrganico | Self::Lavanda | Self::Barro => None,
            Self::EstudyMenta => Some(Scene::Sea),
            Self::CyberMinimalist => Some(Scene::City),
            Self::SolarAmber => Some(Scene::Cafe),
            Self::VelvetSakura => Some(Scene::Cherry),
            Self::Aquario => Some(Scene::Reef),
            Self::Navegacao => Some(Scene::Chart),
            Self::Fliperama => Some(Scene::Arcade),
        }
    }

    /// Avança ciclicamente para o próximo preset que vem com o app.
    #[must_use]
    pub fn next(self) -> Self {
        let mut presets = Self::ALL.iter().cycle();
        presets
            .by_ref()
            .take(Self::ALL.len())
            .find(|preset| **preset == self);
        presets.next().copied().unwrap_or(Self::OlivaOrganico)
    }
}

/// Modo de polaridade visual do tema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// Modo claro.
    Light,
    /// Modo escuro.
    Dark,
}

impl ThemeMode {
    /// Todos os modos suportados.
    pub const ALL: [Self; 2] = [Self::Light, Self::Dark];

    /// Alterna entre claro e escuro.
    #[must_use]
    pub const fn toggle(self) -> Self {
        match self {
            Self::Light => Self::Dark,
            Self::Dark => Self::Light,
        }
    }

    /// Nome curto do modo.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Claro",
            Self::Dark => "Escuro",
        }
    }
}

/// Madeira das estantes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShelfWood {
    /// A do tema ativo.
    #[default]
    Theme,
    /// Areia clara.
    Sand,
    /// Cerejeira clara, rosada.
    Rose,
    /// Pintada de anil.
    Indigo,
    /// Nogueira escura.
    Walnut,
    /// Pintada de verde-musgo.
    Moss,
    /// Ébano, quase preta.
    Ebony,
    /// Pintada de coral.
    Coral,
    /// Pintada de violeta de néon.
    Neon,
}

/// Estilos de moldura disponíveis para o Quadro Personalizável da Home.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BoardFrameStyle {
    /// Borda inferior larga estilo foto instantânea.
    Polaroid,
    /// Moldura limpa com canto arredondado suave.
    Photocard,
    /// Borda fina uniforme.
    Clean,
    /// Contraste editorial moderno.
    Moderna,
    /// Madeira suave e respiro orgânico.
    Japandi,
    /// Passe-partout clássico de galeria.
    Museu,
    /// Sem moldura visível.
    Nenhum,
}

impl BoardFrameStyle {
    /// Lista completa de molduras suportadas na v0.1.0.
    pub const ALL: [Self; 7] = [
        Self::Polaroid,
        Self::Photocard,
        Self::Clean,
        Self::Moderna,
        Self::Japandi,
        Self::Museu,
        Self::Nenhum,
    ];

    /// Nome legível da moldura.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Polaroid => "Polaroid",
            Self::Photocard => "Photocard",
            Self::Clean => "Clean",
            Self::Moderna => "Moderna",
            Self::Japandi => "Japandi",
            Self::Museu => "Museu",
            Self::Nenhum => "Nenhum",
        }
    }
}

/// Escala tipográfica configurável pelo usuário em Ajustes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FontScale {
    /// Leitura mais densa (`92%`).
    Compact,
    /// Escala padrão confortável (`100%`).
    #[default]
    Comfortable,
    /// Leitura ampliada (`112%`).
    Large,
    /// Máximo conforto visual (`124%`).
    ExtraLarge,
}

impl FontScale {
    /// Todas as opções disponíveis na tela de Ajustes.
    pub const ALL: [Self; 4] = [
        Self::Compact,
        Self::Comfortable,
        Self::Large,
        Self::ExtraLarge,
    ];

    /// Fator multiplicador aplicado aos tamanhos de fonte.
    #[must_use]
    pub const fn multiplier(self) -> f32 {
        match self {
            Self::Compact => 0.92,
            Self::Comfortable => 1.0,
            Self::Large => 1.12,
            Self::ExtraLarge => 1.24,
        }
    }

    /// Rótulo legível para o usuário.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Compact => "Compacta",
            Self::Comfortable => "Confortável",
            Self::Large => "Grande",
            Self::ExtraLarge => "Ampliada",
        }
    }

    /// Percentual formatado exibido junto à opção.
    #[must_use]
    pub const fn pct_label(self) -> &'static str {
        match self {
            Self::Compact => "92%",
            Self::Comfortable => "100%",
            Self::Large => "112%",
            Self::ExtraLarge => "124%",
        }
    }
}

/// Slots cosméticos modulares combináveis independentemente do tema ativo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CosmeticLoadout {
    /// Preset de tema selecionado.
    pub theme_preset: ThemePreset,
    /// Modo claro ou escuro.
    pub theme_mode: ThemeMode,
    /// Escala global de tamanho de fonte escolhida em Ajustes.
    pub font_scale: FontScale,
    /// Moldura do quadro na coluna direita da Home.
    pub board_frame: BoardFrameStyle,
    /// Mostrador escolhido; `None` acompanha o tema.
    pub clock: Option<ClockFace>,
    /// Madeira das estantes.
    pub shelf: ShelfWood,
}

impl Default for CosmeticLoadout {
    fn default() -> Self {
        Self {
            theme_preset: ThemePreset::OlivaOrganico,
            theme_mode: ThemeMode::Light,
            font_scale: FontScale::Comfortable,
            board_frame: BoardFrameStyle::Japandi,
            clock: None,
            shelf: ShelfWood::Theme,
        }
    }
}

/// Paleta semântica resolvida para renderização em `Iced`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EstudyTheme {
    /// Preset de origem.
    pub preset: ThemePreset,
    /// Modo claro ou escuro.
    pub mode: ThemeMode,
    /// Fator multiplicador aplicado às fontes da interface.
    pub font_scale: f32,
    /// Fundo base da janela.
    pub bg: Color,
    /// Superfície suave intermediária para bandejas, linhas alternadas e apoios leves.
    pub surface_soft: Color,
    /// Superfície de painéis e barra lateral.
    pub panel: Color,
    /// Superfície de cartões elevados.
    pub card: Color,
    /// Superfície de destaque suave em hover.
    pub card_hover: Color,
    /// Borda hairline sutil de 1px.
    pub border_subtle: Color,
    /// Texto principal.
    pub text_primary: Color,
    /// Texto secundário / metadados.
    pub text_muted: Color,
    /// Cor de destaque principal.
    pub accent: Color,
    /// Texto sobre fundo `accent`.
    pub on_accent: Color,
    /// Fundo tonal sutil derivado do `accent`.
    pub accent_subtle: Color,
    /// Cor semântica de sucesso.
    pub success: Color,
    /// Cor semântica de alerta.
    pub warning: Color,
    /// Cor semântica de erro/urgência.
    pub danger: Color,
    /// Mostrador do relógio de foco.
    pub clock: ClockFace,
    /// Madeira das estantes.
    pub shelf: ShelfWood,
    /// O pet e onde ele aparece.
    pub companion: Companion,
}

pub(crate) const fn rgb(hex: u32) -> Color {
    #[allow(clippy::cast_possible_truncation)]
    let r = ((hex >> 16) & 0xff) as u8;
    #[allow(clippy::cast_possible_truncation)]
    let g = ((hex >> 8) & 0xff) as u8;
    #[allow(clippy::cast_possible_truncation)]
    let b = (hex & 0xff) as u8;
    Color::from_rgb8(r, g, b)
}

const fn rgba(hex: u32, alpha: f32) -> Color {
    let base = rgb(hex);
    Color { a: alpha, ..base }
}

impl EstudyTheme {
    /// Constrói o tema correspondente ao par `(preset, mode)` na escala padrão (`100%`).
    #[must_use]
    pub const fn resolve(preset: ThemePreset, mode: ThemeMode) -> Self {
        Self::resolve_with_scale(preset, mode, FontScale::Comfortable)
    }

    /// Constrói o tema correspondente a `(preset, mode, scale)`.
    #[must_use]
    pub const fn resolve_with_scale(
        preset: ThemePreset,
        mode: ThemeMode,
        scale: FontScale,
    ) -> Self {
        let mut resolved = match preset {
            ThemePreset::OlivaOrganico => Self::oliva_organico(mode),
            ThemePreset::EstudyMenta => Self::estudy_menta(mode),
            ThemePreset::CyberMinimalist => Self::cyber_minimalist(mode),
            ThemePreset::SolarAmber => Self::solar_amber(mode),
            ThemePreset::VelvetSakura => Self::velvet_sakura(mode),
            ThemePreset::Lavanda => Self::lavanda(mode),
            ThemePreset::Barro => Self::barro(mode),
            ThemePreset::Aquario => Self::aquario(mode),
            ThemePreset::Navegacao => Self::navegacao(mode),
            ThemePreset::Fliperama => Self::fliperama(mode),
        };
        resolved.font_scale = scale.multiplier();
        resolved
    }

    /// Calcula o tamanho de fonte escalado conforme a preferência do usuário.
    #[must_use]
    pub fn fs(&self, base_px: f32) -> f32 {
        (base_px * self.font_scale).round().max(11.0)
    }

    const fn oliva_organico(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::OlivaOrganico,
                mode,
                rgb(0xf6_f3_ec),
                rgb(0xf1_ed_e3),
                rgb(0xe8_e3_d8),
                rgb(0xff_ff_ff),
                rgb(0xf4_f0_e7),
                rgba(0x1f_26_20, 0.085),
                rgb(0x11_16_12),
                rgb(0x47_54_49),
                rgb(0x37_4c_3b),
                rgb(0xff_ff_ff),
                rgba(0x37_4c_3b, 0.12),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::OlivaOrganico,
                mode,
                rgb(0x10_12_0f),
                rgb(0x1b_20_19),
                rgb(0x16_19_15),
                rgb(0x22_27_20),
                rgb(0x2b_31_28),
                rgba(0xff_ff_ff, 0.11),
                rgb(0xf6_f9_f4),
                rgb(0xc9_d3_c6),
                rgb(0xb2_c9_a8),
                rgb(0x10_12_0f),
                rgba(0xb2_c9_a8, 0.20),
            ),
        }
    }

    const fn estudy_menta(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::make(
                ThemePreset::EstudyMenta,
                mode,
                rgb(0x07_08_0a),
                rgb(0x13_16_1d),
                rgb(0x000e_1016),
                rgb(0x18_1b_24),
                rgb(0x0022_2632),
                rgba(0xff_ff_ff, 0.11),
                rgb(0xf8_fa_fc),
                rgb(0xc3_cf_de),
                rgb(0x86_ef_ac),
                rgb(0x07_08_0a),
                rgba(0x86_ef_ac, 0.18),
            ),
            ThemeMode::Light => Self::make(
                ThemePreset::EstudyMenta,
                mode,
                rgb(0xf4_f7_fa),
                rgb(0xe6_ed_f4),
                rgb(0xe8_ef_f6),
                rgb(0xff_ff_ff),
                rgb(0xed_f3_f9),
                rgba(0x0f_17_2a, 0.10),
                rgb(0x0a_10_1f),
                rgb(0x2c_3a_4e),
                rgb(0x0f_61_2e),
                rgb(0xff_ff_ff),
                rgba(0x0f_61_2e, 0.14),
            ),
        }
    }

    const fn cyber_minimalist(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::make(
                ThemePreset::CyberMinimalist,
                mode,
                rgb(0x05_08_14),
                rgb(0x10_18_2d),
                rgb(0x0b_12_24),
                rgb(0x14_1e_36),
                rgb(0x1c_29_47),
                rgba(0xe2_e8_f0, 0.11),
                rgb(0xf4_f8_fc),
                rgb(0xb2_c1_d6),
                rgb(0x4c_c9_ff),
                rgb(0x04_07_11),
                rgba(0x4c_c9_ff, 0.18),
            ),
            ThemeMode::Light => Self::make(
                ThemePreset::CyberMinimalist,
                mode,
                rgb(0xef_f6_ff),
                rgb(0xdd_eb_fa),
                rgb(0xdf_ed_fc),
                rgb(0xff_ff_ff),
                rgb(0xe8_f2_fe),
                rgba(0x0c_4a_6e, 0.10),
                rgb(0x0b_18_2b),
                rgb(0x27_42_5c),
                rgb(0x02_5e_91),
                rgb(0xff_ff_ff),
                rgba(0x02_5e_91, 0.14),
            ),
        }
    }

    const fn solar_amber(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::make(
                ThemePreset::SolarAmber,
                mode,
                rgb(0x0e_0b_08),
                rgb(0x1e_18_12),
                rgb(0x17_12_0d),
                rgb(0x24_1d_15),
                rgb(0x2f_26_1c),
                rgba(0xfe_f3_c7, 0.11),
                rgb(0xfd_f8_ef),
                rgb(0xd1_c1_ac),
                rgb(0xfc_c7_38),
                rgb(0x0e_0b_08),
                rgba(0xfc_c7_38, 0.18),
            ),
            ThemeMode::Light => Self::make(
                ThemePreset::SolarAmber,
                mode,
                rgb(0xfe_f8_ec),
                rgb(0xf7_ea_cc),
                rgb(0xf9_ed_d1),
                rgb(0xff_ff_ff),
                rgb(0xfc_f2_da),
                rgba(0x78_35_0f, 0.10),
                rgb(0x24_18_0a),
                rgb(0x4b_35_19),
                rgb(0x84_38_0a),
                rgb(0xff_ff_ff),
                rgba(0x84_38_0a, 0.14),
            ),
        }
    }

    const fn velvet_sakura(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Self::make(
                ThemePreset::VelvetSakura,
                mode,
                rgb(0x0d_08_0b),
                rgb(0x1c_12_18),
                rgb(0x16_0e_13),
                rgb(0x23_17_1e),
                rgb(0x2e_1f_28),
                rgba(0xfc_e7_f3, 0.11),
                rgb(0xfd_f3_f8),
                rgb(0xd4_b4_c6),
                rgb(0xf7_86_c0),
                rgb(0x0d_08_0b),
                rgba(0xf7_86_c0, 0.18),
            ),
            ThemeMode::Light => Self::make(
                ThemePreset::VelvetSakura,
                mode,
                rgb(0xfa_f5_f7),
                rgb(0xf5_de_ea),
                rgb(0xf7_e2_ee),
                rgb(0xff_ff_ff),
                rgb(0xf9_ea_f2),
                rgba(0x83_18_43, 0.10),
                rgb(0x24_0d_18),
                rgb(0x52_26_3c),
                rgb(0xaa_14_52),
                rgb(0xff_ff_ff),
                rgba(0xaa_14_52, 0.13),
            ),
        }
    }

    const fn lavanda(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::Lavanda,
                mode,
                rgb(0xf5_f3_fa),
                rgb(0xeb_e7_f5),
                rgb(0xe4_df_f0),
                rgb(0xff_ff_ff),
                rgb(0xf0_ed_f8),
                rgba(0x18_13_27, 0.09),
                rgb(0x18_13_27),
                rgb(0x46_3d_5e),
                rgb(0x56_40_8a),
                rgb(0xff_ff_ff),
                rgba(0x56_40_8a, 0.13),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::Lavanda,
                mode,
                rgb(0x0f_0d_15),
                rgb(0x1b_18_26),
                rgb(0x15_12_1e),
                rgb(0x22_1e_30),
                rgb(0x2b_26_3c),
                rgba(0xff_ff_ff, 0.11),
                rgb(0xf6_f4_fc),
                rgb(0xc7_bf_db),
                rgb(0xbf_a9_f0),
                rgb(0x12_0e_1f),
                rgba(0xbf_a9_f0, 0.18),
            ),
        }
    }

    const fn barro(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::Barro,
                mode,
                rgb(0xf7_f1_ea),
                rgb(0xef_e4_d8),
                rgb(0xea_dc_cd),
                rgb(0xff_fd_fb),
                rgb(0xf4_ec_e2),
                rgba(0x22_15_0e, 0.09),
                rgb(0x22_15_0e),
                rgb(0x52_39_2b),
                rgb(0x8a_3f_26),
                rgb(0xff_ff_ff),
                rgba(0x8a_3f_26, 0.13),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::Barro,
                mode,
                rgb(0x13_0e_0b),
                rgb(0x20_18_13),
                rgb(0x19_13_0f),
                rgb(0x27_1e_18),
                rgb(0x31_26_1e),
                rgba(0xff_ff_ff, 0.11),
                rgb(0xfb_f4_ee),
                rgb(0xd6_c1_b1),
                rgb(0xee_a3_83),
                rgb(0x17_0d_08),
                rgba(0xee_a3_83, 0.18),
            ),
        }
    }

    const fn aquario(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::Aquario,
                mode,
                rgb(0x00E0_F3F6),
                rgb(0x00CF_EAEF),
                rgb(0x00D6_EEF2),
                rgb(0x00FB_FEFF),
                rgb(0x00E4_F4F7),
                rgba(0x000A_4A5E, 0.12),
                rgb(0x0006_222C),
                rgb(0x0021_4855),
                rgb(0x000B_5A75),
                rgb(0x00FF_FFFF),
                rgba(0x000B_5A75, 0.14),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::Aquario,
                mode,
                rgb(0x0006_1A27),
                rgb(0x000C_2534),
                rgb(0x0009_1F2C),
                rgb(0x000F_2C3C),
                rgb(0x0015_394B),
                rgba(0x009F_EAF5, 0.14),
                rgb(0x00F1_FBFE),
                rgb(0x00B7_D8E2),
                rgb(0x006F_DFE8),
                rgb(0x0004_161F),
                rgba(0x006F_DFE8, 0.18),
            ),
        }
    }

    const fn navegacao(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::Navegacao,
                mode,
                rgb(0x00F2_E4C3),
                rgb(0x00F1_E3C3),
                rgb(0x00ED_DDB8),
                rgb(0x00FD_F6E3),
                rgb(0x00F4_E8CB),
                rgba(0x005E_4022, 0.16),
                rgb(0x0027_180A),
                rgb(0x004D_361C),
                rgb(0x008C_2F20),
                rgb(0x00FF_FFFF),
                rgba(0x008C_2F20, 0.13),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::Navegacao,
                mode,
                rgb(0x0017_110A),
                rgb(0x0025_1B11),
                rgb(0x001D_150D),
                rgb(0x002C_2116),
                rgb(0x0038_2B1D),
                rgba(0x00E9_CF9C, 0.16),
                rgb(0x00FC_F3DF),
                rgb(0x00DA_C59F),
                rgb(0x00E8_B76A),
                rgb(0x001B_1207),
                rgba(0x00E8_B76A, 0.18),
            ),
        }
    }

    const fn fliperama(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Light => Self::make(
                ThemePreset::Fliperama,
                mode,
                rgb(0x00EF_E9FB),
                rgb(0x00E2_D8F6),
                rgb(0x00E6_DDF8),
                rgb(0x00FF_FFFF),
                rgb(0x00EC_E4FA),
                rgba(0x002A_1656, 0.14),
                rgb(0x0016_0C33),
                rgb(0x0040_326A),
                rgb(0x008A_1C78),
                rgb(0x00FF_FFFF),
                rgba(0x008A_1C78, 0.13),
            ),
            ThemeMode::Dark => Self::make(
                ThemePreset::Fliperama,
                mode,
                rgb(0x000E_0924),
                rgb(0x001C_1444),
                rgb(0x0015_0E35),
                rgb(0x0020_174F),
                rgb(0x002A_2063),
                rgba(0x007D_E8FF, 0.16),
                rgb(0x00F8_F5FF),
                rgb(0x00C6_BCEE),
                rgb(0x007D_E8FF),
                rgb(0x000B_0720),
                rgba(0x007D_E8FF, 0.18),
            ),
        }
    }

    #[allow(clippy::too_many_arguments)]
    const fn make(
        preset: ThemePreset,
        mode: ThemeMode,
        bg: Color,
        surface_soft: Color,
        panel: Color,
        card: Color,
        card_hover: Color,
        border_subtle: Color,
        text_primary: Color,
        text_muted: Color,
        accent: Color,
        on_accent: Color,
        accent_subtle: Color,
    ) -> Self {
        let (success, warning, danger) = match mode {
            ThemeMode::Light => (rgb(0x0f_61_2e), rgb(0x84_37_06), rgb(0xa6_17_17)),
            ThemeMode::Dark => (rgb(0x5b_e4_8f), rgb(0xfc_c7_38), rgb(0xfb_85_85)),
        };

        Self {
            preset,
            mode,
            font_scale: 1.0,
            bg,
            surface_soft,
            panel,
            card,
            card_hover,
            border_subtle,
            text_primary,
            text_muted,
            accent,
            on_accent,
            accent_subtle,
            success,
            warning,
            danger,
            clock: preset.clock(),
            shelf: ShelfWood::Theme,
            companion: Companion::EVERYWHERE,
        }
    }

    /// Raio dos cartões: cada tema tem o seu.
    #[must_use]
    pub const fn card_radius(&self) -> f32 {
        match self.preset {
            ThemePreset::OlivaOrganico => RADIUS_CARD,
            ThemePreset::EstudyMenta => 20.0,
            ThemePreset::CyberMinimalist => 10.0,
            ThemePreset::SolarAmber => 13.0,
            ThemePreset::VelvetSakura => 24.0,
            ThemePreset::Lavanda => 18.0,
            ThemePreset::Barro => 14.0,
            ThemePreset::Aquario => 26.0,
            ThemePreset::Navegacao => 5.0,
            ThemePreset::Fliperama => 2.0,
        }
    }

    /// Raio de botões e campos.
    #[must_use]
    pub const fn control_radius(&self) -> f32 {
        match self.preset {
            ThemePreset::OlivaOrganico => RADIUS_CONTROL,
            ThemePreset::EstudyMenta => 13.0,
            ThemePreset::CyberMinimalist => 6.0,
            ThemePreset::SolarAmber => 8.0,
            ThemePreset::VelvetSakura => 16.0,
            ThemePreset::Lavanda => 12.0,
            ThemePreset::Barro => 9.0,
            ThemePreset::Aquario => 18.0,
            ThemePreset::Navegacao => 4.0,
            ThemePreset::Fliperama => 2.0,
        }
    }

    /// Contorno do fundo dos ícones: quadrado macio, gota, disco, xícara ou pétala.
    #[must_use]
    pub fn tile_radius(&self, side: f32) -> border::Radius {
        let (round, tip) = (side * 0.5, side * 0.16);
        match self.preset {
            ThemePreset::OlivaOrganico => RADIUS_CONTROL.into(),
            ThemePreset::EstudyMenta => border::Radius::new(round).bottom_left(tip),
            ThemePreset::CyberMinimalist | ThemePreset::Aquario => round.into(),
            ThemePreset::SolarAmber => border::top(tip).bottom(side * 0.46),
            ThemePreset::VelvetSakura => border::Radius::new(round).top_right(tip).bottom_left(tip),
            ThemePreset::Lavanda => border::Radius::new(round).top_left(tip),
            ThemePreset::Barro => border::top(side * 0.24).bottom(side * 0.4),
            ThemePreset::Navegacao => border::top(3.0).bottom(round),
            ThemePreset::Fliperama => 2.0.into(),
        }
    }

    /// Cor viva das ilustrações: relógio, ciclos cumpridos e enfeites.
    #[must_use]
    pub const fn vivid(&self) -> Color {
        let light = matches!(self.mode, ThemeMode::Light);
        rgb(match (self.preset, light) {
            (ThemePreset::OlivaOrganico, true) => 0x005D_8A55,
            (ThemePreset::OlivaOrganico, false) => 0x007C_AB72,
            (ThemePreset::EstudyMenta, true) => 0x002F_8A86,
            (ThemePreset::EstudyMenta, false) => 0x006F_C7BD,
            (ThemePreset::CyberMinimalist, true) => 0x003F_78C4,
            (ThemePreset::CyberMinimalist, false) => 0x007D_B4FF,
            (ThemePreset::SolarAmber, true) => 0x00C2_6238,
            (ThemePreset::SolarAmber, false) => 0x00EE_A468,
            (ThemePreset::VelvetSakura, true) => 0x00DB_6A8C,
            (ThemePreset::VelvetSakura, false) => 0x00F2_96B8,
            (ThemePreset::Lavanda, true) => 0x007C_62BE,
            (ThemePreset::Lavanda, false) => 0x00B7_9DF0,
            (ThemePreset::Barro, true) => 0x00BE_6240,
            (ThemePreset::Barro, false) => 0x00EE_9C76,
            (ThemePreset::Aquario, true) => 0x001F_93B0,
            (ThemePreset::Aquario, false) => 0x005F_D3E0,
            (ThemePreset::Navegacao, true) => 0x00A8_442F,
            (ThemePreset::Navegacao, false) => 0x00E0_8A5A,
            (ThemePreset::Fliperama, true) => 0x00C9_308F,
            (ThemePreset::Fliperama, false) => 0x00FF_6FB0,
        })
    }

    /// Estilo de painel lateral ou faixa de apoio.
    #[must_use]
    pub fn panel_style(&self) -> container::Style {
        container::Style {
            background: Some(self.panel.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: RADIUS_PANEL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    const fn card_shadow(&self) -> Shadow {
        let alpha = match self.mode {
            ThemeMode::Light => 0.025,
            ThemeMode::Dark => 0.20,
        };
        Shadow {
            color: Color::from_rgba(0.08, 0.06, 0.04, alpha),
            offset: Vector::new(0.0, 2.0),
            blur_radius: 8.0,
        }
    }

    const fn elevated_shadow(&self) -> Shadow {
        let alpha = match self.mode {
            ThemeMode::Light => 0.14,
            ThemeMode::Dark => 0.42,
        };
        Shadow {
            color: Color::from_rgba(0.06, 0.05, 0.04, alpha),
            offset: Vector::new(0.0, 8.0),
            blur_radius: 26.0,
        }
    }

    /// Escurecimento atrás de gavetas e menus sobrepostos.
    #[must_use]
    pub const fn scrim(&self, alpha: f32) -> Color {
        Color {
            a: alpha,
            ..Color::BLACK
        }
    }

    /// Cartão: superfície com sombra suave e sem borda; os temas lendários têm moldura própria.
    #[must_use]
    pub fn card_style(&self) -> container::Style {
        let light = matches!(self.mode, ThemeMode::Light);
        let (color, width, shadow) = match self.preset {
            // Borda de vidro com a luz da água em volta.
            ThemePreset::Aquario => (
                if light {
                    rgb(0x00B5_E3EC)
                } else {
                    rgb(0x0024_5A70)
                },
                1.5,
                Shadow {
                    color: rgba(0x000B_5A75, if light { 0.16 } else { 0.30 }),
                    offset: Vector::new(0.0, 5.0),
                    blur_radius: 16.0,
                },
            ),
            // Folha de papel com a borda a tinta.
            ThemePreset::Navegacao => (
                if light {
                    rgb(0x00B8_935A)
                } else {
                    rgb(0x0072_5636)
                },
                1.2,
                Shadow {
                    color: rgba(0x005E_4022, if light { 0.28 } else { 0.45 }),
                    offset: Vector::new(2.0, 3.0),
                    blur_radius: 4.0,
                },
            ),
            // Caixa de jogo: contorno grosso e sombra dura.
            ThemePreset::Fliperama => (
                if light {
                    rgb(0x005B_3FA8)
                } else {
                    rgb(0x0048_B4D6)
                },
                2.0,
                Shadow {
                    color: rgba(0x0016_0C33, if light { 0.28 } else { 0.70 }),
                    offset: Vector::new(4.0, 4.0),
                    blur_radius: 0.5,
                },
            ),
            _ => (Color::TRANSPARENT, 0.0, self.card_shadow()),
        };
        container::Style {
            background: Some(self.card.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color,
                width,
                radius: self.card_radius().into(),
            },
            shadow,
            snap: true,
        }
    }

    /// Letra dos títulos de tela e dos números grandes.
    #[must_use]
    pub const fn title_font(&self) -> Font {
        match self.preset {
            ThemePreset::Aquario => FONT_SANS_BOLD,
            ThemePreset::Fliperama => FONT_MONO_MEDIUM,
            _ => FONT_SERIF_MEDIUM,
        }
    }

    /// Quanto a letra de [`Self::title_font`] encolhe: a de máquina é mais larga.
    #[must_use]
    pub const fn title_ratio(&self) -> f32 {
        match self.preset {
            ThemePreset::Aquario => 0.76,
            ThemePreset::Fliperama => 0.68,
            _ => 1.0,
        }
    }

    /// Tamanho para usar com [`Self::title_font`].
    #[must_use]
    pub fn title_size(&self, base_px: f32) -> f32 {
        self.fs(base_px * self.title_ratio())
    }

    /// Tamanho para usar com [`Self::heading_font`]: a serifa parece menor que as outras.
    #[must_use]
    pub fn heading_size(&self, base_px: f32) -> f32 {
        self.fs(base_px
            * match self.preset {
                ThemePreset::Navegacao => 1.16,
                ThemePreset::Fliperama => 0.94,
                _ => 1.0,
            })
    }

    /// Letra dos títulos de cartão.
    #[must_use]
    pub const fn heading_font(&self) -> Font {
        match self.preset {
            ThemePreset::Navegacao => FONT_SERIF_MEDIUM,
            ThemePreset::Fliperama => FONT_MONO_MEDIUM,
            _ => FONT_SANS_SEMIBOLD,
        }
    }

    /// Estilo de cartão focal tonal usando o acento ativo com contraste AA+.
    #[must_use]
    pub fn tonal_card_style(&self) -> container::Style {
        container::Style {
            background: Some(self.accent.into()),
            text_color: Some(self.on_accent),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: self.card_radius().into(),
            },
            shadow: self.card_shadow(),
            snap: true,
        }
    }

    /// Superfície suave sem sombra para blocos internos ou linhas alternadas.
    #[must_use]
    pub fn soft_surface_style(&self) -> container::Style {
        container::Style {
            background: Some(self.surface_soft.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: RADIUS_PANEL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Superfície tonal leve sem contorno externo para reduzir peso visual em painéis aninhados.
    #[must_use]
    pub fn soft_surface_borderless_style(&self) -> container::Style {
        container::Style {
            background: Some(self.surface_soft.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_PANEL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Bandeja em cápsula sem borda externa para seletores segmentados leves.
    #[must_use]
    pub fn pill_tray_borderless_style(&self) -> container::Style {
        container::Style {
            background: Some(self.surface_soft.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: RADIUS_PILL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Bandeja em cápsula para agrupar seletores segmentados (`Semana | Calendário`).
    #[must_use]
    pub fn pill_tray_style(&self) -> container::Style {
        container::Style {
            background: Some(self.surface_soft.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: RADIUS_PILL.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Superfície padrão de gavetas deslizantes laterais.
    #[must_use]
    pub fn drawer_surface_style(&self) -> container::Style {
        container::Style {
            background: Some(self.card.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: self.card_radius().into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Superfície elevada para modais e Barra de Comando (`Ctrl+K`).
    #[must_use]
    pub fn modal_surface_style(&self) -> container::Style {
        container::Style {
            background: Some(self.card.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: self.card_radius().into(),
            },
            shadow: self.elevated_shadow(),
            snap: true,
        }
    }

    /// Superfície flutuante para menus de contexto no cursor e cartões em Drag & Drop.
    #[must_use]
    pub fn floating_menu_style(&self) -> container::Style {
        container::Style {
            background: Some(self.card.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: RADIUS_PANEL.into(),
            },
            shadow: self.elevated_shadow(),
            snap: true,
        }
    }

    /// Hairline sutil de 1px para dividir listas e seções internas sem ruído.
    #[must_use]
    pub fn divider_style(&self) -> container::Style {
        container::Style {
            background: Some(self.border_subtle.into()),
            ..container::Style::default()
        }
    }

    /// Estilo da barra superior (`48px`).
    #[must_use]
    pub fn topbar_style(&self) -> container::Style {
        container::Style {
            background: Some(self.panel.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo de moldura para o Quadro Personalizável da Home.
    #[must_use]
    pub fn board_frame_style(&self, frame: BoardFrameStyle) -> container::Style {
        let (background, border_color, border_width, radius) = match frame {
            BoardFrameStyle::Polaroid => (rgb(0xff_ff_ff), rgba(0x00_00_00, 0.14), 2.0, 4.0),
            BoardFrameStyle::Photocard => (self.card, self.accent, 2.0, 14.0),
            BoardFrameStyle::Clean => (self.card, self.border_subtle, 1.0, RADIUS_CONTROL),
            BoardFrameStyle::Moderna => (self.bg, self.text_primary, 2.0, 2.0),
            BoardFrameStyle::Japandi => (self.panel, rgb(0xb8_9f_80), 3.0, 10.0),
            BoardFrameStyle::Museu => (rgb(0xf7_f3_eb), rgb(0x8c_6d_3f), 4.0, 4.0),
            BoardFrameStyle::Nenhum => (self.surface_soft, self.border_subtle, 1.0, RADIUS_PANEL),
        };

        container::Style {
            background: Some(background.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: border_color,
                width: border_width,
                radius: radius.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo para botão primário de ação.
    #[must_use]
    pub fn primary_button_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Color {
                a: 0.90,
                ..self.accent
            },
            button::Status::Pressed => Color {
                a: 0.76,
                ..self.accent
            },
            _ => self.accent,
        };
        button::Style {
            background: Some(bg.into()),
            text_color: self.on_accent,
            border: Border {
                color: self.accent,
                width: 1.0,
                radius: self.control_radius().into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo para botão secundário ou sutil.
    #[must_use]
    pub fn ghost_button_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Some(self.card_hover.into()),
            button::Status::Pressed => Some(self.accent_subtle.into()),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: self.text_primary,
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: self.control_radius().into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo para botão leve sem borda em repouso (ideal para topbar e itens de lista).
    #[must_use]
    pub fn subtle_button_style(&self, status: button::Status) -> button::Style {
        let bg = match status {
            button::Status::Hovered => Some(self.card_hover.into()),
            button::Status::Pressed => Some(self.accent_subtle.into()),
            _ => None,
        };
        button::Style {
            background: bg,
            text_color: self.text_primary,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: self.control_radius().into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo para botão em cápsula (`RADIUS_PILL`) de filtros, tags e seletores segmentados.
    #[must_use]
    pub fn pill_button_style(&self, active: bool, status: button::Status) -> button::Style {
        if active {
            let bg = match status {
                button::Status::Hovered => Color {
                    a: 0.92,
                    ..self.accent
                },
                button::Status::Pressed => Color {
                    a: 0.78,
                    ..self.accent
                },
                _ => self.accent,
            };
            button::Style {
                background: Some(bg.into()),
                text_color: self.on_accent,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS_PILL.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        } else {
            let bg = match status {
                button::Status::Hovered => Some(self.card_hover.into()),
                button::Status::Pressed => Some(self.accent_subtle.into()),
                _ => Some(self.card.into()),
            };
            button::Style {
                background: bg,
                text_color: self.text_primary,
                border: Border {
                    color: self.border_subtle,
                    width: 1.0,
                    radius: RADIUS_PILL.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        }
    }

    /// Estilo translúcido editorial (`accent_subtle` + borda de acento) para pílulas leves da Home.
    #[must_use]
    pub fn soft_pill_button_style(&self, active: bool, status: button::Status) -> button::Style {
        if active {
            let bg = match status {
                button::Status::Hovered => Color {
                    a: (self.accent_subtle.a + 0.07).min(0.32),
                    ..self.accent_subtle
                },
                button::Status::Pressed => Color {
                    a: (self.accent_subtle.a + 0.16).min(0.42),
                    ..self.accent_subtle
                },
                _ => self.accent_subtle,
            };
            button::Style {
                background: Some(bg.into()),
                text_color: self.accent,
                border: Border {
                    color: self.accent,
                    width: 1.0,
                    radius: RADIUS_PILL.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        } else {
            let bg = match status {
                button::Status::Hovered => Some(self.card_hover.into()),
                button::Status::Pressed => Some(self.accent_subtle.into()),
                _ => Some(self.surface_soft.into()),
            };
            button::Style {
                background: bg,
                text_color: self.text_primary,
                border: Border {
                    color: Color::TRANSPARENT,
                    width: 0.0,
                    radius: RADIUS_PILL.into(),
                },
                shadow: Shadow::default(),
                snap: true,
            }
        }
    }

    /// Estilo suave para campos de texto alinhados ao tema ativo.
    #[must_use]
    pub fn soft_input_style(&self, status: text_input::Status) -> text_input::Style {
        let (border_color, border_width) = match status {
            text_input::Status::Focused { .. } => (self.accent, 1.5),
            text_input::Status::Hovered => (
                Color {
                    a: 0.65,
                    ..self.text_muted
                },
                1.0,
            ),
            text_input::Status::Active | text_input::Status::Disabled => (
                Color {
                    a: 0.40,
                    ..self.text_muted
                },
                1.0,
            ),
        };
        text_input::Style {
            background: self.surface_soft.into(),
            border: Border {
                color: border_color,
                width: border_width,
                radius: self.control_radius().into(),
            },
            icon: self.text_muted,
            placeholder: self.text_muted,
            value: self.text_primary,
            selection: self.accent_subtle,
        }
    }

    /// Estilo limpo de seletor suspenso (`pick_list`) alinhado ao tema.
    #[must_use]
    pub fn pick_list_style(&self, status: pick_list::Status) -> pick_list::Style {
        let (bg, border_color) = match status {
            pick_list::Status::Hovered => (self.card_hover, self.accent),
            pick_list::Status::Opened { .. } => (self.card, self.accent),
            pick_list::Status::Active => (self.surface_soft, self.border_subtle),
        };
        pick_list::Style {
            text_color: self.text_primary,
            placeholder_color: self.text_muted,
            handle_color: self.text_muted,
            background: bg.into(),
            border: Border {
                color: border_color,
                width: 1.0,
                radius: self.control_radius().into(),
            },
        }
    }

    /// Estilo do menu suspenso (`overlay::menu`) com sombra elevada e contraste garantido.
    #[must_use]
    pub fn pick_list_menu_style(&self) -> menu::Style {
        menu::Style {
            background: self.card.into(),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: self.control_radius().into(),
            },
            text_color: self.text_primary,
            selected_text_color: self.on_accent,
            selected_background: self.accent.into(),
            shadow: self.elevated_shadow(),
        }
    }

    /// Estilo da barra lateral fixa esquerda com hairline na borda direita.
    #[must_use]
    pub fn sidebar_style(&self) -> container::Style {
        container::Style {
            background: Some(self.panel.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: 0.0.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo de gaveta flutuante arredondada à direita com margem externa.
    #[must_use]
    pub fn floating_drawer_style(&self) -> container::Style {
        container::Style {
            background: Some(self.card.into()),
            text_color: Some(self.text_primary),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: RADIUS_DRAWER.into(),
            },
            shadow: Shadow::default(),
            snap: true,
        }
    }

    /// Estilo de cartão clicável com elevação progressiva no hover e feedback tátil ao pressionar.
    #[must_use]
    pub fn interactive_card_style(&self, status: button::Status) -> button::Style {
        let hover_shadow = Shadow {
            offset: Vector::new(0.0, 5.0),
            blur_radius: 16.0,
            color: Color {
                a: match self.mode {
                    ThemeMode::Light => 0.09,
                    ThemeMode::Dark => 0.34,
                },
                ..self.card_shadow().color
            },
        };
        let pressed_shadow = Shadow {
            offset: Vector::new(0.0, 1.0),
            blur_radius: 4.0,
            ..self.card_shadow()
        };

        let (bg, border_color, shadow) = match status {
            button::Status::Hovered => (
                self.card_hover,
                Color {
                    a: 0.28,
                    ..self.accent
                },
                hover_shadow,
            ),
            button::Status::Pressed => (self.accent_subtle, self.accent, pressed_shadow),
            _ => (self.card, self.border_subtle, self.card_shadow()),
        };

        button::Style {
            background: Some(bg.into()),
            text_color: self.text_primary,
            border: Border {
                color: border_color,
                width: 1.0,
                radius: self.card_radius().into(),
            },
            shadow,
            snap: true,
        }
    }

    /// Estilo de cartão com gradiente linear suave entre duas cores e texto de alto contraste.
    #[must_use]
    pub fn gradient_card_style(
        &self,
        start: Color,
        end: Color,
        angle_radians: f32,
        text_color: Color,
    ) -> container::Style {
        let linear = Linear::new(Radians(angle_radians))
            .add_stop(0.0, start)
            .add_stop(1.0, end);
        container::Style {
            background: Some(Background::Gradient(Gradient::Linear(linear))),
            text_color: Some(text_color),
            border: Border {
                color: self.border_subtle,
                width: 1.0,
                radius: self.card_radius().into(),
            },
            shadow: self.card_shadow(),
            snap: true,
        }
    }

    /// Estilo harmonizado ao tema para controles deslizantes (`slider`), substituindo o azul padrão.
    #[must_use]
    pub fn slider_style(&self, status: slider::Status) -> slider::Style {
        let (handle_bg, handle_radius, border_color) = match status {
            slider::Status::Hovered => (self.card_hover, 9.0, self.accent),
            slider::Status::Dragged => (self.accent, 9.5, self.accent),
            slider::Status::Active => (self.card, 8.0, self.accent),
        };

        slider::Style {
            rail: slider::Rail {
                backgrounds: (self.accent.into(), self.surface_soft.into()),
                width: 5.0,
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
            },
            handle: slider::Handle {
                shape: slider::HandleShape::Circle {
                    radius: handle_radius,
                },
                background: handle_bg.into(),
                border_width: 2.0,
                border_color,
            },
        }
    }

    /// Cores ilustrativas da Início (paisagem, plantas e prateleira).
    #[must_use]
    #[allow(clippy::too_many_lines)] // tabela: um tema por linha
    pub const fn landscape(&self) -> Landscape {
        let light = matches!(self.mode, ThemeMode::Light);
        let [sky, far, near, leaf, wood] = match (self.preset, light) {
            (ThemePreset::OlivaOrganico, true) => [
                0x00D9_EDF9,
                0x00C2_D4B6,
                0x009F_BB90,
                0x005D_8A55,
                0x00B8_9B72,
            ],
            (ThemePreset::OlivaOrganico, false) => [
                0x001C_2A3A,
                0x002E_3F31,
                0x003E_5741,
                0x007C_AB72,
                0x0075_6248,
            ],
            (ThemePreset::EstudyMenta, true) => [
                0x00CD_EBF0,
                0x008F_C5C6,
                0x00E7_D6AE,
                0x004F_8F6A,
                0x00C2_A27A,
            ],
            (ThemePreset::EstudyMenta, false) => [
                0x0010_2636,
                0x001F_4A5A,
                0x0055_5038,
                0x006F_AE86,
                0x0075_624A,
            ],
            (ThemePreset::CyberMinimalist, true) => [
                0x00C9_D6F2,
                0x00A9_B6DA,
                0x0094_A9C2,
                0x004B_8A78,
                0x00A0_8F8A,
            ],
            (ThemePreset::CyberMinimalist, false) => [
                0x0010_183A,
                0x0020_2C52,
                0x002C_3A5C,
                0x006F_B3A0,
                0x005D_5566,
            ],
            (ThemePreset::SolarAmber, true) => [
                0x00FB_E9CF,
                0x00E3_C99B,
                0x00C9_B27A,
                0x006F_8A4A,
                0x00B5_834F,
            ],
            (ThemePreset::SolarAmber, false) => [
                0x002C_2018,
                0x004A_3A26,
                0x005A_4A2C,
                0x009A_AB62,
                0x007A_5836,
            ],
            (ThemePreset::VelvetSakura, true) => [
                0x00FB_E3EA,
                0x00EF_C4CF,
                0x00C7_D3A6,
                0x006A_9560,
                0x00A9_796A,
            ],
            (ThemePreset::VelvetSakura, false) => [
                0x002B_1A2A,
                0x004A_2C40,
                0x0046_553E,
                0x008D_BB7F,
                0x006D_4C48,
            ],
            (ThemePreset::Lavanda, true) => [
                0x00E6_E4F8,
                0x00CB_C2E6,
                0x00A9_9CD0,
                0x006A_8A66,
                0x00B4_9A86,
            ],
            (ThemePreset::Lavanda, false) => [
                0x001B_1A36,
                0x002F_2A4E,
                0x0040_386A,
                0x008A_B084,
                0x006A_5854,
            ],
            (ThemePreset::Barro, true) => [
                0x00F8_E8D6,
                0x00E4_BE9E,
                0x00CD_A07C,
                0x0074_854A,
                0x00B9_7F56,
            ],
            (ThemePreset::Barro, false) => [
                0x002A_1D18,
                0x004B_3226,
                0x0060_422F,
                0x009F_AA66,
                0x007C_5538,
            ],
            (ThemePreset::Aquario, true) => [
                0x00C4_F1F2,
                0x0083_D3E0,
                0x00EC_D9A4,
                0x003F_AE7A,
                0x00B9_9A66,
            ],
            (ThemePreset::Aquario, false) => [
                0x000F_4260,
                0x000F_3A55,
                0x005D_5A55,
                0x004F_B08C,
                0x006E_6552,
            ],
            (ThemePreset::Navegacao, true) => [
                0x00FB_EECB,
                0x00E3_C98F,
                0x00D2_B276,
                0x007A_8A4A,
                0x008A_5A30,
            ],
            (ThemePreset::Navegacao, false) => [
                0x003A_2B1C,
                0x004A_3823,
                0x0057_4329,
                0x009A_A35E,
                0x007E_5A36,
            ],
            (ThemePreset::Fliperama, true) => [
                0x00DC_CCF8,
                0x00B9_9BE6,
                0x00F2_A8D0,
                0x0024_9A62,
                0x006B_4FB0,
            ],
            (ThemePreset::Fliperama, false) => [
                0x002A_1656,
                0x0050_287F,
                0x006B_3A9C,
                0x006F_E08A,
                0x0050_3C8E,
            ],
        };
        Landscape {
            sky: rgb(sky),
            far: rgb(far),
            near: rgb(near),
            leaf: rgb(leaf),
            wood: rgb(wood),
        }
    }

    /// Madeira das estantes: a escolhida ou a do tema.
    #[must_use]
    pub const fn shelf_wood(&self) -> Color {
        let light = matches!(self.mode, ThemeMode::Light);
        rgb(match (self.shelf, light) {
            (ShelfWood::Theme, _) => return self.landscape().wood,
            (ShelfWood::Sand, true) => 0x00C8_B287,
            (ShelfWood::Sand, false) => 0x008C_7A58,
            (ShelfWood::Rose, true) => 0x00C9_8F95,
            (ShelfWood::Rose, false) => 0x0091_6068,
            (ShelfWood::Indigo, true) => 0x005A_7098,
            (ShelfWood::Indigo, false) => 0x004E_628A,
            (ShelfWood::Walnut, true) => 0x006D_4830,
            (ShelfWood::Walnut, false) => 0x0074_5038,
            (ShelfWood::Moss, true) => 0x0077_8A5C,
            (ShelfWood::Moss, false) => 0x0061_7249,
            (ShelfWood::Ebony, true) => 0x0048_3F3A,
            (ShelfWood::Ebony, false) => 0x0056_4C46,
            (ShelfWood::Coral, true) => 0x00DE_8C78,
            (ShelfWood::Coral, false) => 0x00A5_6354,
            (ShelfWood::Neon, true) => 0x0074_55C4,
            (ShelfWood::Neon, false) => 0x0062_46B0,
        })
    }

    /// Cores da capa desenhada de um livro, estáveis por índice e iguais nos dois modos.
    #[must_use]
    pub const fn book_palette(&self, index: usize) -> BookPalette {
        const PALETTES: [[u32; 4]; 9] = [
            [0x002F_4A66, 0x008F_B4D3, 0x00F2_C27D, 0x00F8_EDD2],
            [0x00CF_E6C9, 0x0034_5B40, 0x00E9_A94B, 0x001F_3626],
            [0x00F3_C3B0, 0x0091_3A23, 0x00FF_F0DC, 0x0055_200F],
            [0x0034_5B40, 0x008F_BF93, 0x00F2_C27D, 0x00F8_EDD2],
            [0x00F3_D48E, 0x0075_4B0C, 0x00B4_532F, 0x0043_2B05],
            [0x005A_4970, 0x00B7_A2D8, 0x00F2_C27D, 0x00F8_EDD2],
            [0x008A_3B2C, 0x00E5_9A80, 0x00F8_E0AC, 0x00FD_EEDB],
            [0x00C5_DAEE, 0x0037_5469, 0x00C9_6A45, 0x001D_3344],
            [0x0034_666C, 0x0093_C7C4, 0x00F2_C27D, 0x00F3_EFDC],
        ];
        let [paper, motif, accent, ink] = PALETTES[index % PALETTES.len()];
        BookPalette {
            paper: rgb(paper),
            motif: rgb(motif),
            accent: rgb(accent),
            ink: rgb(ink),
        }
    }

    /// Cor que representa o livro fora da capa (barras, calendário), tirada da capa dele.
    #[must_use]
    pub const fn book_cloth(&self, index: usize) -> Color {
        let palette = self.book_palette(index);
        let (dark, light) = if palette.paper.g < palette.motif.g {
            (palette.paper, palette.motif)
        } else {
            (palette.motif, palette.paper)
        };
        match self.mode {
            ThemeMode::Light => dark,
            ThemeMode::Dark => light,
        }
    }

    /// Texto sobre [`Self::book_cloth`].
    #[must_use]
    pub const fn on_book_cloth(&self) -> Color {
        match self.mode {
            ThemeMode::Light => self.card,
            ThemeMode::Dark => self.bg,
        }
    }

    /// Brilho do vinco nas capas.
    #[must_use]
    pub const fn book_ink(&self) -> Color {
        rgb(0x00F8_EDD2)
    }

    /// Cor do sol no papel de parede da Início, mais viva que o ocre de texto.
    #[must_use]
    pub const fn sun_color(&self) -> Color {
        match self.mode {
            ThemeMode::Light => rgb(0x00F2_C27D),
            ThemeMode::Dark => rgb(0x00A8_8652),
        }
    }

    /// Estilo sutil e discreto para barras de rolagem que combina com os presets do eStudy.
    #[must_use]
    pub fn subtle_scrollbar_style(&self, status: scrollable::Status) -> scrollable::Style {
        let is_active = matches!(
            status,
            scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
        );
        let scroller_color = Color {
            a: if is_active { 0.42 } else { 0.22 },
            ..self.text_muted
        };
        let rail = scrollable::Rail {
            background: None,
            border: Border {
                radius: RADIUS_PILL.into(),
                ..Border::default()
            },
            scroller: scrollable::Scroller {
                background: scroller_color.into(),
                border: Border {
                    radius: RADIUS_PILL.into(),
                    ..Border::default()
                },
            },
        };
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: rail,
            horizontal_rail: rail,
            gap: None,
            auto_scroll: scrollable::AutoScroll {
                background: self.card.into(),
                border: Border {
                    color: self.border_subtle,
                    width: 1.0,
                    radius: RADIUS_PILL.into(),
                },
                shadow: self.card_shadow(),
                icon: self.text_primary,
            },
        }
    }
}

/// Cores de uma capa de livro desenhada.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BookPalette {
    /// Fundo.
    pub paper: Color,
    /// Forma principal do desenho.
    pub motif: Color,
    /// Detalhe de destaque.
    pub accent: Color,
    /// Título e autor.
    pub ink: Color,
}

/// Paleta das ilustrações, mais viva que as cores de texto.
#[derive(Debug, Clone, Copy)]
pub struct Landscape {
    /// Céu do papel de parede.
    pub sky: Color,
    /// Colina distante.
    pub far: Color,
    /// Colina da frente.
    pub near: Color,
    /// Folhas.
    pub leaf: Color,
    /// Prateleira do jardim.
    pub wood: Color,
}

/// Paleta semântica de 7 categorias para projetos, tags, hábitos, notas e agenda.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CategoryColor {
    /// Verde sálvia (Saúde, Rotina, Equilíbrio).
    Sage,
    /// Terracota / argila (Urgência, Provas, Prazos).
    Terracotta,
    /// Azul ardósia (Faculdade, Estudos, Foco).
    Slate,
    /// Ocre / dourado (Financeiro, Metas, Energia).
    Ochre,
    /// Lavanda suave (Leituras, Referências, Criatividade).
    Lavender,
    /// Verde musgo profundo (Projetos principais, Conteúdo).
    Moss,
    /// Coral suave (Pessoal, Casa, Eventos sociais).
    Coral,
}

impl CategoryColor {
    /// Lista completa das 7 cores semânticas de categoria.
    pub const ALL: [Self; 7] = [
        Self::Sage,
        Self::Terracotta,
        Self::Slate,
        Self::Ochre,
        Self::Lavender,
        Self::Moss,
        Self::Coral,
    ];

    /// Seleciona de forma estável uma cor de categoria a partir de um índice ou chave.
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        Self::ALL[index % Self::ALL.len()]
    }

    /// Cor sólida de destaque (ícones, pontos, texto de tag) adaptada ao modo claro/escuro.
    #[must_use]
    pub const fn solid(self, theme: EstudyTheme) -> Color {
        match theme.mode {
            ThemeMode::Light => match self {
                Self::Sage => rgb(0x0034_5B40),
                Self::Terracotta => rgb(0x0091_3A23),
                Self::Slate => rgb(0x0037_5469),
                Self::Ochre => rgb(0x0075_4B0C),
                Self::Lavender => rgb(0x005A_4970),
                Self::Moss => rgb(0x002C_4734),
                Self::Coral => rgb(0x0092_3528),
            },
            ThemeMode::Dark => match self {
                Self::Sage => rgb(0x0096_CFA5),
                Self::Terracotta => rgb(0x00F0_A28C),
                Self::Slate => rgb(0x009B_C2DE),
                Self::Ochre => rgb(0x00F0_C67A),
                Self::Lavender => rgb(0x00C5_B5DF),
                Self::Moss => rgb(0x008C_C79C),
                Self::Coral => rgb(0x00F2_AB9E),
            },
        }
    }

    /// Fundo suave translúcido para cartões tintados, tiles de ícone e pílulas.
    #[must_use]
    pub const fn tint(self, theme: EstudyTheme) -> Color {
        let base = self.solid(theme);
        let alpha = match theme.mode {
            ThemeMode::Light => 0.13,
            ThemeMode::Dark => 0.18,
        };
        Color { a: alpha, ..base }
    }

    /// Fundo pastel e opaco dos ícones. Opaco porque o alfa, sem `web-colors`,
    /// é misturado em espaço linear e deixa o fundo acinzentado.
    #[must_use]
    pub const fn chip(self, theme: EstudyTheme) -> Color {
        match theme.mode {
            ThemeMode::Light => match self {
                Self::Sage => rgb(0x00CF_E6C9),
                Self::Terracotta => rgb(0x00F7_D2C4),
                Self::Slate => rgb(0x00CD_E0F1),
                Self::Ochre => rgb(0x00F8_E0AC),
                Self::Lavender => rgb(0x00E1_D5F4),
                Self::Moss => rgb(0x00C4_E3D2),
                Self::Coral => rgb(0x00FB_D0C9),
            },
            ThemeMode::Dark => match self {
                Self::Sage => rgb(0x002C_4A36),
                Self::Terracotta => rgb(0x0058_3329),
                Self::Slate => rgb(0x0028_4258),
                Self::Ochre => rgb(0x0054_421C),
                Self::Lavender => rgb(0x0040_3660),
                Self::Moss => rgb(0x0021_4839),
                Self::Coral => rgb(0x005A_302B),
            },
        }
    }

    /// Borda sutil derivada da categoria para cartões Kanban e eventos tracejados.
    #[must_use]
    pub const fn border(self, theme: EstudyTheme) -> Color {
        let base = self.solid(theme);
        let alpha = match theme.mode {
            ThemeMode::Light => 0.28,
            ThemeMode::Dark => 0.34,
        };
        Color { a: alpha, ..base }
    }
}

/// Calcula a razão de contraste WCAG 2.2 entre duas cores (entre `1.0` e `21.0`).
#[must_use]
pub fn contrast_ratio(foreground: Color, background: Color) -> f32 {
    let l1 = relative_luminance(foreground);
    let l2 = relative_luminance(background);
    let (bright, dark) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (bright + 0.05) / (dark + 0.05)
}

/// Verifica se o contraste atinge o mínimo WCAG 2.2 AA para texto normal (`>= 4.5:1`).
#[must_use]
pub fn meets_wcag_aa(foreground: Color, background: Color) -> bool {
    contrast_ratio(foreground, background) >= 4.5
}

fn relative_luminance(color: Color) -> f32 {
    let r = linearize_channel(color.r);
    let g = linearize_channel(color.g);
    let b = linearize_channel(color.b);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn linearize_channel(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}
