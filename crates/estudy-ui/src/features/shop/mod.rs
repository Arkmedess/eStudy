//! Loja: vitrine, inventário, extrato e check-in. Nada aqui custa dinheiro.

mod inventory;
mod ledger;
mod parts;
mod pet_slot;
mod piece;
mod showcase;
mod state;
mod view;

pub(crate) use parts::name_of as offer_name;
pub(crate) use piece::key_of;
pub use piece::{Piece, piece_of};
pub use state::{
    Aisle, LedgerFilter, ShopMessage, ShopState, ShopTab, Standing, WalletRequest, WalletView,
};
pub(crate) use view::view_trial_bar;
pub use view::{Preview, ShopProps, view_shop};
