//! Testes de contrato do sintetizador procedural DSP e controle lock-free.

#![allow(clippy::expect_used)]

#[cfg(feature = "device")]
use estudy_audio::{AudioCommandState, AudioController};
use estudy_audio::{DspSynthesizer, TARGET_LUFS};
use estudy_domain::DspTrack;

const RATE: usize = 48_000;

fn largest_step(samples: &[f32]) -> f32 {
    let pairs = samples.iter().zip(&samples[2..]);
    pairs.map(|(a, b)| (a - b).abs()).fold(0.0, f32::max)
}

#[test]
fn every_sound_is_soft_and_sits_near_the_same_volume() {
    for track in DspTrack::ALL {
        let mut synth = DspSynthesizer::new(48_000);
        let mut buffer = vec![0.0_f32; RATE * 2 * 30];
        synth.render_interleaved(track, 1.0, &mut buffer);
        if track == DspTrack::Silence {
            assert!(buffer.iter().all(|&sample| sample == 0.0));
            continue;
        }
        let settled = &buffer[RATE * 4..];
        #[allow(clippy::cast_precision_loss)]
        let power = settled.iter().map(|s| s * s).sum::<f32>() / settled.len() as f32;
        let level = 10.0 * power.log10();
        assert!((level - TARGET_LUFS).abs() < 4.5, "{track:?}: {level} dB");
        let peak = settled.iter().fold(0.0_f32, |top, s| top.max(s.abs()));
        assert!(peak < 0.6, "{track:?} com pico {peak}");
        // Um salto grande entre amostras é estalo ou chiado agudo.
        let step = largest_step(&buffer);
        assert!(step < 0.08, "{track:?} salta {step}");
    }
}

#[test]
fn starting_changing_and_stopping_never_click() {
    let mut synth = DspSynthesizer::new(48_000);
    let mut heard = Vec::new();
    for track in [
        DspTrack::Rain,
        DspTrack::BrownNoise,
        DspTrack::Sea,
        DspTrack::Silence,
    ] {
        let mut second = vec![0.0_f32; RATE * 2 * 2];
        synth.render_interleaved(track, 1.0, &mut second);
        heard.extend(second);
    }
    assert!(heard[0].abs() < 0.001);
    assert!(largest_step(&heard) < 0.08);
    assert!(heard[heard.len() - 200..].iter().all(|&s| s == 0.0));
}

#[cfg(feature = "device")]
#[test]
fn should_update_lock_free_audio_commands_and_start_gracefully() {
    let state = AudioCommandState::new();
    state.set_track(DspTrack::Rain);
    state.set_volume_percent(65);
    state.set_muted(false);
    state.set_playing(true);

    let snap = state.snapshot();
    assert_eq!(snap.track, DspTrack::Rain);
    assert_eq!(snap.volume_percent, 65);
    assert!(!snap.muted);
    assert!(snap.playing);

    let controller = AudioController::start_silent_for_test();
    controller.apply(DspTrack::Wind, 80, false, true);
    assert_eq!(controller.commands().snapshot().track, DspTrack::Wind);
}
