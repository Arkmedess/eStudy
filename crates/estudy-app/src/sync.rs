//! Cópia na nuvem e sincronização, sem saber por onde os arquivos viajam.
//!
//! Cada aparelho grava um arquivo só seu, trancado com a chave da conta, e lê os dos outros. A
//! chave mora em outro arquivo da mesma pasta: entrar na conta basta para um aparelho novo.
//! Quem chama lista, baixa e envia; aqui se decide o que baixar, o que muda no banco e se
//! há algo novo para enviar. Sem internet, o banco do aparelho continua completo.

use std::collections::BTreeMap;
use std::fmt;
use std::io::Write as _;
use std::path::Path;
use std::time::Duration;

use argon2::password_hash::rand_core::{OsRng, RngCore as _};
use chacha20poly1305::aead::{Aead as _, KeyInit as _};
use chacha20poly1305::{Key, XChaCha20Poly1305, XNonce};
use chrono::{DateTime, Utc};
use estudy_domain::EntityId;
use estudy_storage::{
    Here, Merged, Snapshot, SqlitePreferencesRepository as Prefs, StorageError, SyncStore,
};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

use crate::error::AppError;
use crate::wallet::LOCAL_WALLET_SECRET;

/// Primeiros bytes do arquivo, com a versão do formato.
const MAGIC: &[u8; 5] = b"ESYN1";
const NONCE: usize = 24;
/// Limite do conteúdo aberto, contra um arquivo estragado que não acaba.
const MAX_OPEN: usize = 256 * 1024 * 1024;
/// Base 32 de Crockford: sem I, L, O e U, que se confundem.
const LETTERS: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LENGTH: usize = 24;

/// Arquivo da pasta com a chave que abre os dos aparelhos.
pub const KEY_FILE: &str = "chave-da-conta.json";

const DEVICE_PREFIX: &str = "estudy-";
const DEVICE_SUFFIX: &str = ".bin";

const SEEN: &str = "sync.seen";
const SENT: &str = "sync.sent";

/// Chave que abre os dados em qualquer aparelho. Fica na pasta do eStudy, na conta da pessoa.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecoveryCode(String);

impl RecoveryCode {
    /// Sorteia uma chave nova, com 120 bits.
    #[must_use]
    pub fn generate() -> Self {
        let mut raw = [0u8; CODE_LENGTH];
        OsRng.fill_bytes(&mut raw);
        Self(
            raw.iter()
                .map(|byte| char::from(LETTERS[usize::from(byte % 32)]))
                .collect(),
        )
    }

    /// Lê a chave digitada, com ou sem traços, em maiúsculas ou minúsculas.
    pub fn parse(text: &str) -> Result<Self, AppError> {
        let code: String = text
            .chars()
            .filter(|c| !c.is_whitespace() && *c != '-')
            .map(|c| match c.to_ascii_uppercase() {
                'O' => '0',
                'I' | 'L' => '1',
                other => other,
            })
            .collect();
        let known = |c: char| LETTERS.contains(&u8::try_from(c).unwrap_or(0));
        if code.chars().count() == CODE_LENGTH && code.chars().all(known) {
            Ok(Self(code))
        } else {
            Err(AppError::Invalid(
                "a chave tem 24 letras e números; confira se falta alguma".to_string(),
            ))
        }
    }

    /// Conteúdo de [`KEY_FILE`].
    #[must_use]
    pub fn to_key_file(&self) -> Vec<u8> {
        serde_json::json!({ "versao": 1, "chave": self.0 })
            .to_string()
            .into_bytes()
    }

    fn from_key_file(content: &[u8]) -> Result<Self, AppError> {
        serde_json::from_slice::<serde_json::Value>(content)
            .ok()
            .and_then(|raw| Self::parse(raw["chave"].as_str()?).ok())
            .ok_or_else(|| {
                AppError::Invalid(
                    "não entendi a chave guardada na sua conta; atualize o eStudy".to_string(),
                )
            })
    }

    fn cipher(&self) -> XChaCha20Poly1305 {
        let mut hasher = Sha256::new();
        hasher.update(b"estudy-sync-v1:");
        hasher.update(self.0.as_bytes());
        XChaCha20Poly1305::new(Key::from_slice(&hasher.finalize()))
    }
}

impl fmt::Display for RecoveryCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, letter) in self.0.chars().enumerate() {
            if at > 0 && at % 4 == 0 {
                f.write_str("-")?;
            }
            write!(f, "{letter}")?;
        }
        Ok(())
    }
}

