//! Como cada tela entra: três movimentos curtos, escolhidos pelo que mudou.

/// Quanto o módulo recém-aberto sobe até o lugar.
const RISE: f32 = 14.0;

/// Entrada da tela que acabou de aparecer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Motion {
    /// Outro módulo: sobe de leve enquanto aparece.
    #[default]
    Module,
    /// Outra aba do mesmo módulo: só aparece, sem sair do lugar.
    Tab,
    /// Modo Foco: aparece devagar, para acalmar.
    Focus,
}

impl Motion {
    pub(crate) const fn between(focus_changed: bool, route_changed: bool) -> Self {
        if focus_changed {
            Self::Focus
        } else if route_changed {
            Self::Module
        } else {
            Self::Tab
        }
    }

    /// Avanço por quadro de 16 ms.
    pub(crate) const fn step(self) -> f32 {
        match self {
            Self::Module => 0.11,
            Self::Tab => 0.14,
            Self::Focus => 0.055,
        }
    }

    /// Recuo no topo enquanto a tela chega.
    pub(crate) fn rise(self, progress: f32) -> f32 {
        match self {
            Self::Module => RISE * rest(progress),
            Self::Tab | Self::Focus => 0.0,
        }
    }

    /// Opacidade do véu sobre a tela; some conforme ela chega.
    pub(crate) fn veil(self, progress: f32) -> f32 {
        let start = match self {
            Self::Module => 0.85,
            Self::Tab => 0.65,
            Self::Focus => 1.0,
        };
        start * rest(progress)
    }
}

/// O que falta, desacelerando no fim.
fn rest(progress: f32) -> f32 {
    let left = 1.0 - progress.clamp(0.0, 1.0);
    left * left
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_kind_of_change_has_its_own_entrance() {
        assert_eq!(Motion::between(true, true), Motion::Focus);
        assert_eq!(Motion::between(false, true), Motion::Module);
        assert_eq!(Motion::between(false, false), Motion::Tab);
    }

    #[test]
    fn only_a_new_module_moves_and_every_veil_ends_clear() {
        assert!(Motion::Module.rise(0.0) > 0.0);
        assert!(Motion::Tab.rise(0.0).abs() < f32::EPSILON);
        for motion in [Motion::Module, Motion::Tab, Motion::Focus] {
            assert!(motion.veil(0.0) > 0.0);
            assert!(motion.veil(1.0).abs() < f32::EPSILON);
            assert!(motion.rise(1.0).abs() < f32::EPSILON);
        }
    }
}
