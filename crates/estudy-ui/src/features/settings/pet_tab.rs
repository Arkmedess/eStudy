//! Aba `Pet`: o cantinho dele, a aparência e onde ele aparece.

use chrono::Datelike;
use estudy_ui_kit::widgets::{hairline_divider, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_CHIP, Icon, PetLook, PetPlace,
    PetPose, SPACE_1, SPACE_2, SPACE_3, SPACE_5, view_coin, view_pet, view_room,
};
use iced::widget::{Space, column, container, row, stack, text_input};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, named_on_hover, option, rows, setting, switch};
use super::state::SettingsMessage;
use super::view::SettingsViewProps;
use crate::shared::month_name_pt;
use estudy_ui_kit::{PetMessage, PetPrefs};

type View<'a> = Element<'a, SettingsMessage>;

const ROOM_PET: f32 = 168.0;
const SAMPLE: f32 = 72.0;
const PER_LINE: usize = 6;
/// Abaixo desta altura, `Onde aparece` perde as explicações.
const ROOMY_FROM: f32 = 880.0;
/// Tudo o que há na coluna das escolhas além das amostras, sem e com as explicações.
const REST: [f32; 2] = [322.0, 430.0];
/// Margens, nome e espaço em volta de uma amostra.
const SAMPLE_FRAME: f32 = 46.0;
/// Largura média de uma letra do nome, em relação ao tamanho dela.
const LETTER: f32 = 0.5;
/// Letras do maior nome.
const LONGEST: f32 = 10.0;
/// Quanto vale, em tamanho do bicho, mostrar os nomes ou não deixar um deles sozinho na linha.
const TIDY: f32 = 10.0;

/// Medidas das amostras: dividem o espaço da janela para nada precisar rolar.
#[derive(Clone, Copy)]
struct Sizes {
    compact: bool,
    per_line: usize,
    sample: f32,
}

impl Sizes {
    fn of(
        props: &SettingsViewProps<'_>,
        width: f32,
        accessories: usize,
        theme: EstudyTheme,
    ) -> Self {
        let body = props.body_height();
        let roomy = Self {
            compact: false,
            per_line: PER_LINE,
            sample: SAMPLE,
        };
        if !props.wide() {
            return roomy;
        }
        let compact = body < ROOMY_FROM;
        let counts = [props.coats.len(), accessories];
        let name = LONGEST * LETTER * theme.fs(FONT_SIZE_XS);
        (PER_LINE..=10)
            .map(|per_line| {
                let lines: usize = counts.iter().map(|count| count.div_ceil(per_line)).sum();
                #[allow(clippy::cast_precision_loss)]
                let tall = (body - REST[usize::from(!compact)]) / lines as f32 - SAMPLE_FRAME;
                let free = cell(width, per_line);
                let sample = tall.min(free).clamp(32.0, SAMPLE);
                let named = if free >= name { TIDY } else { 0.0 };
                let alone = counts.iter().any(|count| count % per_line == 1);
                let alone = if alone { TIDY } else { 0.0 };
                let sizes = Self {
                    compact,
                    per_line,
                    sample,
                };
                (sample + named - alone, sizes)
            })
            // No empate, fica a menor quantidade por linha.
            .rev()
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(roomy, |(_, sizes)| sizes)
    }
}

/// Largura livre dentro de uma opção, com `count` por linha.
#[allow(clippy::cast_precision_loss)]
fn cell(width: f32, count: usize) -> f32 {
    (width - SPACE_5 * 2.0 + SPACE_2) / count as f32 - SPACE_2 * 3.0
}

pub(super) fn view<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let body = props.area.width - 44.0;
    let room = if props.wide() {
        (body * 0.42).clamp(400.0, 640.0)
    } else {
        body
    };
    let accessories = accessories(props, theme);
    let width = if props.wide() {
        body - room - SPACE_3
    } else {
        body
    };
    let sizes = Sizes::of(props, width, accessories.len(), theme);
    let choices = column![
        coats_card(props, (width, sizes), theme),
        accessories_card(accessories, (width, sizes), theme),
        places_card(props, sizes, theme),
    ]
    .spacing(SPACE_3)
    .width(Length::Fill);
    let home = room_card(props, room, theme);
    if props.wide() {
        row![home, choices].spacing(SPACE_3).into()
    } else {
        column![home, choices].spacing(SPACE_3).into()
    }
}