/// Não mostra a chave em registros.
impl fmt::Debug for RecoveryCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RecoveryCode(…)")
    }
}

/// Quem este aparelho é para os outros. Fica fora do banco, para não ir junto em uma cópia.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncIdentity {
    /// Identificador do aparelho.
    pub device: String,
    /// Nome que a pessoa reconhece.
    pub name: String,
    /// Chave de recuperação.
    pub code: RecoveryCode,
}

impl SyncIdentity {
    /// Aparelho novo com a chave dada.
    #[must_use]
    pub fn new(name: &str, code: RecoveryCode) -> Self {
        Self {
            device: EntityId::new_v7().to_string(),
            name: name.to_string(),
            code,
        }
    }

    /// Lê o arquivo; `None` se o aparelho não está vinculado.
    pub fn load(file: &Path) -> Result<Option<Self>, StorageError> {
        match std::fs::read(file) {
            Ok(raw) => Ok(Some(serde_json::from_slice(&raw)?)),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(source) => Err(io_error(file, source)),
        }
    }

    /// Grava o arquivo, que só a própria pessoa pode ler.
    pub fn save(&self, file: &Path) -> Result<(), StorageError> {
        write_private(file, &serde_json::to_vec(self)?)
    }

    /// Nome do arquivo deste aparelho na nuvem.
    #[must_use]
    pub fn file_name(&self) -> String {
        format!("{DEVICE_PREFIX}{}{DEVICE_SUFFIX}", self.device)
    }

    fn here(&self, now: DateTime<Utc>) -> Here<'_> {
        Here {
            device: &self.device,
            now: now.timestamp_millis(),
        }
    }
}

/// Grava um arquivo que só o dono lê, sem deixar um pela metade.
pub fn write_private(file: &Path, content: &[u8]) -> Result<(), StorageError> {
    let draft = file.with_extension("novo");
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options
        .open(&draft)
        .and_then(|mut out| out.write_all(content).and_then(|()| out.sync_all()))
        .and_then(|()| std::fs::rename(&draft, file))
        .map_err(|source| io_error(file, source))
}

fn io_error(file: &Path, source: std::io::Error) -> StorageError {
    StorageError::Io {
        path: file.to_path_buf(),
        source,
    }
}

/// Arquivo de um aparelho na nuvem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFile {
    /// Identificador dado pelo serviço.
    pub id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Muda a cada gravação.
    pub version: String,
    /// Quando nasceu, no formato do Drive (`2026-12-31T10:00:00.000Z`).
    pub created: String,
}

impl RemoteFile {
    fn is_device(&self) -> bool {
        self.name.starts_with(DEVICE_PREFIX) && self.name.ends_with(DEVICE_SUFFIX)
    }
}

/// O que falta para este aparelho usar a chave da conta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyStep {
    /// Nada: a chave daqui é a da conta.
    Settled,
    /// Baixar este arquivo e entregar a [`SyncService::take_key`].
    Read(RemoteFile),
    /// Gravar esta chave em [`KEY_FILE`] e listar de novo: outro aparelho pode ter feito o mesmo.
    Publish(RecoveryCode),
    /// Há dados, mas só um aparelho com a versão anterior tem a chave.
    Ask,
}

/// De quanto em quanto tempo olhar a nuvem com o app aberto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyncPace {
    /// A janela está em primeiro plano.
    pub in_use: bool,
    /// Tempo desde o último toque, clique ou tecla.
    pub idle: Duration,
    /// Trocas seguidas que não deram certo.
    pub failures: u32,
}

impl SyncPace {
    /// Junta várias gravações seguidas em um envio só.
    pub const AFTER_EDIT: Duration = Duration::from_secs(3);

    const IN_USE: Duration = Duration::from_secs(8);
    const RESTING: Duration = Duration::from_secs(30);
    const FORGOTTEN: Duration = Duration::from_secs(120);
    const SLOWEST: Duration = Duration::from_secs(300);

    /// Espera até a próxima consulta.
    #[must_use]
    pub fn wait(self) -> Duration {
        let calm = match self.idle.as_secs() {
            0..180 if self.in_use => Self::IN_USE,
            0..1_800 => Self::RESTING,
            _ => Self::FORGOTTEN,
        };
        if self.failures == 0 {
            return calm;
        }
        // 16 s, 32 s, 64 s…
        let doubled = Self::IN_USE.saturating_mul(2u32.saturating_pow(self.failures));
        doubled.clamp(calm, Self::SLOWEST)
    }
}

/// Casos de uso da sincronização.
pub struct SyncService;

