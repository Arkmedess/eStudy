//! Cartão `2 Bloco de Foco & Som` com seletor unificado de áudio (`DSP` / `Música`).

use estudy_ui_kit::widgets::{icon_svg, segmented_switch, shaped_text, soft_pill_chip};
use estudy_ui_kit::{
    EstudyTheme, FONT_MONO, FONT_SANS, FONT_SANS_MEDIUM, FONT_SANS_SEMIBOLD, FONT_SIZE_SM,
    FONT_SIZE_XS, Icon, RADIUS_CONTROL, SPACE_1, SPACE_2,
};
use iced::widget::{button, column, container, image, row, text_input};
use iced::{Alignment, Border, ContentFit, Element, Length};

use super::{HomeDeskEvent, truncate_card_label};
use crate::features::focus::{FocusMessage, FocusState, view_home_pomodoro_card_with_audio};
use crate::features::home::state::{
    HomeAudioTab, HomeDashboardData, HomeMessage, SpotifyCardState, SpotifyTrackInfo,
};
use crate::features::home::view::HomeViewProps;

pub(in crate::features::home) fn view_home_focus_with_audio<'a>(
    data: &'a HomeDashboardData,
    props: &HomeViewProps<'a>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let active_task_title = props.projects.active_focus_task_title();
    let audio_slot = view_home_unified_audio_slot(data, props.focus, theme);

    view_home_pomodoro_card_with_audio(
        props.focus,
        active_task_title,
        Some(audio_slot),
        theme,
        HomeDeskEvent::Focus,
    )
}

fn view_home_unified_audio_slot<'a>(
    data: &'a HomeDashboardData,
    focus: &'a FocusState,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let audio_switch = segmented_switch(
        &HomeAudioTab::ALL,
        data.audio_tab,
        |tab| HomeDeskEvent::Home(HomeMessage::SelectAudioTab(tab)),
        theme,
    );

    let header_row = row![
        audio_switch,
        container(shaped_text(
            match data.audio_tab {
                HomeAudioTab::FocusDsp => "-16 LUFS · DSP",
                HomeAudioTab::MusicMpris => "MPRIS · Link",
            },
            theme.fs(10.5),
            FONT_MONO,
            theme.text_muted,
        ))
        .align_x(Alignment::End)
        .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill);

    let body: Element<'a, HomeDeskEvent> = match data.audio_tab {
        HomeAudioTab::FocusDsp => view_dsp_audio_pills(focus, theme),
        HomeAudioTab::MusicMpris => view_spotify_compact_slot(&data.spotify, theme),
    };

    column![header_row, body]
        .spacing(7.0)
        .width(Length::Fill)
        .into()
}

fn view_dsp_audio_pills(focus: &FocusState, theme: EstudyTheme) -> Element<'_, HomeDeskEvent> {
    let mut track_row = row![].spacing(4.0).align_y(Alignment::Center);
    for track in estudy_domain::DspTrack::ALL {
        let active = focus.dsp_track == track && !focus.muted;
        track_row = track_row.push(soft_pill_chip(
            track.label(),
            active,
            10.5,
            [3.5, 7.5],
            HomeDeskEvent::Focus(FocusMessage::SelectDspTrack(track)),
            theme,
        ));
    }
    track_row.wrap().vertical_spacing(4.0).into()
}

