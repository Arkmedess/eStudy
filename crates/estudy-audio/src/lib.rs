//! Sons de foco sintetizados no próprio aparelho.
//!
//! No computador, a síntese toca em tempo real (feature `device`, ligada por padrão). O celular
//! usa só o trecho em laço de [`looped`], gerado uma vez.

#[cfg(feature = "device")]
mod device;
pub mod dsp;
mod looped;

#[cfg(feature = "device")]
pub use device::{AudioCommandSnapshot, AudioCommandState, AudioController};
pub use dsp::{DspSynthesizer, TARGET_LUFS};
pub use looped::{LOOP_RATE, loop_seconds, looped};