impl SyncService {
    /// Anota a hora do que mudou aqui e diz quantas linhas foram. Funciona sem internet.
    pub fn note(
        conn: &mut Connection,
        me: &SyncIdentity,
        now: DateTime<Utc>,
    ) -> Result<usize, StorageError> {
        SyncStore::note(conn, me.here(now))
    }

    /// Próximo passo para usar a chave da conta. `me` é nulo antes de vincular.
    ///
    /// Com mais de um arquivo de chave vale o mais antigo; todos os aparelhos usam a mesma regra.
    pub fn key_step(
        conn: &Connection,
        me: Option<&SyncIdentity>,
        files: &[RemoteFile],
    ) -> Result<KeyStep, StorageError> {
        let oldest = files
            .iter()
            .filter(|file| file.name == KEY_FILE)
            .min_by_key(|file| (&file.created, &file.id));
        Ok(match (oldest, me) {
            (Some(key), Some(_)) if seen(conn)?.get(&key.id) == Some(&key.version) => {
                KeyStep::Settled
            }
            (Some(key), _) => KeyStep::Read(key.clone()),
            (None, Some(me)) => KeyStep::Publish(me.code.clone()),
            (None, None) if files.iter().any(RemoteFile::is_device) => KeyStep::Ask,
            (None, None) => KeyStep::Publish(RecoveryCode::generate()),
        })
    }

    /// Passa a usar a chave da conta, vinculando o aparelho se ainda não estava.
    ///
    /// Diz se a chave mudou: nesse caso o arquivo deste aparelho precisa subir de novo.
    pub fn take_key(
        conn: &Connection,
        identity: &Path,
        name: &str,
        file: &RemoteFile,
        content: &[u8],
        now: DateTime<Utc>,
    ) -> Result<bool, AppError> {
        let known = SyncIdentity::load(identity)?;
        let code = match (RecoveryCode::from_key_file(content), &known) {
            (Ok(code), _) => code,
            (Err(err), None) => return Err(err),
            // Uma versão futura pode gravar de outro jeito: a chave daqui continua valendo.
            (Err(_), Some(me)) => me.code.clone(),
        };
        let changed = known.as_ref().is_none_or(|me| me.code != code);
        if let (true, Some(me)) = (changed, known) {
            SyncIdentity { code, ..me }.save(identity)?;
            Prefs::set(conn, SENT, "", now)?;
        } else if changed {
            Self::link(conn, identity, name, code, now)?;
        }
        remember(conn, file, now)?;
        Ok(changed)
    }

    /// Vincula este aparelho com uma chave já conferida.
    pub fn link(
        conn: &Connection,
        identity: &Path,
        name: &str,
        code: RecoveryCode,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        Self::forget(conn, now)?;
        SyncIdentity::new(name, code).save(identity)
    }

    /// Um arquivo de aparelho, para conferir a chave digitada.
    #[must_use]
    pub fn sample(files: &[RemoteFile]) -> Option<&RemoteFile> {
        files.iter().find(|file| file.is_device())
    }

    /// Quantos outros aparelhos têm arquivo na pasta.
    #[must_use]
    pub fn others(me: &SyncIdentity, files: &[RemoteFile]) -> usize {
        files
            .iter()
            .filter(|file| file.is_device() && file.name != me.file_name())
            .count()
    }

    /// Dos arquivos da nuvem, os de outros aparelhos que mudaram desde a última leitura.
    pub fn news(
        conn: &Connection,
        me: &SyncIdentity,
        files: &[RemoteFile],
    ) -> Result<Vec<RemoteFile>, StorageError> {
        let seen = seen(conn)?;
        Ok(files
            .iter()
            .filter(|file| file.is_device() && file.name != me.file_name())
            .filter(|file| seen.get(&file.id) != Some(&file.version))
            .cloned()
            .collect())
    }

    /// Junta o arquivo baixado de outro aparelho.
    pub fn receive(
        conn: &mut Connection,
        me: &SyncIdentity,
        file: &RemoteFile,
        content: &[u8],
        now: DateTime<Utc>,
    ) -> Result<Merged, AppError> {
        let snapshot = open(&me.code, content)?;
        let merged = SyncStore::merge(conn, LOCAL_WALLET_SECRET, me.here(now), snapshot)?;
        // O que ficou de fora precisa ser baixado de novo na próxima vez.
        if merged.skipped == 0 {
            remember(conn, file, now)?;
        }
        Ok(merged)
    }

