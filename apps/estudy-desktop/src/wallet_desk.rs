//! Carteira: leitura, check-in e compra pedidos pela Loja.

use estudy_domain::{ClockPort, DomainError, EntityId, SystemClock};
use estudy_storage::{SqliteWalletRepository, StorageError};
use estudy_ui::{WalletRequest, WalletView};
use rusqlite::Connection;

use crate::DesktopShell;
use estudy_app::LOCAL_WALLET_SECRET;

/// Carteira como está no banco; a que não abre explica o motivo na tela.
pub fn read(conn: &Connection, profile_id: &EntityId) -> WalletView {
    match SqliteWalletRepository::book(conn, LOCAL_WALLET_SECRET, profile_id) {
        Ok(book) => WalletView::Ready(Box::new(book)),
        Err(err) => {
            tracing::warn!(target: "estudy.desktop", error = %err, "carteira não carregada");
            WalletView::Failed(err.to_string())
        }
    }
}

/// O motivo da recusa em palavras de quem usa o app.
fn reason(err: &StorageError) -> String {
    match err {
        StorageError::Domain(DomainError::InsufficientBalance {
            available,
            required,
        }) => format!("Faltam {} moedas.", required - available),
        StorageError::Domain(DomainError::ItemNotForSale(_)) => {
            "Este item não está à venda.".to_string()
        }
        StorageError::Domain(DomainError::ClockBehind(last)) => format!(
            "O relógio do computador está antes do último lançamento ({}). Acerte a data para continuar.",
            last.format("%d/%m/%Y")
        ),
        StorageError::Domain(DomainError::WalletChainTampered { .. }) => {
            "A carteira está travada: há lançamentos que não conferem.".to_string()
        }
        other => format!("Nada foi gravado: {other}"),
    }
}

impl DesktopShell {
    /// Atende o pedido da Loja e mostra a carteira de novo.
    pub(crate) fn run_wallet_request(&mut self, request: WalletRequest) {
        let (Some(conn), Some(profile_id)) = (&mut self.conn, self.profile_id) else {
            return;
        };
        let now = SystemClock.now();
        let secret = LOCAL_WALLET_SECRET;
        let outcome = match request {
            WalletRequest::Reload => Ok(None),
            WalletRequest::CheckIn => {
                SqliteWalletRepository::check_in(conn, secret, &profile_id, now)
                    .map(|coins| (coins > 0).then(|| format!("Check-in feito. +{coins} moedas.")))
            }
            WalletRequest::Buy(offer) => {
                SqliteWalletRepository::purchase(conn, secret, &profile_id, offer, now).and_then(
                    |spent| {
                        let book = SqliteWalletRepository::book(conn, secret, &profile_id)?;
                        self.app.bought(offer, spent, book);
                        Ok(None)
                    },
                )
            }
        };
        match outcome {
            Ok(None) => {}
            Ok(Some(done)) => self.app.status_banner = Some(done),
            Err(err) => {
                tracing::warn!(target: "estudy.desktop", error = %err, "pedido da Loja recusado");
                self.app.status_banner = Some(reason(&err));
            }
        }
        self.app.set_wallet(read(conn, &profile_id));
        self.persist_preferences();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::ShellMessage;
    use crate::app_prefs::AppPrefs;
    use estudy_domain::LedgerEntryType;
    use estudy_ui::{AppMessage, AppRoute, SettingsMessage, ShopMessage};
    use estudy_ui_kit::{ShelfWood, ThemePreset};

    struct Sandbox(std::path::PathBuf);

    impl Sandbox {
        fn new() -> Self {
            Self(std::env::temp_dir().join(format!("estudy_wallet_{}", EntityId::new_v7())))
        }

        fn open(&self) -> DesktopShell {
            DesktopShell::boot_from(Some(&self.0), None)
        }
    }

    impl Drop for Sandbox {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn shop(shell: &mut DesktopShell, message: ShopMessage) {
        let _ = shell.update(ShellMessage::App(AppMessage::Shop(message)));
    }

    fn grant(shell: &mut DesktopShell, amount: i64) {
        let profile_id = shell.profile_id.unwrap();
        SqliteWalletRepository::record_entry(
            shell.conn.as_mut().unwrap(),
            LOCAL_WALLET_SECRET,
            &profile_id,
            estudy_domain::WalletEntryDraft {
                id: EntityId::new_v7(),
                entry_type: LedgerEntryType::AdminGrant,
                amount,
                reference_id: "teste".to_string(),
                idempotency_key: "teste".to_string(),
                created_at: SystemClock.now(),
            },
            None,
        )
        .unwrap();
        shop(shell, ShopMessage::Retry);
    }

    #[test]
    fn the_check_in_pays_once_and_survives_reopening() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        shop(&mut shell, ShopMessage::CheckIn);
        shop(&mut shell, ShopMessage::CheckIn);
        assert_eq!(shell.app.shop_state.balance(), Some(5));
        drop(shell);
        assert_eq!(sandbox.open().app.shop_state.balance(), Some(5));
    }

    #[test]
    fn trying_an_item_writes_nothing_and_is_gone_after_reopening() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        let before = AppPrefs::of(&shell.app);
        shop(&mut shell, ShopMessage::Try("conjunto_cerejeira"));
        assert_eq!(shell.app.trying(), Some("conjunto_cerejeira"));
        assert_ne!(shell.app.active_theme().preset, ThemePreset::OlivaOrganico);
        let now = AppPrefs::of(&shell.app);
        assert_eq!(now, before);
        drop(shell);
        let shell = sandbox.open();
        assert_eq!(shell.app.active_theme().preset, ThemePreset::OlivaOrganico);
    }

