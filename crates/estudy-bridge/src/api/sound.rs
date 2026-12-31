//! Sons do foco: o trecho em laço que o Android toca.

use std::io::Write as _;

use estudy_app::SoundService;
use estudy_audio::{loop_seconds, looped};
use estudy_domain::DspTrack;

use super::{Core, Failure, FailureKind, wall};

/// Muda quando a síntese muda, para o arquivo guardado não ficar velho.
const RECIPE: u32 = 1;

/// Um som.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundItem {
    /// Nome curto.
    pub key: String,
    /// Nome.
    pub name: String,
}

/// Escolha de som deste celular.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SoundView {
    /// Todos, com o silêncio na frente.
    pub sounds: Vec<SoundItem>,
    /// O escolhido.
    pub chosen: String,
    /// Volume, de 0 a 100.
    pub volume: u32,
}

impl Core {
    /// Sons e a escolha de agora.
    pub fn sound(&self) -> Result<SoundView, Failure> {
        let (track, volume) = SoundService::load(&self.lock().0)?;
        Ok(SoundView {
            sounds: DspTrack::ALL
                .into_iter()
                .map(|track| SoundItem {
                    key: track.as_str().to_string(),
                    name: track.label().to_string(),
                })
                .collect(),
            chosen: track.as_str().to_string(),
            volume: volume.into(),
        })
    }

    /// Escolhe o som e o volume.
    pub fn choose_sound(&self, key: String, volume: u32, now: i64) -> Result<(), Failure> {
        let volume = u8::try_from(volume.min(100)).unwrap_or(100);
        Ok(SoundService::choose(
            &self.lock().0,
            &key,
            volume,
            wall(now)?,
        )?)
    }

    /// Arquivo do som escolhido, feito na primeira vez; vazio no silêncio.
    pub fn sound_file(&self) -> Result<Option<String>, Failure> {
        let (track, _) = SoundService::load(&self.lock().0)?;
        if track == DspTrack::Silence {
            return Ok(None);
        }
        let folder = self.paths.logs_dir().with_file_name("sounds");
        let file = folder.join(format!("{}-{RECIPE}.pcm", track.as_str()));
        if !file.exists() {
            save(&folder, &file, &looped(track, loop_seconds(track))).map_err(|err| {
                tracing::warn!(target: "estudy.phone", error = %err, "som não gravado");
                Failure {
                    kind: FailureKind::Storage,
                    message: format!("som: {err}"),
                }
            })?;
        }
        Ok(Some(file.to_string_lossy().into_owned()))
    }
}

/// Grava ao lado e só então troca o nome: um arquivo pela metade nunca toca.
fn save(folder: &std::path::Path, file: &std::path::Path, samples: &[i16]) -> std::io::Result<()> {
    std::fs::create_dir_all(folder)?;
    let draft = file.with_extension("part");
    let mut out = std::io::BufWriter::new(std::fs::File::create(&draft)?);
    for sample in samples {
        out.write_all(&sample.to_le_bytes())?;
    }
    out.flush()?;
    std::fs::rename(draft, file)
}