fn room_card<'a>(props: &SettingsViewProps<'a>, width: f32, theme: EstudyTheme) -> View<'a> {
    let pet = props.pet;
    let inner = width - SPACE_5 * 2.0;
    let height = (props.body_height() - 340.0).clamp(240.0, 380.0);
    let pose = if pet.shown {
        PetPose::Sit
    } else {
        PetPose::Sleep
    };
    let scene = stack![
        view_room(theme, inner, height),
        container(view_pet(chosen(pet, theme), pose, ROOM_PET))
            .center_x(Length::Fixed(inner))
            .align_bottom(Length::Fixed(height))
            .padding(iced::Padding::ZERO.bottom(height * 0.09)),
    ];
    let shown = row![
        muted("Mostrar no app", theme),
        switch(
            pet.shown,
            |on| SettingsMessage::Pet(PetMessage::SetShown(on)),
            theme
        ),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center);
    let name = text_input("Nome do pet", &pet.name)
        .on_input(|name| SettingsMessage::Pet(PetMessage::Rename(name)))
        .padding(INSET_CHIP)
        .size(theme.fs(FONT_SIZE_BASE))
        .style(move |_, status| theme.soft_input_style(status));
    let (stage, ratio) = pet.bond_stage();
    let bond = column![
        row![
            container(label(stage, theme)).width(Length::Fill),
            muted(since(pet), theme),
        ]
        .align_y(Alignment::Center),
        progress_track(ratio, theme.vivid(), theme),
        muted(
            "Cada bloco de foco e cada tarefa concluída aproximam vocês. Parar uns dias não tira nada.",
            theme
        ),
    ]
    .spacing(SPACE_1);
    let mut today = row![].spacing(SPACE_3);
    for (value, caption) in &props.together {
        today = today.push(
            column![
                shaped_text(
                    value.clone(),
                    theme.fs(FONT_SIZE_LG),
                    FONT_SERIF_MEDIUM,
                    theme.text_primary,
                ),
                muted(*caption, theme),
            ]
            .width(Length::Fill),
        );
    }
    block(
        (Icon::Heart, CategoryColor::Coral, "Seu pet"),
        Some(shown.into()),
        column![
            scene,
            name,
            bond,
            hairline_divider(theme),
            label("Hoje juntos", theme),
            today
        ]
        .spacing(SPACE_3),
        theme,
    )
    .width(Length::Fixed(width))
    .into()
}

fn label<'a>(content: &'static str, theme: EstudyTheme) -> View<'a> {
    shaped_text(
        content,
        theme.fs(FONT_SIZE_SM),
        FONT_SANS_SEMIBOLD,
        theme.text_primary,
    )
    .into()
}

/// `Juntos desde 23 de dezembro`.
fn since(pet: &PetPrefs) -> String {
    pet.since.map_or_else(String::new, |day| {
        format!(
            "Juntos desde {} de {}",
            day.day(),
            month_name_pt(day.month())
        )
    })
}

/// A aparência escolhida, parada quando as animações estão desligadas.
const fn chosen(pet: &PetPrefs, theme: EstudyTheme) -> PetLook {
    PetLook {
        still: theme.companion.look.still,
        head: theme.companion.look.head,
        ..pet.choice.look
    }
}

/// Uma aparência à escolha.
struct Sample {
    look: PetLook,
    name: &'static str,
    /// Preço, se ela ainda está na Loja.
    price: Option<i64>,
    active: bool,
    message: SettingsMessage,
}

/// O que vai escrito embaixo de cada amostra.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Caption {
    /// Nome e preço.
    Full,
    /// O preço do que está na Loja e o nome do resto.
    NameOrPrice,
    /// Só o preço, porque algum nome não caberia.
    Price,
}

/// O pet com aquela aparência; o nome que não couber embaixo aparece com o ponteiro em cima.
fn sample<'a>(item: Sample, size: f32, caption: Caption, theme: EstudyTheme) -> View<'a> {
    let text =
        |content: String, ink| shaped_text(content, theme.fs(FONT_SIZE_XS), FONT_SANS_MEDIUM, ink);
    let mut label = row![].spacing(SPACE_1).align_y(Alignment::Center);
    let named = match caption {
        Caption::Full => true,
        Caption::NameOrPrice => item.price.is_none(),
        Caption::Price => false,
    };
    if named {
        label = label.push(text(item.name.to_string(), theme.text_primary));
    }
    if let Some(price) = item.price {
        label = label
            .push(view_coin(theme.fs(12.0)))
            .push(text(price.to_string(), theme.text_muted));
    }
    let mut content = column![view_pet(item.look, PetPose::Sit, size)]
        .spacing(SPACE_1)
        .width(Length::Fill)
        .align_x(Alignment::Center);
    if named || item.price.is_some() {
        content = content.push(label);
    }
    let choice = option(content, item.active, false, item.message, theme);
    if caption == Caption::Full {
        choice
    } else {
        named_on_hover(choice, item.name, theme)
    }
}

