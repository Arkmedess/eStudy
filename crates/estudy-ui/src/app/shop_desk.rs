//! A Loja vista do app: o que está em uso, provar sem gravar, equipar e pedir compras.

use std::collections::BTreeSet;

use estudy_domain::{CosmeticSlot, EntityId, Price, WalletBook, can_use, find_item, find_set};
use estudy_ui_kit::{ClockFace, EstudyTheme, Neckwear, PetCoat, ShelfWood, ThemePreset};
use iced::{Element, Size};

use super::settings_desk::wall_art;
use super::{AppMessage, EstudyApp};
use crate::command_palette::{AppRoute, PaletteAction};
use crate::features::home::{HomePrefs, LayoutMessage, Wallpaper};
use crate::features::settings::{SettingsMessage, SettingsTab};
use crate::features::shop::{
    Aisle, Piece, Preview, ShopMessage, ShopProps, ShopTab, WalletRequest, WalletView, key_of,
    piece_of, view_shop, view_trial_bar,
};
use crate::shared::theme_thumb::WallArt;

/// Aparência completa, sem o que é preferência de leitura (modo e letra).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Look {
    preset: ThemePreset,
    wallpaper: Wallpaper,
    clock: Option<ClockFace>,
    shelf: ShelfWood,
    coat: PetCoat,
    neck: Neckwear,
    glasses: bool,
    wreath: bool,
}

impl Look {
    /// O mesmo visual com a peça trocada.
    fn wearing(mut self, piece: Piece) -> Self {
        match piece {
            Piece::Theme(preset) => self.preset = preset,
            Piece::Wall(wall) => self.wallpaper = wallpaper_of(wall),
            Piece::Clock(clock) => self.clock = Some(clock),
            Piece::Pet(coat) => self.coat = coat,
            Piece::Neck(neck) => self.neck = neck,
            Piece::Glasses => self.glasses = true,
            Piece::Wreath => self.wreath = true,
            Piece::Shelf(wood) => self.shelf = wood,
        }
        self
    }

    /// O mesmo visual com o item, ou com todas as peças do conjunto.
    fn with_offer(self, offer: &str) -> Self {
        let single = [offer];
        let keys = find_set(offer).map_or(&single[..], |set| set.items);
        let pieces = keys.iter().filter_map(|key| piece_of(key));
        pieces.fold(self, Self::wearing)
    }

    /// Tira um acessório em uso; o resto fica como está.
    fn without(mut self, piece: Piece) -> Self {
        match piece {
            Piece::Neck(_) => self.neck = Neckwear::Bare,
            Piece::Glasses => self.glasses = false,
            Piece::Wreath => self.wreath = false,
            _ => {}
        }
        self
    }

    /// Itens do catálogo que formam o visual.
    fn worn(self) -> BTreeSet<&'static str> {
        let wall = match self.wallpaper {
            Wallpaper::Theme => None,
            fixed => Some(wall_art(fixed, self.preset)),
        };
        let clock = self.clock.unwrap_or(self.preset.clock());
        let pieces = [
            Some(Piece::Theme(self.preset)),
            Some(Piece::Wall(wall)),
            Some(Piece::Clock(clock)),
            Some(Piece::Pet(self.coat)),
            Some(Piece::Neck(self.neck)),
            self.glasses.then_some(Piece::Glasses),
            self.wreath.then_some(Piece::Wreath),
            Some(Piece::Shelf(self.shelf)),
        ];
        pieces.into_iter().flatten().filter_map(key_of).collect()
    }

    fn dress(self, theme: &mut EstudyTheme) {
        if let Some(clock) = self.clock {
            theme.clock = clock;
        }
        theme.shelf = self.shelf;
        theme.companion.look.coat = self.coat;
        theme.companion.look.neck = self.neck;
        theme.companion.look.glasses = self.glasses;
        theme.companion.look.wreath = self.wreath;
    }
}

/// Visual emprestado: vale na tela inteira e some sem deixar rastro nas preferências.
#[derive(Debug, Clone)]
pub(super) struct Trial {
    pub(super) offer: &'static str,
    pub(super) look: Look,
    pub(super) home: HomePrefs,
}

fn wallpaper_of(wall: Option<WallArt>) -> Wallpaper {
    let fixed = Wallpaper::ALL
        .into_iter()
        .filter(|item| *item != Wallpaper::Theme);
    wall.and_then(|art| {
        let mut fixed = fixed;
        fixed.find(|item| wall_art(*item, ThemePreset::OlivaOrganico) == art)
    })
    .unwrap_or(Wallpaper::Theme)
}

