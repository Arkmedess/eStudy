//! Uma troca com a pasta do Drive: a chave da conta, o que chegou e o que sobe.

use std::path::Path;

use chrono::{DateTime, Utc};
use estudy_app::{
    AppError, Connection, KEY_FILE, KeyStep, Merged, RecoveryCode, RemoteFile, SyncIdentity,
    SyncService,
};

use super::drive::Drive;
use super::web::Refusal;
use super::{NAME, Outcome, Problem};

/// Criar a chave, listar de novo e ler a que valeu; uma volta de sobra.
const KEY_TRIES: usize = 4;

/// Este aparelho e onde ele guarda a identidade.
pub struct Desk<'a> {
    pub conn: &'a mut Connection,
    pub identity: &'a Path,
    /// Há mudança daqui para subir.
    pub owes: &'a mut bool,
}

impl Desk<'_> {
    /// Acerta a chave e troca os dados. `typed` só entra quando a conta ainda não tem a chave.
    pub fn sync(
        &mut self,
        drive: &Drive<'_>,
        typed: Option<&RecoveryCode>,
        now: DateTime<Utc>,
    ) -> Result<Outcome, Problem> {
        let mut agreed = self.agree(drive, now)?;
        if let (None, Some(code)) = (&agreed, typed) {
            if let Err(err) = self.link_with(code, drive, now)? {
                return Ok(Outcome::WrongCode(err.to_string()));
            }
            agreed = self.agree(drive, now)?;
        }
        match agreed {
            Some((me, files)) => self.exchange(&me, drive, &files, now),
            None => Ok(Outcome::NeedsCode),
        }
    }

    /// Deixa este aparelho com a chave da conta. `None` quando só o outro aparelho a tem.
    fn agree(
        &mut self,
        drive: &Drive<'_>,
        now: DateTime<Utc>,
    ) -> Result<Option<(SyncIdentity, Vec<RemoteFile>)>, Problem> {
        for _ in 0..KEY_TRIES {
            let files = drive.list()?;
            let me = SyncIdentity::load(self.identity)?;
            match (SyncService::key_step(self.conn, me.as_ref(), &files)?, me) {
                (KeyStep::Settled, Some(me)) => return Ok(Some((me, files))),
                (KeyStep::Settled | KeyStep::Ask, _) => return Ok(None),
                (KeyStep::Publish(code), _) => {
                    drive.upload(None, KEY_FILE, &code.to_key_file())?;
                }
                (KeyStep::Read(key), _) => {
                    let content = drive.download(&key.id)?;
                    let changed =
                        SyncService::take_key(self.conn, self.identity, NAME, &key, &content, now)?;
                    *self.owes |= changed;
                }
            }
        }
        Err(Refusal::Offline.into())
    }

    fn link_with(
        &self,
        code: &RecoveryCode,
        drive: &Drive<'_>,
        now: DateTime<Utc>,
    ) -> Result<Result<(), AppError>, Problem> {
        let files = drive.list()?;
        if let Some(sample) = SyncService::sample(&files)
            && let Err(err) = SyncService::opens(code, &drive.download(&sample.id)?)
        {
            return Ok(Err(err));
        }
        SyncService::link(self.conn, self.identity, NAME, code.clone(), now)?;
        Ok(Ok(()))
    }

    /// Lê os outros aparelhos e publica este.
    fn exchange(
        &mut self,
        me: &SyncIdentity,
        drive: &Drive<'_>,
        files: &[RemoteFile],
        now: DateTime<Utc>,
    ) -> Result<Outcome, Problem> {
        let mut total = Merged::default();
        let mut unread = None;
        for file in SyncService::news(self.conn, me, files)? {
            let content = drive.download(&file.id)?;
            // Um aparelho com problema não impede a troca com os outros.
            match SyncService::receive(self.conn, me, &file, &content, now) {
                Ok(merged) => {
                    total.updated += merged.updated;
                    total.removed += merged.removed;
                    total.coins += merged.coins;
                    total.skipped += merged.skipped;
                }
                Err(err) => {
                    tracing::warn!(target: "estudy.cloud", error = %err, "arquivo de outro aparelho não lido");
                    unread = Some(err);
                }
            }
        }
        // Antes de contar o problema: o outro aparelho pode estar esperando por este arquivo.
        self.publish(me, drive, files, now)?;
        if total.changed() || total.skipped > 0 {
            tracing::info!(
                target: "estudy.cloud",
                updated = total.updated,
                removed = total.removed,
                coins = total.coins,
                skipped = total.skipped,
                "dados de outro aparelho"
            );
        }
        let complete = unread.is_none() && total.skipped == 0;
        match unread {
            Some(err) if SyncService::others(me, files) <= 1 => Err(err.into()),
            _ => Ok(Outcome::Synced {
                changed: total.changed(),
                complete,
            }),
        }
    }

    fn publish(
        &mut self,
        me: &SyncIdentity,
        drive: &Drive<'_>,
        files: &[RemoteFile],
        now: DateTime<Utc>,
    ) -> Result<(), Problem> {
        let mine = files.iter().find(|file| file.name == me.file_name());
        // Montar o arquivo lê o banco inteiro: só vale a pena quando algo mudou aqui.
        if mine.is_some() && !*self.owes {
            return Ok(());
        }
        if let Some(outgoing) = SyncService::outgoing(self.conn, me, mine.is_none(), now)? {
            let id = mine.map(|file| file.id.as_str());
            drive.upload(id, &me.file_name(), &outgoing.content)?;
            SyncService::sent(self.conn, &outgoing, now)?;
        }
        *self.owes = false;
        Ok(())
    }
}
