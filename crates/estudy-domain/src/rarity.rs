//! Raridade das plantas e das peças da loja.

/// O quanto o desenho é elaborado e o que ele faz de especial.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Rarity {
    /// Desenho simples.
    #[default]
    Common,
    /// Desenho trabalhado e movimento diferente dos comuns.
    Rare,
    /// Desenho, efeito e movimento que só ele tem.
    Legendary,
}

impl Rarity {
    /// Todas, da mais simples à mais elaborada.
    pub const ALL: [Self; 3] = [Self::Common, Self::Rare, Self::Legendary];

    /// Nome exibido.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Common => "Comum",
            Self::Rare => "Rara",
            Self::Legendary => "Lendária",
        }
    }

    /// Nome da prateleira que as reúne.
    #[must_use]
    pub const fn plural(self) -> &'static str {
        match self {
            Self::Common => "Comuns",
            Self::Rare => "Raras",
            Self::Legendary => "Lendárias",
        }
    }
}
