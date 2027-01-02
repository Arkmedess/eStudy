//! Quem usa o app: nome, pet, moedas e o que já foi alcançado.

use estudy_app::{AchievementsService, GardenService, Look, ShopService, WalletService};
use estudy_art::{PetPlace, PetPrefs};
use estudy_domain::{GardenStats, Medal};

use super::{Core, Failure, count, wall};

/// O cartão da pessoa em Mais e o topo do Perfil.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileView {
    /// Nome da pessoa.
    pub name: String,
    /// Nome do pet; vazio quando a pessoa o escondeu.
    pub pet: String,
    /// Saldo; vazio com a Loja escondida ou a carteira travada.
    pub coins: Option<i64>,
    /// Dias seguidos agora.
    pub streak: u32,
    /// Medalhas ganhas.
    pub medals: u32,
    /// Medalhas que existem.
    pub medals_total: u32,
    /// Minutos em foco desde o começo.
    pub minutes: u32,
    /// Plantas desde o começo.
    pub plants: u32,
}

impl Core {
    /// O resumo da pessoa.
    pub fn profile(&self, now: i64) -> Result<ProfileView, Failure> {
        let now = wall(now)?;
        let (conn, profile) = &*self.lock();
        let prefs = PetPrefs::from_text(&Look::load(conn)?.pet);
        let home = prefs.companion().at(PetPlace::Home).is_some();
        let wallet = WalletService::book(conn, &profile.id)?;
        let shown = !wallet.locked && !ShopService::hidden(conn)?;
        let (seen, _) = AchievementsService::review(conn, now)?;
        let stats = GardenStats::of(&GardenService::blocks(conn)?, now.date_naive());
        Ok(ProfileView {
            name: profile.name.clone(),
            pet: prefs.display_name().repeat(usize::from(home)),
            coins: shown.then_some(wallet.balance),
            streak: seen.streak.current,
            medals: count(seen.log.earned.len()),
            medals_total: count(Medal::ALL.len()),
            minutes: stats.minutes,
            plants: count(stats.finished + stats.interrupted),
        })
    }

    /// Troca o nome da pessoa, aqui e no computador.
    pub fn rename(&self, name: String, now: i64) -> Result<(), Failure> {
        let (conn, profile) = &mut *self.lock();
        Ok(profile.rename(conn, &name, wall(now)?)?)
    }
}
