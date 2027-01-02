//! Núcleo de domínio puro do **eStudy**.
//!
//! Este crate não possui dependências de I/O, banco de dados ou interface gráfica.
//! Concentra identificadores ordenáveis (`EntityId`), abstração de relógio (`ClockPort`),
//! barramento de eventos (`EventBusPort`) e a cadeia criptográfica do razão da carteira.

pub mod achievements;
pub mod bookshelf;
pub mod calendar;
pub mod checkin;
pub mod clock;
pub mod cosmetics;
pub mod covers;
pub mod error;
pub mod events;
pub mod finance;
pub mod focus;
pub mod garden;
pub mod habits;
pub mod ids;
pub mod note_text;
pub mod projects;
pub mod quick_entry;
pub mod rarity;
pub mod reading;
pub mod routine;
pub mod second_brain;
pub mod studies;
pub mod study_entry;
pub mod study_stats;
pub mod study_topics;
pub mod wallet;

pub use achievements::{
    AchievementLog, DAYS_PER_SHIELD, DayStreak, Headwear, MAX_SHIELDS, Medal, MedalArea, Ornament,
    Prize,
};
pub use bookshelf::{
    Book, BookFormat, BookQuote, BookStatus, Bookshelf, ProgressUnit, ReadingLog, pick_tbr_book,
};
pub use calendar::{
    CalendarEvent, CalendarOccurrence, CalendarViewMode, RecurrenceRule, TimelineSlot,
    TodayTimeline, build_today_timeline, expand_calendar_items, format_free_window_label,
};
pub use checkin::{
    CHECKIN_COINS, CheckinCredit, CheckinStatus, MONTH_BONUSES, checkin_credits, checkin_days,
    checkin_status, checkins_in_month, coins_left_on, month_bonus_paid,
};
pub use clock::{ClockPort, FixedClock, SystemClock};
pub use cosmetics::{
    Achievement, Availability, CATALOG, CosmeticSlot, Price, PurchaseLine, SET_DISCOUNT_PCT, SETS,
    ShopItem, ShopSet, can_use, charm, find_item, find_set, purchase_lines, purchased_items,
};
pub use covers::{CoverCandidate, CoverQuery, CoverRef, DRAWN_COVER, best_cover};
pub use error::DomainError;
pub use events::{DomainEvent, EventBusPort, InMemoryEventBus};
pub use finance::{
    AccountKind, DueKind, Installments, MAX_CLOSES_BEFORE, MAX_PARTS, MoneyAccount, MoneyBook,
    MoneyCategory, MoneyChange, MoneyDue, MoneyEntry, MoneyGoal, MoneyLine, MoneyMonth, MoneyPlace,
    MoneyPlan, MoneyTheme, PlanPart, format_cents, month_end, month_start, monthly_to_save,
    months_to_save, parse_cents, parse_money_day, parse_money_line, share_cents, split_in_parts,
};
pub use focus::{
    DspTrack, FocusDetails, FocusModality, FocusPhase, FocusSessionDraft,
    MINIMUM_REWARDABLE_FOCUS_MINUTES, PomodoroPreset, PomodoroTimer, ValidatedFocusSession,
    calculate_focus_coins,
};
pub use garden::{
    GardenBlock, GardenStats, PlantKind, Progress, SEEDLING_MINUTES, Species, Stage,
    species_before_garden, split_nursery,
};
pub use habits::{Habit, HabitActivity, HabitEntry, Streak, days_in_month, parse_habit_entry};
pub use ids::EntityId;
pub use note_text::{
    Citation, LineKind, NoteLine, NoteSpan, SpanStyle, citations, dated_tasks, line_mark,
    link_suggestions, note_lines, note_spans, open_link, plain_text, toggle_note_task,
};
pub use projects::{
    EisenhowerQuadrant, MAX_FOCUS_PINNED_TASKS, MAX_TASK_CHECKLIST_ITEMS, Project,
    ProjectFramework, ProjectStatus, Task, TaskChecklistItem, TaskPriority, TaskProjectLink,
    TaskStatus, TaskTurn, classify_task_turn, validate_focus_pin_budget,
};
pub use quick_entry::{QuickEntry, normalize, parse_quick_entry};
pub use rarity::Rarity;
pub use reading::{
    READING_MOODS, ReadingEntry, ReadingSpan, days_left, join_reading_comment, pace_per_day,
    pages_by_day, pages_on, parse_reading_entry, reading_pace, reading_plan, reading_streaks,
    split_reading_comment,
};
pub use routine::{
    BusyBlock, DAY_WINDOW_END, DAY_WINDOW_START, RoutineBlock, RoutineChange, RoutineKind,
    busy_blocks, fit_block, free_gaps, monday_of, routine_blocks, routine_day, week_in_review,
};
pub use second_brain::{KnowledgeNote, NoteKind};
pub use studies::{
    ErrorNote, FIXED_REVIEW_INTERVALS, Flashcard, RecallRating, ReviewAlgorithm, SpacedReview,
    StudyModality, StudySessionRecord, StudySubject, advance_subject_turn, current_cycle_subject,
    daily_study_minutes_series, minutes_per_subject, overall_question_accuracy,
    record_cycle_minutes, week_study_minutes,
};
pub use study_entry::{StudyEntry, parse_study_entry, parse_study_tag};
pub use study_stats::{
    ERROR_CAUSES, due_forecast, join_error_cause, split_error_cause, study_streak,
};
pub use study_topics::{
    REDO_PREFIX, StudyTopic, SyllabusEntry, memory_level, parse_syllabus, same_topic, syllabus,
    topic_score,
};
pub use wallet::{
    DAILY_COIN_CAP, GENESIS_PREV_HASH, LedgerEntryType, SignedWalletEntry, WalletBook, WalletChain,
    WalletCheckpoint, WalletEntryDraft, coins_earned_on,
};
