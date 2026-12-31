//! Escolhas da pessoa: gravadas no banco quando mudam, lidas ao abrir.
//!
//! Tudo mora no banco para que uma cópia leve o app inteiro.

use chrono::{DateTime, Utc};
use estudy_domain::{AchievementLog, DspTrack, EntityId, PomodoroPreset, Species};
use estudy_storage::{AppPaths, SqlitePreferencesRepository as Prefs, StorageError};
use estudy_ui::{
    AppRoute, AutoBackup, DayView, EstudyApp, HomeLoadState, HomePrefs, ModeChoice, PetPrefs,
    Rituals, StartIn,
};
use estudy_ui_kit::{ClockFace, FontScale, ShelfWood, ThemePreset};
use rusqlite::Connection;

const THEME: &str = "appearance.theme";
const MODE: &str = "appearance.mode";
const FONT: &str = "appearance.font_scale";
const CLOCK: &str = "appearance.clock";
const SHELF: &str = "appearance.shelf";
const SHOP_HIDDEN: &str = "shop.hidden";
const MONEY_HIDDEN: &str = estudy_storage::MONEY_HIDDEN;
const PET: &str = "pet";
const ANIMATIONS: &str = "appearance.animations";
const TEXTURE: &str = "appearance.texture";
const BOOK_COVERS: &str = "books.fetch_covers";
const START_IN: &str = "start.in";
const DAY_VIEW: &str = "home.day_view";
const LAST_ROUTE: &str = "start.last_route";
const HOME: &str = "home.layout";
const FOCUS_PRESET: &str = "focus.preset";
const FOCUS_CYCLES: &str = "focus.daily_cycles";
const FOCUS_TRACK: &str = "focus.track";
const FOCUS_VOLUME: &str = "focus.volume";
const FOCUS_CONTINUE: &str = "focus.continue";
const FOCUS_SEED: &str = "focus.seed";
const STUDY_HOURS: &str = "studies.weekly_hours";
const AGENT_MAY_WRITE: &str = estudy_storage::AGENT_WRITES;
const VERSION_CHECK: &str = "updates.check";
const RITUALS: &str = "rituals";
const ACHIEVEMENTS: &str = "achievements";
const AUTO_BACKUP: &str = "backup.every";

const THEMES: [(ThemePreset, &str); 10] = [
    (ThemePreset::OlivaOrganico, "oliva"),
    (ThemePreset::EstudyMenta, "menta"),
    (ThemePreset::CyberMinimalist, "cyber"),
    (ThemePreset::SolarAmber, "amber"),
    (ThemePreset::VelvetSakura, "sakura"),
    (ThemePreset::Lavanda, "lavanda"),
    (ThemePreset::Barro, "barro"),
    (ThemePreset::Aquario, "aquario"),
    (ThemePreset::Navegacao, "navegacao"),
    (ThemePreset::Fliperama, "fliperama"),
];
const MODES: [(ModeChoice, &str); 3] = [
    (ModeChoice::Light, "light"),
    (ModeChoice::Dark, "dark"),
    (ModeChoice::Auto, "auto"),
];
const FONTS: [(FontScale, &str); 4] = [
    (FontScale::Compact, "compact"),
    (FontScale::Comfortable, "comfortable"),
    (FontScale::Large, "large"),
    (FontScale::ExtraLarge, "extra-large"),
];
const CLOCKS: [(Option<ClockFace>, &str); 18] = [
    (None, "theme"),
    (Some(ClockFace::Marks), "marks"),
    (Some(ClockFace::Ring), "ring"),
    (Some(ClockFace::Orbit), "orbit"),
    (Some(ClockFace::Kitchen), "kitchen"),
    (Some(ClockFace::Flower), "flower"),
    (Some(ClockFace::Leaves), "leaves"),
    (Some(ClockFace::Snowflake), "snowflake"),
    (Some(ClockFace::Candles), "candles"),
    (Some(ClockFace::Vinyl), "vinyl"),
    (Some(ClockFace::Moons), "moons"),
    (Some(ClockFace::Train), "train"),
    (Some(ClockFace::Koi), "koi"),
    (Some(ClockFace::Hourglass), "hourglass"),
    (Some(ClockFace::Eclipse), "eclipse"),
    (Some(ClockFace::Bubbles), "bubbles"),
    (Some(ClockFace::Compass), "compass"),
    (Some(ClockFace::Coin), "coin"),
];
const SHELVES: [(ShelfWood, &str); 9] = [
    (ShelfWood::Theme, "theme"),
    (ShelfWood::Sand, "sand"),
    (ShelfWood::Rose, "rose"),
    (ShelfWood::Indigo, "indigo"),
    (ShelfWood::Walnut, "walnut"),
    (ShelfWood::Moss, "moss"),
    (ShelfWood::Ebony, "ebony"),
    (ShelfWood::Coral, "coral"),
    (ShelfWood::Neon, "neon"),
];
const SWITCH: [(bool, &str); 2] = [(true, "on"), (false, "off")];
const STARTS: [(StartIn, &str); 2] = [(StartIn::Home, "home"), (StartIn::LastScreen, "last")];
const DAY_VIEWS: [(DayView, &str); 3] = [
    (DayView::Now, "now"),
    (DayView::NextEvent, "next"),
    (DayView::Start, "start"),
];
const ROUTES: [(AppRoute, &str); 10] = [
    (AppRoute::Home, "home"),
    (AppRoute::Projects, "projects"),
    (AppRoute::Habits, "habits"),
    (AppRoute::Finance, "finance"),
    (AppRoute::Studies, "studies"),
    (AppRoute::Bookshelf, "bookshelf"),
    (AppRoute::GardenAndPets, "garden"),
    (AppRoute::Achievements, "achievements"),
    (AppRoute::Shop, "shop"),
    (AppRoute::Settings, "settings"),
];
const PRESETS: [(PomodoroPreset, &str); 3] = [
    (PomodoroPreset::Classic25_5, "25/5"),
    (PomodoroPreset::Deep50_10, "50/10"),
    (PomodoroPreset::Sprint15_3, "15/3"),
];
const BACKUPS: [(AutoBackup, &str); 3] = [
    (AutoBackup::Never, "never"),
    (AutoBackup::Daily, "daily"),
    (AutoBackup::Weekly, "weekly"),
];

