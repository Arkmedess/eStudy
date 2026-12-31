//! O que Ajustes mostra e muda nos outros módulos.

use chrono::{Datelike, Days, Timelike};
use estudy_domain::{
    BookStatus, BusyBlock, DAY_WINDOW_END, DAY_WINDOW_START, DspTrack, FocusPhase, RoutineKind,
    TaskStatus, busy_blocks, fit_block, free_gaps,
};
use estudy_ui_kit::{CategoryColor, EstudyTheme, Icon, ThemePreset};
use iced::{Element, Size};

use super::{AppMessage, EstudyApp};
use crate::command_palette::AppRoute;
use crate::features::bookshelf::BookshelfMessage;
use crate::features::focus::FocusMessage;
use crate::features::home::{HomeBlock, HomeColumn, HomeLoadState, LayoutMessage, Wallpaper};
use crate::features::lock::LockPrompt;
use crate::features::projects::RoutineMessage;
use crate::features::settings::{
    ModeChoice, PlanBlock, PlanDay, Preview, SettingsMessage, SettingsTab, SettingsViewProps,
    Stored, WallOption, view_settings,
};
use crate::features::studies::StudiesMessage;
use crate::shared::theme_thumb::WallArt;
use crate::shared::weekday_full_pt;

/// Antes das 9h o foco não é sugerido.
const FOCUS_FROM: u16 = 9 * 60;
const MAX_CYCLES: u32 = 12;

impl EstudyApp {
    pub(super) fn handle_settings_message(&mut self, message: SettingsMessage) {
        let now = self.clock.now();
        match message {
            SettingsMessage::SetTab(tab) => {
                self.settings_state.tab = tab;
                if tab == SettingsTab::Agents {
                    self.pending_data = Some(crate::DataRequest::FindAgents);
                }
            }
            SettingsMessage::SelectThemePreset(preset) => self.loadout.theme_preset = preset,
            SettingsMessage::SetMode(mode) => {
                self.settings_state.mode = mode;
                self.apply_mode();
            }
            SettingsMessage::SetClock(clock) => self.loadout.clock = clock,
            SettingsMessage::Pet(message) => self.pet.apply(message),
            SettingsMessage::SeeInShop(coat) => self.see_pet_in_shop(coat),
            SettingsMessage::SetFontScale(scale) => self.loadout.font_scale = scale,
            SettingsMessage::SetAnimations(on) => self.settings_state.animations = on,
            SettingsMessage::SetTexture(on) => self.settings_state.texture = on,
            SettingsMessage::SetAgentWrites(on) => self.set_agent_writes(on),
            SettingsMessage::SetVersionCheck(on) => self.settings_state.version.check = on,
            SettingsMessage::SeeVersion => {
                self.navigate(AppRoute::Settings);
                self.settings_state.tab = SettingsTab::Data;
            }
            SettingsMessage::CreatePassword => self.ask_password(LockPrompt::Create),
            SettingsMessage::ChangePassword => self.ask_password(LockPrompt::Change),
            SettingsMessage::RemovePassword => self.ask_password(LockPrompt::Remove),
            SettingsMessage::SetBookCovers(on) => {
                self.settings_state.book_covers = on;
                if on {
                    self.bookshelf_state.search_covers_again();
                }
            }
            SettingsMessage::SetShopHidden(hidden) => self.set_shop_hidden(hidden),
            SettingsMessage::SetStartIn(start) => self.settings_state.start_in = start,
            SettingsMessage::SetDayView(view) => self.settings_state.day_view = view,
            SettingsMessage::PickWallpaper(index) => {
                if let Some(wallpaper) = self.usable_wallpapers().get(index) {
                    self.apply_home_layout(LayoutMessage::SetWallpaper(*wallpaper));
                }
            }
            SettingsMessage::ToggleHomeBlock(index) => {
                if let Some(block) = HomeBlock::ALL.get(index) {
                    self.apply_home_layout(LayoutMessage::ToggleBlock(*block));
                }
            }
            SettingsMessage::MoveHomeColumn(index, step) => {
                if let Some(column) = self.home_prefs.columns.get(index) {
                    self.apply_home_layout(LayoutMessage::MoveColumn(*column, step));
                }
            }
            SettingsMessage::NameChanged(name) => self.rename(name),
            SettingsMessage::CityChanged(city) => {
                self.apply_home_layout(LayoutMessage::CityChanged(city));
            }
            SettingsMessage::SubmitCity => self.apply_home_layout(LayoutMessage::SubmitCity),
            SettingsMessage::SetFocusPreset(preset) => {
                self.settings_state.focus_preset = preset;
                self.focus_state
                    .update(FocusMessage::SelectPreset(preset), now);
            }
            SettingsMessage::SetTrack(track) => self
                .focus_state
                .update(FocusMessage::SelectDspTrack(track), now),
            SettingsMessage::SetVolume(volume) => self
                .focus_state
                .update(FocusMessage::SetVolumePercent(volume), now),
            SettingsMessage::StepCycles(step) => {
                let goal = &mut self.focus_state.daily_cycles_goal;
                *goal = goal
                    .saturating_add_signed(i32::from(step))
                    .clamp(1, MAX_CYCLES);
            }
            SettingsMessage::StepStudyHours(step) => {
                self.studies_state
                    .update(StudiesMessage::AdjustWeeklyGoal(step), now);
            }
            SettingsMessage::StepBooks(step) => self.bookshelf_state.update(
                BookshelfMessage::ShiftAnnualGoal(i16::from(step)),
                now.date_naive(),
            ),
            SettingsMessage::EditRoutine => {
                self.route = AppRoute::Projects;
                self.handle_routine(RoutineMessage::Open(None));
            }
            SettingsMessage::CloudCodeTyped(code) => self.settings_state.cloud.code_draft = code,
            SettingsMessage::SetAutoBackup(every) => self.settings_state.auto_backup = every,
            SettingsMessage::AskRestore(index) => self.settings_state.restoring = Some(index),
            SettingsMessage::CancelRestore => self.settings_state.restoring = None,
            SettingsMessage::ConfirmRestore => {
                self.pending_data = self
                    .settings_state
                    .restoring_copy()
                    .map(|copy| crate::DataRequest::Restore(copy.path.clone()));
                self.settings_state.restoring = None;
            }
            SettingsMessage::Data(request) => self.pending_data = Some(request),
        }
    }

