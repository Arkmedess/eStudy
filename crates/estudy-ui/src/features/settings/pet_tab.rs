//! Aba `Pet`: o cantinho dele, a aparência e onde ele aparece.

use chrono::Datelike;
use estudy_ui_kit::widgets::{hairline_divider, progress_track, shaped_text};
use estudy_ui_kit::{
    CategoryColor, EstudyTheme, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SERIF_MEDIUM,
    FONT_SIZE_BASE, FONT_SIZE_LG, FONT_SIZE_SM, FONT_SIZE_XS, INSET_BLOCK, INSET_CHIP, Icon,
    PetLook, PetPlace, PetPose, SPACE_1, SPACE_2, SPACE_3, SPACE_5, view_coin, view_pet, view_room,
};
use iced::widget::{Space, column, container, row, stack, text_input};
use iced::{Alignment, Element, Length};

use super::parts::{block, muted, option, rows, setting, switch};
use super::pet::{PetMessage, PetPrefs};
use super::state::SettingsMessage;
use super::view::SettingsViewProps;
use crate::shared::month_name_pt;

type View<'a> = Element<'a, SettingsMessage>;

const ROOM_PET: f32 = 168.0;
const SAMPLE: f32 = 72.0;
const COATS_PER_LINE: usize = 6;

pub(super) fn view<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let body = props.area.width - 44.0;
    let room = if props.wide() {
        (body * 0.42).clamp(400.0, 640.0)
    } else {
        body
    };
    let choices = column![
        coats_card(props, theme),
        accessories_card(props, theme),
        places_card(props.pet, theme),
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

/// O pet com aquela aparência, o nome da opção e o preço, se ela ainda está na Loja.
fn sample<'a>(
    look: PetLook,
    (name, price): (&'static str, Option<i64>),
    active: bool,
    message: SettingsMessage,
    theme: EstudyTheme,
) -> View<'a> {
    let caption =
        |content: String, ink| shaped_text(content, theme.fs(FONT_SIZE_XS), FONT_SANS_MEDIUM, ink);
    let mut label = row![caption(name.to_string(), theme.text_primary)]
        .spacing(SPACE_1)
        .align_y(Alignment::Center);
    if let Some(price) = price {
        label = label
            .push(view_coin(theme.fs(12.0)))
            .push(caption(price.to_string(), theme.text_muted));
    }
    let content = column![view_pet(look, PetPose::Sit, SAMPLE), label]
        .spacing(SPACE_1)
        .width(Length::Fill)
        .align_x(Alignment::Center);
    option(content, active, false, message, theme)
}

fn coats_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let look = chosen(props.pet, theme);
    let mut lines = column![].spacing(SPACE_2);
    for group in props.coats.chunks(COATS_PER_LINE) {
        let mut line = row![].spacing(SPACE_2);
        for &(coat, price) in group {
            line = line.push(sample(
                PetLook { coat, ..look },
                (coat.label(), price),
                look.coat == coat,
                price.map_or(SettingsMessage::Pet(PetMessage::SetCoat(coat)), |_| {
                    SettingsMessage::SeeInShop(coat)
                }),
                theme,
            ));
        }
        for _ in group.len()..COATS_PER_LINE {
            line = line.push(Space::new().width(Length::Fill));
        }
        lines = lines.push(line);
    }
    block(
        (Icon::Palette, CategoryColor::Ochre, "Quem te acompanha"),
        None,
        lines,
        theme,
    )
    .into()
}

fn accessories_card<'a>(props: &SettingsViewProps<'a>, theme: EstudyTheme) -> View<'a> {
    let look = chosen(props.pet, theme);
    let mut line = row![].spacing(SPACE_2);
    for &neck in &props.neckwear {
        line = line.push(sample(
            PetLook { neck, ..look },
            (neck.label(), None),
            look.neck == neck,
            SettingsMessage::Pet(PetMessage::SetNeck(neck)),
            theme,
        ));
    }
    if props.wreath {
        line = line.push(sample(
            PetLook {
                wreath: true,
                ..look
            },
            ("Coroa", None),
            look.wreath,
            SettingsMessage::Pet(PetMessage::SetWreath(!look.wreath)),
            theme,
        ));
    }
    let glasses = sample(
        PetLook {
            glasses: true,
            ..look
        },
        ("Óculos", None),
        look.glasses,
        SettingsMessage::Pet(PetMessage::SetGlasses(!look.glasses)),
        theme,
    );
    block(
        (Icon::Star, CategoryColor::Lavender, "Acessórios"),
        None,
        line.push(glasses),
        theme,
    )
    .into()
}

fn places_card<'a>(pet: &PetPrefs, theme: EstudyTheme) -> View<'a> {
    let list = PetPlace::ALL
        .into_iter()
        .map(|place| {
            let (name, detail) = place.label();
            setting(
                name,
                Some(detail.to_string()),
                switch(
                    pet.choice.at(place).is_some(),
                    move |on| SettingsMessage::Pet(PetMessage::SetPlace(place, on)),
                    theme,
                ),
                theme,
            )
        })
        .collect();
    block(
        (Icon::Home, CategoryColor::Sage, "Onde aparece"),
        None,
        rows(list, theme),
        theme,
    )
    .padding([INSET_BLOCK, SPACE_5])
    .into()
}