impl EstudyApp {
    /// O visual da pessoa, sem o que ela estiver provando.
    fn own_look(&self) -> Look {
        let pet = self.pet.choice.look;
        Look {
            preset: self.loadout.theme_preset,
            wallpaper: self.home_prefs.wallpaper,
            clock: self.loadout.clock,
            shelf: self.loadout.shelf,
            coat: pet.coat,
            neck: pet.neck,
            glasses: pet.glasses,
            wreath: pet.wreath,
        }
    }

    fn keep_look(&mut self, look: Look) {
        self.loadout.theme_preset = look.preset;
        self.loadout.clock = look.clock;
        self.loadout.shelf = look.shelf;
        let pet = &mut self.pet.choice.look;
        pet.coat = look.coat;
        pet.neck = look.neck;
        pet.glasses = look.glasses;
        pet.wreath = look.wreath;
        self.apply_home_layout(LayoutMessage::SetWallpaper(look.wallpaper));
    }

    /// Tema do visual dado, com a letra, o modo e as animações da pessoa.
    fn theme_for(&self, look: Look) -> EstudyTheme {
        let mut theme = EstudyTheme::resolve_with_scale(
            look.preset,
            self.loadout.theme_mode,
            self.loadout.font_scale,
        );
        theme.companion = self.pet.companion().moving(self.settings_state.animations);
        // O chapéu vem de Conquistas, não da Loja: provar um item não o tira.
        theme.companion.look.head = self.achievements.log.worn;
        look.dress(&mut theme);
        theme
    }

    /// Tema em uso: o da pessoa ou o que ela está provando.
    #[must_use]
    pub fn active_theme(&self) -> EstudyTheme {
        let trying = self.trial.as_ref().map(|trial| trial.look);
        self.theme_for(trying.unwrap_or_else(|| self.own_look()))
    }

