//! Trecho em laço sem emenda, para quem toca um arquivo em vez de sintetizar em tempo real.

use estudy_domain::DspTrack;

use crate::dsp::DspSynthesizer;

/// Amostras por segundo do trecho; os sons de foco não têm agudos que peçam mais.
pub const LOOP_RATE: u32 = 32_000;

/// Começo descartado, em que o som ainda está surgindo.
const WARMUP_SECONDS: u32 = 2;
/// A primeira onda do mar dura sempre 10 s; descartá-la começa o laço com a água recuada.
const SEA_WARMUP_SECONDS: u32 = 10;

/// Duração sugerida para cada som, sempre abaixo de 900 KB.
#[must_use]
pub const fn loop_seconds(track: DspTrack) -> u32 {
    match track {
        // A onda seguinte à descartada; assim o laço fecha perto do fundo dela.
        DspTrack::Sea => 13,
        _ => 12,
    }
}

/// Gera `seconds` de `track` em mono e volume cheio, prontos para repetir sem fim.
///
/// O que vem depois do fim é cruzado sobre o primeiro segundo, então a última amostra
/// continua na primeira.
#[must_use]
pub fn looped(track: DspTrack, seconds: u32) -> Vec<i16> {
    let length = (seconds * LOOP_RATE) as usize;
    let cross = (LOOP_RATE as usize).min(length);
    let warmup = match track {
        DspTrack::Sea => SEA_WARMUP_SECONDS,
        _ => WARMUP_SECONDS,
    };
    let mut synth = DspSynthesizer::new(LOOP_RATE);
    let mut next = || {
        let (left, right) = synth.next_stereo_frame(track, 1.0);
        f32::midpoint(left, right)
    };
    for _ in 0..warmup * LOOP_RATE {
        next();
    }
    let mut sound: Vec<f32> = std::iter::repeat_with(next).take(length + cross).collect();
    let (start, tail) = sound.split_at_mut(length);
    for (index, (head, after)) in start.iter_mut().zip(tail).enumerate() {
        #[allow(clippy::cast_precision_loss)]
        let t = index as f32 / cross as f32;
        // Raízes mantêm a potência: ruídos diferentes não se somam em amplitude.
        *head = *head * t.sqrt() + *after * (1.0 - t).sqrt();
    }
    sound.truncate(length);
    sound.into_iter().map(to_i16).collect()
}

#[allow(clippy::cast_possible_truncation)]
pub(crate) fn to_i16(sample: f32) -> i16 {
    (sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRACKS: [DspTrack; 5] = [
        DspTrack::Rain,
        DspTrack::Wind,
        DspTrack::Sea,
        DspTrack::Fireplace,
        DspTrack::BrownNoise,
    ];

    fn rms(samples: &[i16]) -> f64 {
        let sum: f64 = samples.iter().map(|&s| f64::from(s).powi(2)).sum();
        #[allow(clippy::cast_precision_loss)]
        let count = samples.len() as f64;
        (sum / count).sqrt()
    }

    #[test]
    fn o_trecho_tem_o_tamanho_pedido_e_so_o_silencio_e_mudo() {
        for track in TRACKS {
            let sound = looped(track, loop_seconds(track));
            let wanted = (loop_seconds(track) * LOOP_RATE) as usize;
            assert_eq!(sound.len(), wanted, "{track:?}");
            assert!(sound.len() * 2 <= 900_000, "{track:?}");
            assert!(sound.iter().any(|&s| s != 0), "{track:?}");
            assert!(
                sound.iter().all(|&s| s.unsigned_abs() < 32_767),
                "{track:?}"
            );
        }
        let silence = looped(DspTrack::Silence, 2);
        assert_eq!(silence.len(), 2 * LOOP_RATE as usize);
        assert!(silence.iter().all(|&s| s == 0));
    }

    #[test]
    fn a_volta_ao_comeco_nao_estala() {
        for track in TRACKS {
            let sound = looped(track, loop_seconds(track));
            let (first, last) = (sound[0], sound[sound.len() - 1]);
            let neighbours = sound[..2_000]
                .windows(2)
                .chain(sound[sound.len() - 2_000..].windows(2))
                .map(|pair| pair[0].abs_diff(pair[1]))
                .fold(0, u16::max);
            assert!(first.abs_diff(last) <= neighbours, "{track:?}");
        }
    }

    #[test]
    fn a_emenda_tem_o_mesmo_volume_do_resto() {
        for track in [DspTrack::Rain, DspTrack::BrownNoise] {
            let sound = looped(track, loop_seconds(track));
            let (seam, rest) = sound.split_at(LOOP_RATE as usize);
            let decibels = 20.0 * (rms(seam) / rms(rest)).log10();
            assert!(decibels.abs() <= 2.0, "{track:?}: {decibels:.1} dB");
        }
    }
}