    #[test]
    fn a_purchase_is_worn_only_when_it_was_being_tried_and_stays_after_reopening() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        grant(&mut shell, 300);
        shop(&mut shell, ShopMessage::AskBuy("tabua_nogueira"));
        shop(&mut shell, ShopMessage::ConfirmBuy);
        assert_eq!(shell.app.loadout.shelf, ShelfWood::Theme);
        shop(&mut shell, ShopMessage::Equip("tabua_nogueira"));
        shop(&mut shell, ShopMessage::Try("tema_lavanda"));
        shop(&mut shell, ShopMessage::AskBuy("tema_lavanda"));
        shop(&mut shell, ShopMessage::ConfirmBuy);
        assert_eq!(shell.app.trying(), None);
        drop(shell);

        let shell = sandbox.open();
        assert_eq!(shell.app.loadout.theme_preset, ThemePreset::Lavanda);
        assert_eq!(shell.app.loadout.shelf, ShelfWood::Walnut);
        assert_eq!(shell.app.shop_state.balance(), Some(20));
    }

    #[test]
    fn a_purchase_without_coins_changes_nothing_and_says_what_is_missing() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        shop(&mut shell, ShopMessage::AskBuy("tema_barro"));
        shop(&mut shell, ShopMessage::ConfirmBuy);
        assert_eq!(
            shell.app.status_banner.as_deref(),
            Some("Faltam 200 moedas.")
        );
        shop(&mut shell, ShopMessage::Equip("tema_barro"));
        assert_eq!(shell.app.loadout.theme_preset, ThemePreset::OlivaOrganico);
    }

    #[test]
    fn a_paid_theme_without_its_purchase_goes_back_to_the_default() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        let choose = SettingsMessage::SelectThemePreset(ThemePreset::Lavanda);
        let _ = shell.update(ShellMessage::App(AppMessage::Settings(choose)));
        drop(shell);
        let shell = sandbox.open();
        assert_eq!(shell.app.loadout.theme_preset, ThemePreset::OlivaOrganico);
    }

    #[test]
    fn hiding_the_shop_closes_the_way_in_and_keeps_the_balance() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        shop(&mut shell, ShopMessage::CheckIn);
        let go = || ShellMessage::App(AppMessage::Navigate(AppRoute::Shop));
        let _ = shell.update(go());
        shop(&mut shell, ShopMessage::SetHidden(true));
        assert_eq!(shell.app.route, AppRoute::Home);
        let _ = shell.update(go());
        assert_eq!(shell.app.route, AppRoute::Home);
        drop(shell);

        let mut shell = sandbox.open();
        assert!(shell.app.shop_state.hidden);
        assert_eq!(shell.app.shop_state.balance(), Some(5));
        let show = SettingsMessage::SetShopHidden(false);
        let _ = shell.update(ShellMessage::App(AppMessage::Settings(show)));
        let _ = shell.update(go());
        assert_eq!(shell.app.route, AppRoute::Shop);
    }

    fn finish_block(shell: &mut DesktopShell) -> String {
        use estudy_ui::features::focus::FocusMessage::{Start, TickSeconds};
        shell.app.update(AppMessage::Focus(Start));
        shell.app.update(AppMessage::Focus(TickSeconds(25 * 60)));
        shell.persist_dirty_changes();
        shell.app.focus_state.notice.clone().unwrap_or_default()
    }

    #[test]
    fn the_focus_notice_tells_what_was_really_credited() {
        let sandbox = Sandbox::new();
        let mut shell = sandbox.open();
        assert_eq!(finish_block(&mut shell), "25 min registrados (+5 moedas).");
        assert_eq!(shell.app.shop_state.balance(), Some(5));

        let other = Sandbox::new();
        let mut hidden = other.open();
        shop(&mut hidden, ShopMessage::SetHidden(true));
        assert_eq!(finish_block(&mut hidden), "25 min registrados.");
    }
}