    /// Arquivo deste aparelho para enviar; `None` se nada mudou desde o último envio.
    ///
    /// Passe `missing` quando o arquivo não está mais na nuvem. Confirme com [`Self::sent`].
    pub fn outgoing(
        conn: &mut Connection,
        me: &SyncIdentity,
        missing: bool,
        now: DateTime<Utc>,
    ) -> Result<Option<Outgoing>, AppError> {
        let plain = pack(conn, me, now)?;
        let digest = short_digest(&plain);
        if !missing && Prefs::get(conn, SENT)?.as_deref() == Some(&digest) {
            return Ok(None);
        }
        Ok(Some(Outgoing {
            content: seal(&me.code, &plain)?,
            digest,
        }))
    }

    /// Lembra que o envio chegou.
    pub fn sent(
        conn: &Connection,
        outgoing: &Outgoing,
        now: DateTime<Utc>,
    ) -> Result<(), StorageError> {
        Prefs::set(conn, SENT, &outgoing.digest, now)
    }

    /// Arquivo trancado com tudo, para a pessoa guardar onde quiser.
    pub fn export(
        conn: &mut Connection,
        me: &SyncIdentity,
        now: DateTime<Utc>,
    ) -> Result<Vec<u8>, AppError> {
        let plain = pack(conn, me, now)?;
        seal(&me.code, &plain)
    }

    /// Se a chave abre o arquivo.
    pub fn opens(code: &RecoveryCode, content: &[u8]) -> Result<(), AppError> {
        open(code, content).map(|_| ())
    }

    /// Esquece o que já foi lido e enviado, ao vincular outra conta.
    fn forget(conn: &Connection, now: DateTime<Utc>) -> Result<(), StorageError> {
        Prefs::set(conn, SEEN, "{}", now)?;
        Prefs::set(conn, SENT, "", now)
    }
}

/// Conteúdo trancado e o resumo do que há nele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outgoing {
    /// Bytes para gravar na nuvem.
    pub content: Vec<u8>,
    /// Resumo do conteúdo antes de trancar, para [`SyncService::sent`].
    pub digest: String,
}

fn seen(conn: &Connection) -> Result<BTreeMap<String, String>, StorageError> {
    let raw = Prefs::get(conn, SEEN)?.unwrap_or_else(|| "{}".to_string());
    Ok(serde_json::from_str(&raw)?)
}

fn remember(conn: &Connection, file: &RemoteFile, now: DateTime<Utc>) -> Result<(), StorageError> {
    let mut seen = seen(conn)?;
    seen.insert(file.id.clone(), file.version.clone());
    Prefs::set(conn, SEEN, &serde_json::to_string(&seen)?, now)
}

fn pack(
    conn: &mut Connection,
    me: &SyncIdentity,
    now: DateTime<Utc>,
) -> Result<Vec<u8>, StorageError> {
    let snapshot = SyncStore::snapshot(conn, me.here(now))?;
    Ok(serde_json::to_vec(&snapshot)?)
}

fn short_digest(plain: &[u8]) -> String {
    use fmt::Write as _;
    Sha256::digest(plain)
        .iter()
        .take(16)
        .fold(String::new(), |mut text, byte| {
            let _ = write!(text, "{byte:02x}");
            text
        })
}

fn seal(code: &RecoveryCode, plain: &[u8]) -> Result<Vec<u8>, AppError> {
    let mut nonce = [0u8; NONCE];
    OsRng.fill_bytes(&mut nonce);
    let packed = miniz_oxide::deflate::compress_to_vec(plain, 6);
    let locked = code
        .cipher()
        .encrypt(XNonce::from_slice(&nonce), packed.as_slice())
        .map_err(|_| AppError::Invalid("não foi possível trancar os dados".to_string()))?;
    Ok([MAGIC.as_slice(), &nonce, &locked].concat())
}

fn open(code: &RecoveryCode, content: &[u8]) -> Result<Snapshot, AppError> {
    let damaged = || AppError::Invalid("o arquivo está incompleto ou não é do eStudy".to_string());
    let (nonce, locked) = content
        .strip_prefix(MAGIC.as_slice())
        .and_then(|rest| rest.split_at_checked(NONCE))
        .ok_or_else(damaged)?;
    let packed = code
        .cipher()
        .decrypt(XNonce::from_slice(nonce), locked)
        .map_err(|_| AppError::Invalid("a chave não abre estes dados".to_string()))?;
    let plain = miniz_oxide::inflate::decompress_to_vec_with_limit(&packed, MAX_OPEN)
        .map_err(|_| damaged())?;
    Ok(serde_json::from_slice(&plain).map_err(StorageError::from)?)
}
