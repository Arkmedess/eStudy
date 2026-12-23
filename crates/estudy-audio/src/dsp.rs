//! Sons de foco sintetizados em tempo real: ruídos macios, sem tons puros nem gravações.

use estudy_domain::DspTrack;

/// Volume percebido de todos os sons com o controle no máximo, para ficarem atrás do estudo.
/// Os ganhos abaixo foram acertados com o medidor `ebur128` do `ffmpeg`.
pub const TARGET_LUFS: f32 = -24.0;

/// Tempo que o som leva para surgir ou sumir, inclusive ao trocar de faixa.
const FADE_SECONDS: f32 = 0.6;
const DROPS: usize = 8;

/// Filtro de um polo: deixa passar o que está abaixo do corte.
#[derive(Debug, Clone, Copy, Default)]
struct Low(f32);

impl Low {
    fn pass(&mut self, input: f32, amount: f32) -> f32 {
        self.0 += (input - self.0) * amount;
        self.0
    }
}

/// Dois polos embaixo e um em cima: a faixa de ruído de cada som.
#[derive(Debug, Clone, Copy, Default)]
struct Band {
    low: [Low; 2],
    floor: Low,
}

impl Band {
    fn pass(&mut self, input: f32, top: f32, bottom: f32) -> f32 {
        let first = self.low[0].pass(input, top);
        let soft = self.low[1].pass(first, top);
        soft - self.floor.pass(soft, bottom)
    }
}

/// Valor que passeia devagar entre 0 e 1, sem repetir como um LFO.
#[derive(Debug, Clone, Copy)]
struct Drift {
    target: f32,
    left: f32,
    smooth: [Low; 2],
}

impl Drift {
    const fn new() -> Self {
        Self {
            target: 0.5,
            left: 0.0,
            smooth: [Low(0.5); 2],
        }
    }
}

/// Um estalo da lareira ou um pingo da chuva: seno curto que some sozinho.
#[derive(Debug, Clone, Copy, Default)]
struct Drop {
    /// Seno e cosseno da oscilação.
    wave: (f32, f32),
    turn: (f32, f32),
    level: f32,
    rise: f32,
    decay: f32,
    pan: f32,
}

/// Estado da síntese; nada é alocado por amostra.
#[derive(Debug, Clone)]
pub struct DspSynthesizer {
    rate: f32,
    noise: u64,
    playing: DspTrack,
    fade: f32,
    volume: f32,
    beds: [Band; 2],
    hums: [Band; 2],
    drift: Drift,
    drops: [Drop; DROPS],
    next_drop: usize,
    /// Posição na onda do mar (`0..1`) e a duração dela em segundos.
    wave: (f32, f32),
}

impl DspSynthesizer {
    /// Prepara a síntese para a taxa de amostragem informada (`Hz`).
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn new(sample_rate_hz: u32) -> Self {
        Self {
            rate: sample_rate_hz.max(8_000) as f32,
            noise: 0x5EED_CAFE_BABE_1337,
            playing: DspTrack::Silence,
            fade: 0.0,
            volume: 0.0,
            beds: [Band::default(); 2],
            hums: [Band::default(); 2],
            drift: Drift::new(),
            drops: [Drop::default(); DROPS],
            next_drop: 0,
            wave: (0.0, 10.0),
        }
    }

    /// Preenche um buffer estéreo intercalado (`L, R, L, R...`).
    pub fn render_interleaved(&mut self, track: DspTrack, volume: f32, output: &mut [f32]) {
        for pair in output.as_chunks_mut::<2>().0 {
            let (left, right) = self.next_stereo_frame(track, volume);
            pair[0] = left;
            pair[1] = right;
        }
    }

