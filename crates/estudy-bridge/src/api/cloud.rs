//! Cópias e a troca de dados com o computador.
//!
//! A rede fica no Dart: aqui os arquivos entram e saem já trancados com a chave da conta.

use std::path::Path;
use std::time::Duration;

use chrono::Utc;
use estudy_app::{
    AppError, BackupKind, CopiesService, KEY_FILE, KeyStep, Outgoing, Profile, RecoveryCode,
    RemoteFile, SyncIdentity, SyncPace, SyncService,
};

use super::{Core, Failure, FailureKind, count, wall};

const NAME: &str = "Celular";

/// Arquivo de um aparelho na nuvem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudFile {
    /// Identificador na nuvem.
    pub id: String,
    /// Nome do arquivo.
    pub name: String,
    /// Muda a cada gravação.
    pub version: String,
    /// Quando nasceu, como o Drive informa.
    pub created: String,
}

/// O que falta para usar a chave da conta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloudKeyStep {
    /// Nada.
    Settled,
    /// Baixar `file` e chamar [`Core::cloud_take_key`].
    Read,
    /// Gravar `content` em um arquivo novo chamado `name` e listar de novo.
    Publish,
    /// Há dados, mas a chave só está em um aparelho com a versão anterior.
    Ask,
}

/// Passo da chave e o que ele usa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudKeyPlan {
    /// O que fazer.
    pub step: CloudKeyStep,
    /// Arquivo para baixar; em `Ask`, um que a chave digitada precisa abrir.
    pub file: Option<CloudFile>,
    /// Nome do arquivo para gravar.
    pub name: String,
    /// Conteúdo para gravar.
    pub content: Vec<u8>,
    /// Quantos outros aparelhos têm arquivo na pasta.
    pub others: u32,
}

/// O que um arquivo recebido mudou.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloudNews {
    /// Algo mudou neste aparelho.
    pub changed: bool,
    /// Tudo o que veio coube; senão, ele será lido de novo.
    pub complete: bool,
}

/// Arquivo deste aparelho, pronto para enviar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloudPackage {
    /// Conteúdo trancado.
    pub content: Vec<u8>,
    /// Para [`Core::cloud_sent`].
    pub digest: String,
}

/// Cópia guardada neste aparelho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CopyItem {
    /// Onde está.
    pub path: String,
    /// Quando foi feita, em segundos do relógio da pessoa.
    pub taken_at: i64,
    /// Feita sozinha.
    pub automatic: bool,
    /// Tamanho em bytes.
    pub bytes: u64,
}

impl Core {
    /// Nome do arquivo deste aparelho na nuvem; vazio antes de vincular.
    pub fn cloud_file_name(&self) -> Result<Option<String>, Failure> {
        Ok(self.identity()?.map(|me| me.file_name()))
    }

    /// Chave da conta; vazia antes de vincular.
    pub fn cloud_code(&self) -> Result<Option<String>, Failure> {
        Ok(self.identity()?.map(|me| me.code.to_string()))
    }

    /// Próximo passo para usar a chave da conta, pela listagem da pasta.
    pub fn cloud_key_step(&self, files: Vec<CloudFile>) -> Result<CloudKeyPlan, Failure> {
        let files: Vec<RemoteFile> = files.into_iter().map(remote).collect();
        let me = self.identity()?;
        let step = SyncService::key_step(&self.lock().0, me.as_ref(), &files)?;
        let (step, file, content) = match step {
            KeyStep::Settled => (CloudKeyStep::Settled, None, Vec::new()),
            KeyStep::Ask => {
                let sample = SyncService::sample(&files).cloned().map(listed);
                (CloudKeyStep::Ask, sample, Vec::new())
            }
            KeyStep::Read(file) => (CloudKeyStep::Read, Some(listed(file)), Vec::new()),
            KeyStep::Publish(code) => (CloudKeyStep::Publish, None, code.to_key_file()),
        };
        Ok(CloudKeyPlan {
            step,
            file,
            name: KEY_FILE.to_string(),
            content,
            others: me.map_or(0, |me| count(SyncService::others(&me, &files))),
        })
    }

    /// Passa a usar a chave lida da conta, vinculando o aparelho. Diz se ela mudou.
    pub fn cloud_take_key(&self, file: CloudFile, content: Vec<u8>) -> Result<bool, Failure> {
        Ok(SyncService::take_key(
            &self.lock().0,
            &self.identity_file(),
            NAME,
            &remote(file),
            &content,
            Utc::now(),
        )?)
    }

    /// Vincula com a chave digitada, que precisa abrir `sample`, o arquivo de outro aparelho.
    pub fn cloud_start(&self, code: String, sample: Vec<u8>) -> Result<(), Failure> {
        let code = RecoveryCode::parse(&code)?;
        SyncService::opens(&code, &sample)?;
        let (identity, now) = (self.identity_file(), Utc::now());
        Ok(SyncService::link(
            &self.lock().0,
            &identity,
            NAME,
            code,
            now,
        )?)
    }