    /// Item que a pessoa está provando.
    #[must_use]
    pub fn trying(&self) -> Option<&'static str> {
        self.trial.as_ref().map(|trial| trial.offer)
    }

    pub(super) fn shown_home_prefs(&self) -> &HomePrefs {
        self.trial
            .as_ref()
            .map_or(&self.home_prefs, |trial| &trial.home)
    }

    /// Mexer na aparência de verdade encerra a prova: as duas juntas confundiriam.
    pub(super) fn end_trial_on(&mut self, message: &AppMessage) {
        let changes_look = match message {
            AppMessage::HomeLayout(_) | AppMessage::CycleThemePreset | AppMessage::WindowClose => {
                true
            }
            AppMessage::Settings(message) => !matches!(message, SettingsMessage::SetTab(_)),
            _ => false,
        };
        if changes_look {
            self.trial = None;
        }
    }

    pub(super) fn handle_shop_message(&mut self, message: ShopMessage) {
        let state = &mut self.shop_state;
        match message {
            ShopMessage::SetTab(tab) => state.tab = tab,
            ShopMessage::OpenAisle(aisle) => {
                state.tab = ShopTab::Showcase;
                state.aisle = aisle;
                if aisle == Aisle::Sets && find_set(state.selected).is_none() {
                    state.selected = "conjunto_cerejeira";
                }
            }
            ShopMessage::Select(key) => {
                state.selected = key;
                state.confirming = None;
            }
            ShopMessage::AskBuy(key) => state.confirming = Some(key),
            ShopMessage::CancelBuy => state.confirming = None,
            ShopMessage::ConfirmBuy => {
                self.pending_wallet = state.confirming.take().map(WalletRequest::Buy);
            }
            ShopMessage::CheckIn => self.pending_wallet = Some(WalletRequest::CheckIn),
            ShopMessage::Retry => self.pending_wallet = Some(WalletRequest::Reload),
            ShopMessage::Try(key) => self.try_on(key),
            ShopMessage::StopTrying => {
                self.trial = None;
                self.shop_state.confirming = None;
                self.route = AppRoute::Shop;
                self.focus_state.fullscreen_active = false;
            }
            ShopMessage::Equip(key) => self.equip(key),
            ShopMessage::SetFilter(filter) => {
                state.filter = filter;
                state.page = 0;
            }
            ShopMessage::ShowPage(page) => state.page = page,
            ShopMessage::SetHidden(hidden) => self.set_shop_hidden(hidden),
            ShopMessage::OpenCopies => {
                self.settings_state.tab = SettingsTab::Data;
                self.route = AppRoute::Settings;
            }
        }
    }

    /// Esconder tira a Loja, o saldo e os avisos de moeda; nada é apagado.
    pub(super) fn set_shop_hidden(&mut self, hidden: bool) {
        self.shop_state.hidden = hidden;
        if !hidden {
            return;
        }
        self.trial = None;
        if self.route == AppRoute::Shop {
            self.route = AppRoute::Home;
            self.status_banner =
                Some("Moedas e Loja escondidas. Voltam em Ajustes › Aparência.".to_string());
        }
    }

    fn try_on(&mut self, offer: &'static str) {
        let look = self.own_look().with_offer(offer);
        if look == self.own_look() {
            return;
        }
        let mut home = self.home_prefs.clone();
        home.wallpaper = look.wallpaper;
        self.trial = Some(Trial { offer, look, home });
        self.shop_state.confirming = None;
        self.route = AppRoute::Home;
    }

    /// Passa a usar o item, se ele é da pessoa; no acessório em uso, tira.
    fn equip(&mut self, key: &'static str) {
        let keys = find_set(key).map_or_else(|| vec![key], |set| set.items.to_vec());
        if !keys
            .iter()
            .all(|item| can_use(item, self.shop_state.owned()))
        {
            return;
        }
        let own = self.own_look();
        let look = match piece_of(key) {
            Some(piece) if own.worn().contains(key) => own.without(piece),
            _ => own.with_offer(key),
        };
        self.trial = None;
        self.keep_look(look);
    }

    /// Recebe a carteira lida pelo shell.
    pub fn set_wallet(&mut self, wallet: WalletView) {
        self.shop_state.set_wallet(wallet);
        self.return_unowned();
    }

    /// Recebe a carteira logo depois de uma compra e já veste o que estava sendo provado.
    pub fn bought(&mut self, offer: &'static str, spent: i64, book: WalletBook) {
        self.set_wallet(WalletView::Ready(Box::new(book)));
        let name = crate::features::shop::offer_name(offer);
        if self.trying() == Some(offer) {
            self.equip(offer);
            self.status_banner = Some(format!("{name}: comprado e equipado. −{spent} moedas."));
        } else {
            self.status_banner = Some(format!("{name}: agora é seu. −{spent} moedas."));
        }
    }

    /// Item pago que não consta na carteira volta ao padrão, como depois de restaurar uma cópia
    /// antiga. Com a carteira travada nada muda.
    fn return_unowned(&mut self) {
        let own = self.own_look();
        let owned = |piece| key_of(piece).is_none_or(|key| self.shop_state.may_use(key));
        let keeps_shelf = owned(Piece::Shelf(own.shelf));
        let keeps_coat = owned(Piece::Pet(own.coat));
        let keeps_neck = owned(Piece::Neck(own.neck));
        let keeps_clock = own.clock.is_none_or(|clock| owned(Piece::Clock(clock)));
        let keeps_wall = own.wallpaper == Wallpaper::Theme
            || owned(Piece::Wall(Some(wall_art(own.wallpaper, own.preset))));
        if !owned(Piece::Theme(own.preset)) {
            self.loadout.theme_preset = ThemePreset::OlivaOrganico;
        }
        if !keeps_shelf {
            self.loadout.shelf = ShelfWood::Theme;
        }
        if !keeps_coat {
            self.pet.choice.look.coat = PetCoat::default();
        }
        if !keeps_neck {
            self.pet.choice.look.neck = Neckwear::default();
        }
        if !owned(Piece::Wreath) {
            self.pet.choice.look.wreath = false;
        }
        if !keeps_clock {
            self.loadout.clock = None;
        }
        if !keeps_wall {
            self.apply_home_layout(LayoutMessage::SetWallpaper(Wallpaper::Theme));
        }
    }

    /// Temas que aparecem em Ajustes: os do app e os comprados.
    pub(super) fn usable_themes(&self) -> Vec<ThemePreset> {
        let every = ThemePreset::ALL.into_iter().chain(ThemePreset::PAID);
        let own = self.loadout.theme_preset;
        every
            .filter(|preset| *preset == own || self.is_mine(Piece::Theme(*preset)))
            .collect()
    }

    /// Se a peça veio com o app ou foi comprada.
    fn is_mine(&self, piece: Piece) -> bool {
        key_of(piece).is_none_or(|key| can_use(key, self.shop_state.owned()))
    }

    /// Fundos que dá para escolher fora da Loja.
    pub(super) fn usable_wallpapers(&self) -> Vec<Wallpaper> {
        let mine = |wall: &Wallpaper| {
            let art =
                (*wall != Wallpaper::Theme).then(|| wall_art(*wall, self.loadout.theme_preset));
            *wall == self.home_prefs.wallpaper || self.is_mine(Piece::Wall(art))
        };
        Wallpaper::ALL.into_iter().filter(mine).collect()
    }

    /// Mostradores que dá para escolher fora da Loja.
    pub(super) fn usable_clocks(&self) -> Vec<ClockFace> {
        let mine = |face: &ClockFace| {
            self.loadout.clock == Some(*face) || self.is_mine(Piece::Clock(*face))
        };
        ClockFace::ALL.into_iter().filter(mine).collect()
    }

    /// O que o pet pode usar no pescoço sem passar pela Loja.
    pub(super) fn usable_neckwear(&self) -> Vec<Neckwear> {
        let own = self.pet.choice.look.neck;
        let mine = |neck: &Neckwear| *neck == own || self.is_mine(Piece::Neck(*neck));
        Neckwear::ALL.into_iter().filter(mine).collect()
    }

    /// Se a coroa de vaga-lumes já é da pessoa.
    pub(super) fn has_wreath(&self) -> bool {
        self.pet.choice.look.wreath || self.is_mine(Piece::Wreath)
    }

    /// Pets em Ajustes, com o preço dos que ainda estão na Loja. Com ela escondida, só os da
    /// pessoa.
    pub(super) fn coat_options(&self) -> Vec<(PetCoat, Option<i64>)> {
        let price = |coat| {
            let key = key_of(Piece::Pet(coat))?;
            let missing =
                coat != self.pet.choice.look.coat && !can_use(key, self.shop_state.owned());
            match find_item(key)?.price {
                Price::Coins(coins) if missing => Some(coins),
                _ => None,
            }
        };
        let options = PetCoat::ALL.into_iter().map(|coat| (coat, price(coat)));
        options
            .filter(|(_, price)| price.is_none() || !self.shop_state.hidden)
            .collect()
    }

    /// Abre a Loja no pet escolhido em Ajustes.
    pub(super) fn see_pet_in_shop(&mut self, coat: PetCoat) {
        if let Some(key) = key_of(Piece::Pet(coat)) {
            self.route = AppRoute::Shop;
            self.handle_shop_message(ShopMessage::OpenAisle(Aisle::Slot(CosmeticSlot::Pet)));
            self.handle_shop_message(ShopMessage::Select(key));
        }
    }

    /// As moedas que o bloco rendeu de fato, depois do teto do dia.
    pub fn focus_credited(&mut self, session: EntityId, coins: i64) {
        if !self.shop_state.hidden {
            self.focus_state.credited(session, coins);
        }
    }

    /// Saldo para a barra do topo e se há check-in a fazer.
    pub(super) fn wallet_glance(&self) -> Option<(i64, bool)> {
        if self.shop_state.hidden || self.route == AppRoute::Shop {
            return None;
        }
        let today = self.clock.now().date_naive();
        let balance = self.shop_state.balance()?;
        Some((balance, self.shop_state.can_check_in(today)))
    }

    /// Tira a Loja da busca enquanto ela estiver escondida.
    pub(super) fn sync_shop_command(&mut self) {
        let hidden = self.shop_state.hidden;
        self.palette
            .hide(PaletteAction::Navigate(AppRoute::Shop), hidden);
    }

    pub(super) fn view_shop_route(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> Element<'_, AppMessage> {
        let own = self.own_look();
        let preview = |look: Look| Preview {
            theme: self.theme_for(look),
            wall: wall_art(look.wallpaper, look.preset),
        };
        let props = ShopProps {
            state: &self.shop_state,
            today: self.clock.now().date_naive(),
            worn: own.worn(),
            mine: preview(own),
            tried: preview(own.with_offer(self.shop_state.selected)),
            area: Size::new(content_width, self.window_size.1),
        };
        view_shop(&props, theme).map(AppMessage::Shop)
    }

    pub(super) fn view_trial(&self, theme: EstudyTheme) -> Option<Element<'_, AppMessage>> {
        let offer = self.trying()?;
        let standing = self.shop_state.standing(offer, &self.own_look().worn());
        Some(view_trial_bar(offer, standing, &self.shop_state, theme).map(AppMessage::Shop))
    }
}