fn view_spotify_compact_slot(
    spotify: &SpotifyCardState,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    if spotify.editing {
        return view_spotify_editor(spotify, theme);
    }
    if let Some(track) = &spotify.track {
        return view_spotify_playing_row(track, spotify.cover_handle.as_ref(), theme);
    }

    let hint_text = spotify
        .status_hint
        .as_deref()
        .unwrap_or("Sincronize player ativo ou cole link");

    container(
        row![
            icon_svg(Icon::Music, 16.0, theme.text_muted),
            shaped_text(
                hint_text,
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            )
            .width(Length::Fill),
            button(shaped_text(
                if spotify.syncing {
                    "..."
                } else {
                    "Sincronizar"
                },
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_SEMIBOLD,
                theme.accent,
            ))
            .on_press(HomeDeskEvent::Home(HomeMessage::RequestSpotifySync))
            .padding([4.0, 9.0])
            .style(move |_, status| theme.ghost_button_style(status)),
            button(shaped_text(
                "Link",
                theme.fs(FONT_SIZE_XS),
                FONT_SANS_MEDIUM,
                theme.text_muted,
            ))
            .on_press(HomeDeskEvent::Home(HomeMessage::ToggleSpotifyEditor))
            .padding([4.0, 8.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        ]
        .spacing(SPACE_2)
        .align_y(Alignment::Center)
        .width(Length::Fill),
    )
    .padding([6.0, 10.0])
    .width(Length::Fill)
    .style(move |_| theme.soft_surface_style())
    .into()
}

fn view_spotify_playing_row<'a>(
    track: &'a SpotifyTrackInfo,
    cover_handle: Option<&'a image::Handle>,
    theme: EstudyTheme,
) -> Element<'a, HomeDeskEvent> {
    let art: Element<'a, HomeDeskEvent> = if let Some(handle) = cover_handle {
        container(
            image(handle.clone())
                .width(Length::Fixed(42.0))
                .height(Length::Fixed(42.0))
                .content_fit(ContentFit::Cover),
        )
        .width(Length::Fixed(42.0))
        .height(Length::Fixed(42.0))
        .clip(true)
        .style(move |_| container::Style {
            background: Some(theme.surface_soft.into()),
            border: Border {
                color: theme.border_subtle,
                width: 1.0,
                radius: RADIUS_CONTROL.into(),
            },
            ..container::Style::default()
        })
        .into()
    } else {
        container(icon_svg(Icon::Music, 18.0, theme.accent))
            .width(Length::Fixed(42.0))
            .height(Length::Fixed(42.0))
            .center_x(Length::Fixed(42.0))
            .center_y(Length::Fixed(42.0))
            .style(move |_| container::Style {
                background: Some(theme.accent_subtle.into()),
                border: Border {
                    color: theme.border_subtle,
                    width: 1.0,
                    radius: RADIUS_CONTROL.into(),
                },
                ..container::Style::default()
            })
            .into()
    };

    row![
        art,
        column![
            shaped_text(
                truncate_card_label(&track.title, 26),
                theme.fs(FONT_SIZE_SM),
                FONT_SANS_SEMIBOLD,
                theme.text_primary,
            ),
            shaped_text(
                truncate_card_label(&track.artist, 28),
                theme.fs(FONT_SIZE_XS),
                FONT_SANS,
                theme.text_muted,
            ),
        ]
        .spacing(2.0)
        .width(Length::Fill),
        button(icon_svg(Icon::RotateCcw, 13.5, theme.text_muted))
            .on_press(HomeDeskEvent::Home(HomeMessage::RequestSpotifySync))
            .padding([5.0, 7.0])
            .style(move |_, status| theme.subtle_button_style(status)),
        button(icon_svg(Icon::Pencil, 13.5, theme.text_muted))
            .on_press(HomeDeskEvent::Home(HomeMessage::ToggleSpotifyEditor))
            .padding([5.0, 7.0])
            .style(move |_, status| theme.subtle_button_style(status)),
    ]
    .spacing(SPACE_2)
    .align_y(Alignment::Center)
    .width(Length::Fill)
    .into()
}

fn view_spotify_editor(
    spotify: &SpotifyCardState,
    theme: EstudyTheme,
) -> Element<'_, HomeDeskEvent> {
    let link_input = text_input(
        "Link do Spotify (open.spotify.com/...)",
        &spotify.link_input,
    )
    .on_input(|v| HomeDeskEvent::Home(HomeMessage::SpotifyLinkInputChanged(v)))
    .on_submit(HomeDeskEvent::Home(HomeMessage::SubmitSpotifyManualOrLink))
    .size(theme.fs(FONT_SIZE_XS))
    .padding([6.0, 9.0])
    .width(Length::Fill)
    .style(move |_, status| theme.soft_input_style(status));

    let title_input = text_input("Título", &spotify.title_input)
        .on_input(|v| HomeDeskEvent::Home(HomeMessage::SpotifyTitleInputChanged(v)))
        .size(theme.fs(FONT_SIZE_XS))
        .padding([6.0, 9.0])
        .width(Length::FillPortion(1))
        .style(move |_, status| theme.soft_input_style(status));

    let artist_input = text_input("Artista", &spotify.artist_input)
        .on_input(|v| HomeDeskEvent::Home(HomeMessage::SpotifyArtistInputChanged(v)))
        .on_submit(HomeDeskEvent::Home(HomeMessage::SubmitSpotifyManualOrLink))
        .size(theme.fs(FONT_SIZE_XS))
        .padding([6.0, 9.0])
        .width(Length::FillPortion(1))
        .style(move |_, status| theme.soft_input_style(status));

    let save_btn = button(shaped_text(
        "Salvar",
        theme.fs(FONT_SIZE_XS),
        FONT_SANS_SEMIBOLD,
        theme.on_accent,
    ))
    .on_press(HomeDeskEvent::Home(HomeMessage::SubmitSpotifyManualOrLink))
    .padding([6.0, 12.0])
    .style(move |_, status| theme.primary_button_style(status));

    let cancel_btn = button(icon_svg(Icon::X, 13.5, theme.text_muted))
        .on_press(HomeDeskEvent::Home(HomeMessage::ToggleSpotifyEditor))
        .padding([6.0, 8.0])
        .style(move |_, status| theme.subtle_button_style(status));

    column![
        link_input,
        row![title_input, artist_input, save_btn, cancel_btn]
            .spacing(SPACE_1)
            .align_y(Alignment::Center)
            .width(Length::Fill),
    ]
    .spacing(SPACE_2)
    .width(Length::Fill)
    .into()
}