/// As amostras em linhas de colunas iguais.
fn samples<'a>(items: Vec<Sample>, (width, sizes): (f32, Sizes), theme: EstudyTheme) -> View<'a> {
    let count = items.len();
    let per_line = if count < sizes.per_line {
        count.max(1)
    } else {
        sizes.per_line
    };
    let free = cell(width, per_line);
    #[allow(clippy::cast_precision_loss)]
    let fits = |letters: usize| letters as f32 * theme.fs(FONT_SIZE_XS) * LETTER <= free;
    let name = |item: &Sample| item.name.chars().count();
    // A moeda e o valor ocupam perto de sete letras.
    let full = |item: &Sample| fits(name(item) + if item.price.is_some() { 7 } else { 0 });
    let caption = if items.iter().all(full) {
        Caption::Full
    } else if items
        .iter()
        .all(|item| item.price.is_some() || fits(name(item)))
    {
        Caption::NameOrPrice
    } else {
        Caption::Price
    };
    let mut items = items.into_iter();
    let mut lines = column![].spacing(SPACE_2);
    for _ in 0..count.div_ceil(per_line) {
        let mut line = row![].spacing(SPACE_2);
        for _ in 0..per_line {
            line = line.push(items.next().map_or_else(
                || Space::new().width(Length::Fill).into(),
                |item| sample(item, sizes.sample, caption, theme),
            ));
        }
        lines = lines.push(line);
    }
    lines.into()
}

fn coats_card<'a>(
    props: &SettingsViewProps<'a>,
    sizes: (f32, Sizes),
    theme: EstudyTheme,
) -> View<'a> {
    let look = chosen(props.pet, theme);
    let coats = props.coats.iter().map(|&(coat, price)| Sample {
        look: PetLook { coat, ..look },
        name: coat.label(),
        price,
        active: look.coat == coat,
        message: price.map_or(SettingsMessage::Pet(PetMessage::SetCoat(coat)), |_| {
            SettingsMessage::SeeInShop(coat)
        }),
    });
    block(
        (Icon::Palette, CategoryColor::Ochre, "Quem te acompanha"),
        None,
        samples(coats.collect(), sizes, theme),
        theme,
    )
    .into()
}

/// O que o pet pode vestir: um enfeite de pescoço, a coroa e os óculos.
fn accessories(props: &SettingsViewProps<'_>, theme: EstudyTheme) -> Vec<Sample> {
    let look = chosen(props.pet, theme);
    let worn = |look, name, active, message| Sample {
        look,
        name,
        price: None,
        active,
        message: SettingsMessage::Pet(message),
    };
    let necks = props.neckwear.iter().map(|&neck| {
        let active = look.neck == neck;
        worn(
            PetLook { neck, ..look },
            neck.label(),
            active,
            PetMessage::SetNeck(neck),
        )
    });
    let mut items: Vec<_> = necks.collect();
    if props.wreath {
        let wreath = PetLook {
            wreath: true,
            ..look
        };
        let message = PetMessage::SetWreath(!look.wreath);
        items.push(worn(wreath, "Coroa", look.wreath, message));
    }
    let glasses = PetLook {
        glasses: true,
        ..look
    };
    let message = PetMessage::SetGlasses(!look.glasses);
    items.push(worn(glasses, "Óculos", look.glasses, message));
    items
}

fn accessories_card<'a>(items: Vec<Sample>, sizes: (f32, Sizes), theme: EstudyTheme) -> View<'a> {
    block(
        (Icon::Star, CategoryColor::Lavender, "Acessórios"),
        None,
        samples(items, sizes, theme),
        theme,
    )
    .into()
}

/// Os lugares em colunas: três sem a explicação quando falta altura, duas com ela.
fn places_card<'a>(props: &SettingsViewProps<'a>, sizes: Sizes, theme: EstudyTheme) -> View<'a> {
    let columns = match (sizes.compact, props.wide()) {
        (true, _) => 3,
        (false, true) => 2,
        (false, false) => 1,
    };
    let mut lines = Vec::new();
    for places in PetPlace::ALL.chunks(columns) {
        let mut line = row![].spacing(SPACE_5);
        for &place in places {
            let (name, detail) = place.label();
            line = line.push(setting(
                name,
                (!sizes.compact).then(|| detail.to_string()),
                switch(
                    props.pet.choice.at(place).is_some(),
                    move |on| SettingsMessage::Pet(PetMessage::SetPlace(place, on)),
                    theme,
                ),
                theme,
            ));
        }
        lines.push(line.into());
    }
    block(
        (Icon::Home, CategoryColor::Sage, "Onde aparece"),
        None,
        rows(lines, theme),
        theme,
    )
    .into()
}