fn id_of<T: PartialEq>(table: &[(T, &'static str)], value: &T) -> Option<String> {
    let found = table.iter().find(|(item, _)| item == value);
    found.map(|(_, id)| (*id).to_string())
}

fn from_id<T: Copy>(table: &[(T, &'static str)], id: &str) -> Option<T> {
    table
        .iter()
        .find(|(_, known)| *known == id)
        .map(|(item, _)| *item)
}

fn pick<T: Copy>(raw: Option<String>, table: &[(T, &'static str)], slot: &mut T) {
    if let Some(value) = raw.and_then(|raw| from_id(table, &raw)) {
        *slot = value;
    }
}

/// Retrato das escolhas, no formato em que são gravadas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPrefs {
    values: Vec<(&'static str, Option<String>)>,
    name: Option<String>,
}

impl AppPrefs {
    /// Escolhas atuais do app.
    pub fn of(app: &EstudyApp) -> Self {
        let settings = &app.settings_state;
        let focus = &app.focus_state;
        Self {
            values: vec![
                (THEME, id_of(&THEMES, &app.loadout.theme_preset)),
                (MODE, id_of(&MODES, &settings.mode)),
                (FONT, id_of(&FONTS, &app.loadout.font_scale)),
                (CLOCK, id_of(&CLOCKS, &app.loadout.clock)),
                (SHELF, id_of(&SHELVES, &app.loadout.shelf)),
                (SHOP_HIDDEN, id_of(&SWITCH, &app.shop_state.hidden)),
                (MONEY_HIDDEN, id_of(&SWITCH, &app.finance_state.hidden)),
                (PET, Some(app.pet.to_text())),
                (ANIMATIONS, id_of(&SWITCH, &settings.animations)),
                (TEXTURE, id_of(&SWITCH, &settings.texture)),
                (BOOK_COVERS, id_of(&SWITCH, &settings.book_covers)),
                (AGENT_MAY_WRITE, id_of(&SWITCH, &settings.agents.may_write)),
                (VERSION_CHECK, id_of(&SWITCH, &settings.version.check)),
                (START_IN, id_of(&STARTS, &settings.start_in)),
                (DAY_VIEW, id_of(&DAY_VIEWS, &settings.day_view)),
                (LAST_ROUTE, id_of(&ROUTES, &app.route)),
                (HOME, Some(app.home_prefs.to_text())),
                (FOCUS_PRESET, id_of(&PRESETS, &settings.focus_preset)),
                (FOCUS_CYCLES, Some(focus.daily_cycles_goal.to_string())),
                (FOCUS_TRACK, Some(focus.dsp_track.as_str().to_string())),
                (FOCUS_VOLUME, Some(focus.volume_percent.to_string())),
                (FOCUS_CONTINUE, id_of(&SWITCH, &focus.auto_continue)),
                (FOCUS_SEED, Some(focus.seed.key().to_string())),
                (
                    STUDY_HOURS,
                    Some(app.studies_state.weekly_goal_hours.to_string()),
                ),
                (RITUALS, Some(app.rituals.to_text())),
                (ACHIEVEMENTS, Some(app.achievements.log.to_text())),
                (AUTO_BACKUP, id_of(&BACKUPS, &settings.auto_backup)),
            ],
            name: match &app.home_state {
                HomeLoadState::Ready(data) => Some(data.profile.display_name.clone()),
                _ => None,
            },
        }
    }
}

/// Texto que as versões até a 0.8.2 gravavam ao lado do banco.
fn legacy_file(paths: &AppPaths, name: &str) -> Option<String> {
    std::fs::read_to_string(paths.db_path().with_file_name(name)).ok()
}

/// Aplica ao app o que está gravado; valor ausente ou desconhecido mantém o padrão.
pub fn load(conn: &Connection, paths: &AppPaths, app: &mut EstudyApp) {
    let read = |key| Prefs::get(conn, key).ok().flatten();
    pick(read(THEME), &THEMES, &mut app.loadout.theme_preset);
    pick(read(FONT), &FONTS, &mut app.loadout.font_scale);
    pick(read(CLOCK), &CLOCKS, &mut app.loadout.clock);
    pick(read(SHELF), &SHELVES, &mut app.loadout.shelf);
    pick(read(SHOP_HIDDEN), &SWITCH, &mut app.shop_state.hidden);
    pick(read(MONEY_HIDDEN), &SWITCH, &mut app.finance_state.hidden);
    if let Some(text) = read(PET) {
        app.pet = PetPrefs::from_text(&text);
    }
    if let Some(text) = read(RITUALS) {
        app.rituals = Rituals::from_text(&text);
    }
    if let Some(text) = read(ACHIEVEMENTS) {
        app.achievements.log = AchievementLog::from_text(&text);
    }
    let settings = &mut app.settings_state;
    pick(read(MODE), &MODES, &mut settings.mode);
    pick(read(ANIMATIONS), &SWITCH, &mut settings.animations);
    pick(read(TEXTURE), &SWITCH, &mut settings.texture);
    pick(read(BOOK_COVERS), &SWITCH, &mut settings.book_covers);
    pick(
        read(AGENT_MAY_WRITE),
        &SWITCH,
        &mut settings.agents.may_write,
    );
    pick(read(VERSION_CHECK), &SWITCH, &mut settings.version.check);
    pick(read(START_IN), &STARTS, &mut settings.start_in);
    pick(read(DAY_VIEW), &DAY_VIEWS, &mut settings.day_view);
    pick(read(FOCUS_PRESET), &PRESETS, &mut settings.focus_preset);
    pick(read(AUTO_BACKUP), &BACKUPS, &mut settings.auto_backup);
    if settings.start_in == StartIn::LastScreen {
        pick(read(LAST_ROUTE), &ROUTES, &mut app.route);
    }
    app.apply_mode();

    if let Some(text) = read(HOME).or_else(|| legacy_file(paths, "home_prefs.txt")) {
        app.home_prefs = HomePrefs::from_text(&text);
        app.home_prefs.city_draft.clone_from(&app.home_prefs.city);
    }
    let hours = read(STUDY_HOURS).or_else(|| legacy_file(paths, "weekly_study_goal.txt"));
    if let Some(hours) = hours.and_then(|raw| raw.trim().parse().ok()) {
        app.studies_state.weekly_goal_hours = hours;
    }
    if let Some(cycles) = read(FOCUS_CYCLES).and_then(|raw| raw.parse().ok()) {
        app.focus_state.daily_cycles_goal = cycles;
    }
    pick(
        read(FOCUS_CONTINUE),
        &SWITCH,
        &mut app.focus_state.auto_continue,
    );
    if let Some(seed) = read(FOCUS_SEED).and_then(|key| Species::from_key(&key)) {
        app.focus_state.seed = seed;
    }
    let track = read(FOCUS_TRACK)
        .and_then(|raw| DspTrack::parse(&raw).ok())
        .unwrap_or(app.focus_state.dsp_track);
    let volume = read(FOCUS_VOLUME)
        .and_then(|raw| raw.parse().ok())
        .unwrap_or(app.focus_state.volume_percent);
    app.apply_focus_defaults(track, volume);
}

/// Grava de uma vez o que mudou desde `saved`.
pub fn save(
    conn: &Connection,
    profile_id: EntityId,
    saved: &AppPrefs,
    current: &AppPrefs,
    now: DateTime<Utc>,
) -> Result<(), StorageError> {
    let tx = conn.unchecked_transaction()?;
    for (new, old) in current.values.iter().zip(&saved.values) {
        if let (key, Some(value)) = new
            && new != old
        {
            Prefs::set(&tx, key, value, now)?;
        }
    }
    if let Some(name) = &current.name
        && saved.name != current.name
    {
        Prefs::rename_profile(&tx, profile_id, name, now)?;
    }
    Ok(tx.commit()?)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::DesktopShell;
    use estudy_domain::{ClockPort as _, Headwear, Medal, Prize, SystemClock};
    use estudy_ui::features::focus::FocusMessage;
    use estudy_ui::{AppMessage, PetMessage, RitualMessage, SettingsMessage};
    use estudy_ui_kit::PetCoat;

    fn sandbox() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("estudy_prefs_{}", EntityId::new_v7()))
    }

    fn reopen(dir: &std::path::Path) -> DesktopShell {
        DesktopShell::boot_from(Some(dir), None)
    }

    fn send(shell: &mut DesktopShell, message: SettingsMessage) {
        let _ = shell.update(crate::ShellMessage::App(AppMessage::Settings(message)));
    }

    #[test]
    fn choices_survive_closing_the_app() {
        let dir = sandbox();
        let mut shell = reopen(&dir);
        for message in [
            SettingsMessage::SelectThemePreset(ThemePreset::SolarAmber),
            SettingsMessage::SetMode(ModeChoice::Dark),
            SettingsMessage::SetFontScale(FontScale::Large),
            SettingsMessage::SetClock(Some(ClockFace::Kitchen)),
            SettingsMessage::Pet(PetMessage::Rename("Pipoca".to_string())),
            SettingsMessage::Pet(PetMessage::SetCoat(PetCoat::Gray)),
            SettingsMessage::SetAnimations(false),
            SettingsMessage::SetTexture(false),
            SettingsMessage::SetBookCovers(false),
            SettingsMessage::SetAgentWrites(true),
            SettingsMessage::SetVersionCheck(false),
            SettingsMessage::SetShopHidden(true),
            SettingsMessage::SetStartIn(StartIn::LastScreen),
            SettingsMessage::SetDayView(DayView::NextEvent),
            SettingsMessage::PickWallpaper(1),
            SettingsMessage::ToggleHomeBlock(3),
            SettingsMessage::NameChanged("Bia".to_string()),
            SettingsMessage::SetFocusPreset(PomodoroPreset::Deep50_10),
            SettingsMessage::SetTrack(DspTrack::Wind),
            SettingsMessage::SetVolume(35),
            SettingsMessage::StepCycles(2),
            SettingsMessage::StepStudyHours(3),
            SettingsMessage::SetAutoBackup(AutoBackup::Weekly),
        ] {
            send(&mut shell, message);
        }
        for message in [
            FocusMessage::SetAutoContinue(true),
            FocusMessage::ChooseSeed(Species::Cactus),
        ] {
            let _ = shell.update(crate::ShellMessage::App(AppMessage::Focus(message)));
        }
        let _ = shell.update(crate::ShellMessage::App(AppMessage::Ritual(
            RitualMessage::SetReview(false),
        )));
        let log = &mut shell.app.achievements.log;
        log.earned
            .insert(Medal::TenBlocks, SystemClock.now().date_naive());
        log.toggle(Prize::Pet(Headwear::Flower));
        let _ = shell.update(crate::ShellMessage::App(AppMessage::Navigate(
            AppRoute::Habits,
        )));
        let chosen = AppPrefs::of(&shell.app);
        drop(shell);

        let shell = reopen(&dir);
        assert_eq!(AppPrefs::of(&shell.app), chosen);
        assert!(shell.app.settings_state.agents.may_write);
        assert!(!shell.app.settings_state.version.check);
        assert!(shell.app.focus_state.auto_continue);
        assert!(!shell.app.rituals.review_on);
        assert!(shell.app.achievements.has(Medal::TenBlocks));
        assert_eq!(shell.app.achievements.log.worn, Some(Headwear::Flower));
        assert_eq!(shell.app.focus_state.seed, Species::Cactus);
        assert_eq!(chosen.name.as_deref(), Some("Bia"));
        assert_eq!(shell.app.display_name_draft, "Bia");
        assert_eq!(shell.app.route, AppRoute::Habits);
        assert_eq!(
            shell.app.focus_state.timer.preset,
            PomodoroPreset::Deep50_10
        );
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn files_from_older_versions_are_still_read() {
        let dir = sandbox();
        drop(reopen(&dir));
        let paths = AppPaths::resolve(Some(&dir)).unwrap();
        let layout = HomePrefs {
            city: "Recife".to_string(),
            ..HomePrefs::default()
        };
        let write = |name: &str, text: &str| {
            std::fs::write(paths.db_path().with_file_name(name), text).unwrap();
        };
        write("home_prefs.txt", &layout.to_text());
        write("weekly_study_goal.txt", "17");

        let shell = reopen(&dir);
        assert_eq!(shell.app.home_prefs.city, "Recife");
        assert_eq!(shell.app.studies_state.weekly_goal_hours, 17);
        drop(shell);
        let _ = std::fs::remove_dir_all(dir);
    }
}
