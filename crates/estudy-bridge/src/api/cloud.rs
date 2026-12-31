//! Cópias e a troca de dados com o computador.
//!
//! A rede fica no Dart: aqui os arquivos entram e saem já trancados com a chave de recuperação.

use std::path::Path;

use chrono::Utc;
use estudy_app::{
    AppError, BackupKind, CopiesService, Outgoing, Profile, RecoveryCode, RemoteFile, SyncIdentity,
    SyncService,
};

use super::{Core, Failure, FailureKind, wall};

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

    /// Chave de recuperação; vazia antes de vincular.
    pub fn cloud_code(&self) -> Result<Option<String>, Failure> {
        Ok(self.identity()?.map(|me| me.code.to_string()))
    }

    /// Vincula este aparelho.
    ///
    /// Na primeira vez da conta, sem `sample`, cria a chave. Depois, `code` precisa abrir
    /// `sample`, um arquivo que já está na nuvem.
    pub fn cloud_start(
        &self,
        code: Option<String>,
        sample: Option<Vec<u8>>,
    ) -> Result<(), Failure> {
        let code = match (code, sample) {
            (Some(code), sample) => {
                let code = RecoveryCode::parse(&code)?;
                if let Some(sample) = sample {
                    SyncService::opens(&code, &sample)?;
                }
                code
            }
            (None, None) => RecoveryCode::generate(),
            (None, Some(_)) => {
                return Err(Failure {
                    kind: FailureKind::Invalid,
                    message: "chave: digite a que está no outro aparelho".to_string(),
                });
            }
        };
        SyncService::forget(&self.lock().0, Utc::now())?;
        Ok(SyncIdentity::new(NAME, code).save(&self.identity_file())?)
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
        Ok(SyncService::note(&mut self.lock().0, &me, Utc::now())?)
    }

    /// Quais arquivos de outros aparelhos ainda não foram lidos.
    pub fn cloud_news(&self, files: Vec<CloudFile>) -> Result<Vec<CloudFile>, Failure> {
        let me = self.linked()?;
        let files: Vec<RemoteFile> = files.into_iter().map(remote).collect();
        Ok(SyncService::news(&self.lock().0, &me, &files)?
            .into_iter()
            .map(|file| CloudFile {
                id: file.id,
                name: file.name,
                version: file.version,
            })
            .collect())
    }

    /// Junta o arquivo de outro aparelho; diz se algo mudou aqui.
    pub fn cloud_receive(&self, file: CloudFile, content: Vec<u8>) -> Result<bool, Failure> {
        let me = self.linked()?;
        let (conn, profile) = &mut *self.lock();
        let merged = SyncService::receive(conn, &me, &remote(file), &content, Utc::now())?;
        *profile = Profile::load(conn, Utc::now())?;
        Ok(merged.changed())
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
    }
}