    /// Próximo par de amostras. Trocar de som ou parar passa sempre pelo silêncio, sem estalo.
    pub fn next_stereo_frame(&mut self, track: DspTrack, volume: f32) -> (f32, f32) {
        let step = 1.0 / (FADE_SECONDS * self.rate);
        if track == self.playing {
            self.fade = (self.fade + step).min(1.0);
        } else {
            self.fade -= step;
            if self.fade <= 0.0 {
                self.fade = 0.0;
                self.playing = track;
            }
        }
        if self.playing == DspTrack::Silence {
            return (0.0, 0.0);
        }
        // O ouvido percebe volume em razão, não em soma: ao quadrado, metade soa como metade.
        let wanted = volume.clamp(0.0, 1.0).powi(2);
        self.volume += (wanted - self.volume) * self.cut(8.0);
        let (left, right) = match self.playing {
            DspTrack::Silence => (0.0, 0.0),
            DspTrack::Rain => self.rain(),
            DspTrack::Wind => self.wind(),
            DspTrack::Sea => self.sea(),
            DspTrack::Fireplace => self.fireplace(),
            DspTrack::BrownNoise => self.brown_noise(),
        };
        let curve = self.fade * self.fade * (3.0 - 2.0 * self.fade);
        let gain = curve * self.volume;
        (soft_limit(left * gain), soft_limit(right * gain))
    }

    /// Quanto um filtro de um polo anda por amostra para cortar em `hertz`.
    fn cut(&self, hertz: f32) -> f32 {
        let x = std::f32::consts::TAU * hertz / self.rate;
        x / (1.0 + x)
    }

    fn unit(&mut self) -> f32 {
        let mut x = self.noise;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.noise = x;
        #[allow(clippy::cast_precision_loss)]
        let unit = ((x >> 40) as f32) / 16_777_215.0;
        unit
    }

    /// Ruído nos dois canais; `shared` é o quanto eles têm em comum.
    fn hiss(&mut self, shared: f32) -> [f32; 2] {
        let middle = (self.unit() * 2.0 - 1.0) * shared;
        [0, 1].map(|_| middle + (self.unit() * 2.0 - 1.0) * (1.0 - shared))
    }

    fn bed(&mut self, noise: [f32; 2], top: f32, bottom: f32) -> [f32; 2] {
        let (top, bottom) = (self.cut(top), self.cut(bottom));
        [
            self.beds[0].pass(noise[0], top, bottom),
            self.beds[1].pass(noise[1], top, bottom),
        ]
    }

    fn hum(&mut self, noise: [f32; 2], top: f32) -> [f32; 2] {
        let (top, bottom) = (self.cut(top), self.cut(25.0));
        [
            self.hums[0].pass(noise[0], top, bottom),
            self.hums[1].pass(noise[1], top, bottom),
        ]
    }

    /// Passeio lento: escolhe um alvo novo a cada `seconds`, mais ou menos.
    fn wander(&mut self, seconds: f32) -> f32 {
        self.drift.left -= 1.0 / self.rate;
        if self.drift.left <= 0.0 {
            self.drift.target = self.unit();
            self.drift.left = seconds * (0.6 + 0.8 * self.unit());
        }
        let pace = self.cut(0.5 / seconds);
        let first = self.drift.smooth[0].pass(self.drift.target, pace);
        self.drift.smooth[1].pass(first, pace)
    }

    /// Solta um pingo com a chance pedida (`per_second`).
    fn maybe_drop(&mut self, per_second: f32, tone: (f32, f32), seconds: f32, level: f32) {
        if self.unit() * self.rate >= per_second {
            return;
        }
        let hertz = tone.0 + (tone.1 - tone.0) * self.unit();
        let (sin, cos) = (std::f32::consts::TAU * hertz / self.rate).sin_cos();
        let strength = self.unit();
        let length = seconds * (0.5 + self.unit());
        self.drops[self.next_drop] = Drop {
            wave: (0.0, 1.0),
            turn: (sin, cos),
            level: level * strength * strength,
            rise: 0.0,
            decay: 1.0 - 1.0 / (length * self.rate),
            pan: 0.2 + 0.6 * self.unit(),
        };
        self.next_drop = (self.next_drop + 1) % DROPS;
    }

