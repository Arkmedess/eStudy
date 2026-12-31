//! Claro ou escuro.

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
