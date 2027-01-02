//! Casos de uso do **eStudy** por módulo.
//!
//! É a porta única de quem está fora da interface do computador: o servidor MCP hoje e o app de
//! celular depois. Os serviços devolvem os tipos do domínio, com datas e centavos; cada cliente
//! formata os textos do seu jeito. Só sai o que está gravado, sem dados de exemplo, e repetir um
//! pedido de criação devolve o item que já existe.
//!
//! A feature `agents`, ligada por padrão, traz a ligação com os agentes instalados no computador.
//! O celular compila sem ela.

mod access;
mod achievements;
mod agenda;
mod books;
#[cfg(feature = "agents")]
mod connect;
mod copies;
mod error;
mod export;
mod finance;
mod focus;
mod focus_timer;
mod garden;
mod habits;
mod lock;
mod look;
mod notes;
mod profile;
mod shop;
mod sound;
mod studies;
mod sync;
mod tasks;
mod today;
mod wallet;

pub use access::AgentAccess;
pub use achievements::{Achievements, AchievementsService};
pub use agenda::{AgendaService, NewEvent};
pub use books::BooksService;
#[cfg(feature = "agents")]
pub use connect::{Agent, ConnectError, Link, Places, Server};
pub use copies::CopiesService;
pub use error::AppError;
pub use export::{ExportService, ExportedFile};
pub use finance::{CategorySpending, FinanceService, MonthSummary};
pub use focus::FocusService;
pub use focus_timer::{FinishedBlock, FocusOn, FocusTimer, RunningBlock};
pub use garden::GardenService;
pub use habits::{HabitStatus, HabitWeek, HabitsService, NewHabit};
pub use lock::{MIN_PASSWORD, PasswordLock};
pub use look::Look;
pub use notes::{NewNote, NotesService};
pub use profile::{Profile, open};
pub use shop::{ShopService, Standing, Wardrobe};
pub use sound::SoundService;
pub use studies::{DueReview, StudiesService, StudiesSummary, SubjectProgress, SubjectSummary};
pub use sync::{
    KEY_FILE, KeyStep, Outgoing, RecoveryCode, RemoteFile, SyncIdentity, SyncPace, SyncService,
    write_private,
};
pub use tasks::{NewTask, TaskChange, TasksService};
pub use today::{Today, TodayService};
pub use wallet::{LOCAL_WALLET_SECRET, WalletService};

pub use estudy_storage::{
    AgentAction, AgentOutcome, AppPaths, BackupFile, BackupKind, BookshelfSnapshot, Merged,
    RecordedFocusOutcome, StorageError, StudiesSnapshot, open_existing, open_read_only,
};
pub use rusqlite::Connection;

use estudy_domain::EntityId;
use serde::Serialize;

/// Item gravado, ou o que já existia com o mesmo conteúdo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Saved {
    /// Identificador do item.
    pub id: String,
    /// Título do item.
    pub title: String,
    /// `false` quando o item já existia.
    pub created: bool,
}

impl Saved {
    fn new(id: EntityId, title: &str, created: bool) -> Self {
        Self {
            id: id.to_string(),
            title: title.to_string(),
            created,
        }
    }
}