    /// Acerta claro ou escuro pela escolha e pela hora.
    pub fn apply_mode(&mut self) {
        self.loadout.theme_mode = self.settings_state.mode.at(self.clock.now().hour());
    }

    /// `Ctrl+D` é uma escolha direta: sai do automático.
    pub(super) fn toggle_mode(&mut self) {
        self.loadout.theme_mode = self.loadout.theme_mode.toggle();
        self.settings_state.mode = ModeChoice::fixed(self.loadout.theme_mode);
    }

    /// Nome que veio de outro aparelho.
    pub fn set_display_name(&mut self, name: String) {
        self.rename(name);
    }

    /// O campo aceita ficar vazio enquanto se digita; o nome gravado, não.
    fn rename(&mut self, name: String) {
        let clean = name.trim();
        if !clean.is_empty()
            && let HomeLoadState::Ready(data) = &mut self.home_state
        {
            data.profile.display_name = clean.to_string();
        }
        self.display_name_draft = name;
    }

    pub(super) fn view_settings_route(
        &self,
        content_width: f32,
        theme: EstudyTheme,
    ) -> Element<'_, AppMessage> {
        let prefs = &self.home_prefs;
        let props = SettingsViewProps {
            state: &self.settings_state,
            font: self.loadout.font_scale,
            name: &self.display_name_draft,
            city: &prefs.city_draft,
            themes: self.usable_themes(),
            wallpapers: self
                .usable_wallpapers()
                .into_iter()
                .map(|item| WallOption {
                    label: item.label(),
                    active: item == prefs.wallpaper,
                    art: wall_art(item, theme.preset),
                })
                .collect(),
            clocks: self.usable_clocks(),
            neckwear: self.usable_neckwear(),
            wreath: self.has_wreath(),
            blocks: HomeBlock::ALL
                .map(|item| (item.label(), prefs.shows(item)))
                .to_vec(),
            columns: prefs.columns.map(HomeColumn::label),
            clock: self.loadout.clock,
            shop_hidden: self.shop_state.hidden,
            has_password: self.lock.has_password,
            pet: &self.pet,
            coats: self.coat_options(),
            together: self.together_today(),
            track: self.focus_state.dsp_track,
            volume: self.focus_state.volume_percent,
            cycles: self.focus_state.daily_cycles_goal,
            study_hours: self.studies_state.weekly_goal_hours,
            books: self.bookshelf_state.annual_goal_books,
            week: self.focus_week(),
            stored: self.stored_counts(),
            preview: self.settings_preview(),
            area: Size::new(content_width, self.window_size.1),
        };
        view_settings(&props, theme).map(AppMessage::Settings)
    }

    /// O que a pessoa fez hoje, com o pet por perto.
    fn together_today(&self) -> [(String, &'static str); 3] {
        let focus = &self.focus_state;
        let (habits, _) = self
            .habits_state
            .today_progress(self.clock.now().date_naive());
        [
            (focus.completed_cycles_today.to_string(), "blocos de foco"),
            (format!("{} min", focus.today_focused_minutes), "em foco"),
            (habits.to_string(), "hábitos feitos"),
        ]
    }

    /// A semana atual com a meta de foco no primeiro horário em que cabe inteira.
    fn focus_week(&self) -> Vec<PlanDay> {
        let today = self.clock.now().date_naive();
        let monday = today - Days::new(u64::from(today.weekday().num_days_from_monday()));
        let minutes = self.daily_focus_minutes();
        (0..7)
            .map(|offset| {
                let date = monday + Days::new(offset);
                let blocks = busy_blocks(&self.calendar_state.events, date);
                plan_day(weekday_full_pt(date.weekday()), &blocks, minutes)
            })
            .collect()
    }

    /// Blocos da meta diária com as pausas entre eles.
    fn daily_focus_minutes(&self) -> u16 {
        let preset = self.settings_state.focus_preset;
        let cycles = self.focus_state.daily_cycles_goal;
        let total =
            preset.focus_minutes() * cycles + preset.break_minutes() * cycles.saturating_sub(1);
        u16::try_from(total).unwrap_or(u16::MAX)
    }

    fn stored_counts(&self) -> Vec<Stored> {
        let item = |icon, category, label, count| Stored {
            icon,
            category,
            label,
            count,
        };
        vec![
            item(
                Icon::CheckSquare,
                CategoryColor::Terracotta,
                "Tarefas",
                self.projects_state.tasks.len(),
            ),
            item(
                Icon::Calendar,
                CategoryColor::Slate,
                "Compromissos",
                self.calendar_state.events.len(),
            ),
            item(
                Icon::GraduationCap,
                CategoryColor::Ochre,
                "Matérias",
                self.studies_state.subjects.len(),
            ),
            item(
                Icon::Layers,
                CategoryColor::Coral,
                "Cartões",
                self.studies_state.flashcards.len(),
            ),
            item(
                Icon::Pencil,
                CategoryColor::Slate,
                "Anotações",
                self.second_brain_state.notes.len(),
            ),
            item(
                Icon::BookOpen,
                CategoryColor::Lavender,
                "Livros",
                self.bookshelf_state.books.len(),
            ),
            item(
                Icon::Flame,
                CategoryColor::Sage,
                "Hábitos",
                self.habits_state.habits.len(),
            ),
        ]
    }

    fn settings_preview(&self) -> Preview {
        let tasks = &self.projects_state.tasks;
        let done = |task: &&estudy_domain::Task| task.status == TaskStatus::Done;
        let open = tasks.iter().filter(|task| !done(task)).take(2);
        let picked = tasks.iter().filter(done).take(1).chain(open);
        let name = match &self.home_state {
            HomeLoadState::Ready(data) => data.profile.display_name.as_str(),
            _ => "Estudante",
        };
        let reading = |book: &&estudy_domain::Book| book.status == BookStatus::Reading;
        Preview {
            greeting: format!("{}, {name}", self.greeting()),
            tasks: picked
                .map(|task| (task.title.clone(), task.status == TaskStatus::Done))
                .collect(),
            book: self.bookshelf_state.books.iter().find(reading).map(|book| {
                (
                    book.title.clone(),
                    format!("{} de {}", book.current_units, book.total_units),
                    book.progress_pct(),
                )
            }),
        }
    }

    /// Preferências lidas do banco: som, volume e duração do foco.
    pub fn apply_focus_defaults(&mut self, track: DspTrack, volume: u8) {
        self.focus_state.dsp_track = track;
        self.focus_state.volume_percent = volume.min(100);
        if self.focus_state.timer.phase == FocusPhase::Idle {
            let preset = self.settings_state.focus_preset;
            self.focus_state
                .update(FocusMessage::SelectPreset(preset), self.clock.now());
        }
    }
}