    /// Segundos até a próxima consulta com o app na tela.
    #[flutter_rust_bridge::frb(sync)]
    pub fn cloud_wait(&self, idle_seconds: u32, failures: u32) -> u32 {
        let pace = SyncPace {
            in_use: true,
            idle: Duration::from_secs(idle_seconds.into()),
            failures,
        };
        u32::try_from(pace.wait().as_secs()).unwrap_or(u32::MAX)
    }

    /// Esquece o vínculo; os dados continuam aqui e na nuvem.
    pub fn cloud_leave(&self) -> Result<(), Failure> {
        match std::fs::remove_file(self.identity_file()) {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(Failure {
                kind: FailureKind::Storage,
                message: err.to_string(),
            }),
            _ => Ok(()),
        }
    }

    /// Anota a hora do que mudou aqui. Não precisa de internet.
    pub fn cloud_note(&self) -> Result<(), Failure> {
        let me = self.linked()?;
        SyncService::note(&mut self.lock().0, &me, Utc::now())?;
        Ok(())
    }

    /// Quais arquivos de outros aparelhos ainda não foram lidos.
    pub fn cloud_news(&self, files: Vec<CloudFile>) -> Result<Vec<CloudFile>, Failure> {
        let me = self.linked()?;
        let files: Vec<RemoteFile> = files.into_iter().map(remote).collect();
        Ok(SyncService::news(&self.lock().0, &me, &files)?
            .into_iter()
            .map(listed)
            .collect())
    }

    /// Junta o arquivo de outro aparelho.
    pub fn cloud_receive(&self, file: CloudFile, content: Vec<u8>) -> Result<CloudNews, Failure> {
        let me = self.linked()?;
        let (conn, profile) = &mut *self.lock();
        let merged = SyncService::receive(conn, &me, &remote(file), &content, Utc::now())?;
        *profile = Profile::load(conn, Utc::now())?;
        Ok(CloudNews {
            changed: merged.changed(),
            complete: merged.skipped == 0,
        })
    }

    /// Arquivo para enviar; vazio se nada mudou. Passe `missing` quando ele não está na nuvem.
    pub fn cloud_outgoing(&self, missing: bool) -> Result<Option<CloudPackage>, Failure> {
        let me = self.linked()?;
        let package = SyncService::outgoing(&mut self.lock().0, &me, missing, Utc::now())?;
        Ok(package.map(|package| CloudPackage {
            content: package.content,
            digest: package.digest,
        }))
    }

    /// Lembra que o envio chegou.
    pub fn cloud_sent(&self, digest: String) -> Result<(), Failure> {
        let sent = Outgoing {
            content: Vec::new(),
            digest,
        };
        Ok(SyncService::sent(&self.lock().0, &sent, Utc::now())?)
    }

    /// Cópias guardadas neste aparelho, da mais nova para a mais antiga.
    pub fn copies(&self) -> Vec<CopyItem> {
        CopiesService::list(&self.paths)
            .into_iter()
            .map(|file| CopyItem {
                path: file.path.display().to_string(),
                taken_at: file.taken_at.timestamp(),
                automatic: file.kind == BackupKind::Auto,
                bytes: file.bytes,
            })
            .collect()
    }

    /// Faz uma cópia agora e devolve onde ela ficou.
    pub fn copy_now(&self, now: i64) -> Result<String, Failure> {
        let file = CopiesService::now(&self.lock().0, &self.paths, wall(now)?)?;
        Ok(file.display().to_string())
    }

    /// Volta para uma cópia; o que está aqui agora vira outra cópia antes.
    pub fn restore(&self, path: String, now: i64) -> Result<(), Failure> {
        let (conn, profile) = &mut *self.lock();
        *profile = CopiesService::restore(conn, &self.paths, Path::new(&path), wall(now)?)?;
        Ok(())
    }

    fn identity_file(&self) -> std::path::PathBuf {
        self.paths.data_dir.join("sync.json")
    }

    fn identity(&self) -> Result<Option<SyncIdentity>, Failure> {
        Ok(SyncIdentity::load(&self.identity_file())?)
    }

    fn linked(&self) -> Result<SyncIdentity, Failure> {
        self.identity()?
            .ok_or_else(|| AppError::NotFound("aparelho sem vínculo".to_string()).into())
    }
}

fn remote(file: CloudFile) -> RemoteFile {
    RemoteFile {
        id: file.id,
        name: file.name,
        version: file.version,
        created: file.created,
    }
}

fn listed(file: RemoteFile) -> CloudFile {
    CloudFile {
        id: file.id,
        name: file.name,
        version: file.version,
        created: file.created,
    }
}