    fn falling_drops(&mut self) -> [f32; 2] {
        let rise = self.cut(300.0);
        let mut mix = [0.0; 2];
        for drop in self.drops.iter_mut().filter(|d| d.level > 1e-5) {
            let (sin, cos) = drop.wave;
            drop.wave = (
                sin * drop.turn.1 + cos * drop.turn.0,
                cos * drop.turn.1 - sin * drop.turn.0,
            );
            drop.level *= drop.decay;
            drop.rise += (1.0 - drop.rise) * rise;
            let sound = drop.wave.0 * drop.level * drop.rise;
            mix[0] += sound * (1.0 - drop.pan);
            mix[1] += sound * drop.pan;
        }
        mix
    }

    /// Chuva na janela: chiado macio, fundo grave e pingos discretos.
    fn rain(&mut self) -> (f32, f32) {
        let noise = self.hiss(0.25);
        let bed = self.bed(noise, 1_900.0, 220.0);
        let hum = self.hum(noise, 160.0);
        let swell = 0.88 + 0.24 * self.wander(7.0);
        self.maybe_drop(14.0, (500.0, 1_500.0), 0.012, 0.05);
        let drops = self.falling_drops();
        stereo(|i| (bed[i] * 0.42 + hum[i] * 0.9) * swell + drops[i])
    }

    /// Vento entre as árvores: a rajada abre o som e aumenta o volume junto.
    fn wind(&mut self) -> (f32, f32) {
        let gust = self.wander(5.0);
        let noise = self.hiss(0.45);
        let bed = self.bed(noise, 260.0 + 640.0 * gust, 130.0);
        let hum = self.hum(noise, 110.0);
        let force = 0.45 + 0.9 * gust;
        stereo(|i| bed[i] * 0.95 * force + hum[i] * 0.75)
    }

    /// Ondas de 9 a 14 segundos: a água sobe depressa e recua devagar.
    fn sea(&mut self) -> (f32, f32) {
        self.wave.0 += 1.0 / (self.wave.1 * self.rate);
        if self.wave.0 >= 1.0 {
            self.wave = (0.0, 9.0 + 5.0 * self.unit());
        }
        let at = self.wave.0;
        let side = if at < 0.35 {
            at / 0.35
        } else {
            (1.0 - at) / 0.65
        };
        let crest = side * side * (3.0 - 2.0 * side);
        let noise = self.hiss(0.35);
        let bed = self.bed(noise, 380.0 + 1_100.0 * crest, 120.0);
        let hum = self.hum(noise, 130.0);
        let force = 0.22 + 0.62 * crest;
        stereo(|i| bed[i] * 0.96 * force + hum[i] * 1.05)
    }

    /// Lareira: fogo grave que oscila e estalos espaçados.
    fn fireplace(&mut self) -> (f32, f32) {
        let flame = 0.75 + 0.5 * self.wander(0.9);
        let noise = self.hiss(0.6);
        let bed = self.bed(noise, 420.0, 90.0);
        let hum = self.hum(noise, 95.0);
        self.maybe_drop(3.5, (700.0, 2_200.0), 0.006, 0.2);
        let sparks = self.falling_drops();
        stereo(|i| (bed[i] * 0.85 + hum[i] * 2.1) * flame + sparks[i])
    }

    /// Ruído marrom: grave e parejo, para cobrir conversa e trânsito.
    fn brown_noise(&mut self) -> (f32, f32) {
        let noise = self.hiss(0.5);
        let hum = self.hum(noise, 140.0);
        let bed = self.bed(noise, 500.0, 60.0);
        stereo(|i| hum[i] * 1.7 + bed[i] * 0.55)
    }
}

fn stereo(channel: impl Fn(usize) -> f32) -> (f32, f32) {
    (channel(0), channel(1))
}

/// Reto até metade da escala; acima disso arredonda o pico em vez de cortar.
fn soft_limit(sample: f32) -> f32 {
    let size = sample.abs();
    if size <= 0.5 {
        sample
    } else {
        (0.5 + 0.3 * ((size - 0.5) / 0.3).tanh()).copysign(sample)
    }
}