/// Desenho do fundo no tema dado.
pub(super) const fn wall_art(wallpaper: Wallpaper, preset: ThemePreset) -> WallArt {
    match (wallpaper.scene(preset), wallpaper) {
        (Some(scene), _) => WallArt::Scene(scene),
        (None, Wallpaper::Paper) => WallArt::Paper,
        (None, Wallpaper::Plain) => WallArt::Plain,
        (None, _) => WallArt::Hills,
    }
}

const fn plan_color(kind: Option<RoutineKind>) -> CategoryColor {
    match kind {
        Some(RoutineKind::College) => CategoryColor::Lavender,
        Some(RoutineKind::Work) => CategoryColor::Slate,
        Some(RoutineKind::Study) => CategoryColor::Ochre,
        Some(RoutineKind::Exercise) => CategoryColor::Terracotta,
        None => CategoryColor::Coral,
    }
}

fn plan_day(name: &'static str, busy: &[BusyBlock], focus_minutes: u16) -> PlanDay {
    let focus = fit_block(busy, FOCUS_FROM, focus_minutes);
    let mut items: Vec<PlanBlock> = busy
        .iter()
        .filter(|block| !block.open)
        .map(|block| PlanBlock {
            label: block.title.clone(),
            start: block.start,
            end: block.end,
            category: plan_color(block.kind),
        })
        .collect();
    items.extend(focus.map(|(start, end)| PlanBlock {
        label: "Foco".to_string(),
        start,
        end,
        category: CategoryColor::Sage,
    }));
    items.sort_by_key(|item| item.start);
    let gaps: u16 = free_gaps(busy, DAY_WINDOW_START, DAY_WINDOW_END)
        .iter()
        .map(|(start, end)| end - start)
        .sum();
    // Compromissos que se cruzam dividem a faixa: o segundo começa onde o primeiro acaba.
    let mut cursor = DAY_WINDOW_START;
    let mut blocks = Vec::new();
    for mut item in items {
        item.start = item.start.max(cursor);
        item.end = item.end.min(DAY_WINDOW_END);
        if item.end > item.start {
            cursor = item.end;
            blocks.push(item);
        }
    }
    PlanDay {
        name,
        blocks,
        free: gaps - focus.map_or(0, |(start, end)| end - start),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_shows_routine_and_focus_without_overlap() {
        let busy = |title: &str, start: u16, end: u16| BusyBlock {
            title: title.to_string(),
            start: start * 60,
            end: end * 60,
            kind: None,
            open: false,
        };
        let day = plan_day(
            "Segunda",
            &[busy("Aula", 6, 12), busy("Reunião", 11, 14)],
            120,
        );
        let spans: Vec<(u16, u16)> = day.blocks.iter().map(|b| (b.start, b.end)).collect();
        assert_eq!(spans, [(420, 720), (720, 840), (840, 960)]);
        assert_eq!(day.blocks[2].label, "Foco");
        assert_eq!(day.free, 7 * 60);
    }

    #[test]
    fn focus_is_left_out_when_the_day_has_no_room() {
        let full = BusyBlock {
            title: "Plantão".to_string(),
            start: 7 * 60,
            end: 23 * 60,
            kind: None,
            open: false,
        };
        let day = plan_day("Sábado", &[full], 60);
        assert_eq!((day.blocks.len(), day.free), (1, 0));
    }
}
