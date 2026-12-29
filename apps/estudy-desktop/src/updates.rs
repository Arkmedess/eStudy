//! Procura versão nova no GitHub e troca os programas instalados.
//!
//! A consulta não leva nada da pessoa: só pede a última versão publicada.

use serde_json::Value;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use estudy_ui::UpdateStage;

use crate::covers::Refused;
use crate::{DesktopShell, ShellMessage, covers};

const LATEST: &str = "https://api.github.com/repos/Arkmedess/eStudy/releases/latest";
const RELEASES: &str = "https://github.com/Arkmedess/eStudy/releases";
/// Pacote publicado pelo `release.yml`; a pasta de dentro tem o mesmo nome.
#[cfg(not(target_arch = "x86"))]
const PACKAGE: &str = "estudy-linux-x86_64";
#[cfg(target_arch = "x86")]
const PACKAGE: &str = "estudy-linux-i686";
const SUMS: &str = "SHA256SUMS";
/// Programas trocados juntos: o app e o servidor dos agentes.
const PROGRAMS: [&str; 2] = ["estudy-desktop", "estudy-mcp"];
const STAGING: &str = ".estudy-atualizando";

static APP_FILE: OnceLock<Option<PathBuf>> = OnceLock::new();
static REOPEN: AtomicBool = AtomicBool::new(false);

/// Baixa um endereço para um arquivo; trocado nos testes.
type Download<'a> = &'a dyn Fn(&str, &Path) -> Result<(), String>;

/// Arquivo do app em uso. Guardado ao abrir: depois da troca, o sistema diria que foi apagado.
pub fn app_file() -> Option<&'static Path> {
    APP_FILE
        .get_or_init(|| std::env::current_exe().ok())
        .as_deref()
}

/// Número de uma versão publicada; pré-lançamentos e textos estranhos ficam de fora.
fn number(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.split('.').map(|part| part.parse().ok());
    let found = [parts.next()??, parts.next()??, parts.next()??];
    parts.next().is_none().then_some(found)
}

/// Versão mais nova que a atual, se a resposta trouxer uma.
fn newer(answer: &[u8], current: &str) -> Option<String> {
    let release: Value = serde_json::from_slice(answer).ok()?;
    let [major, minor, patch] = number(release["tag_name"].as_str()?.strip_prefix('v')?)?;
    ([major, minor, patch] > number(current)?).then(|| format!("{major}.{minor}.{patch}"))
}

fn check() -> Result<Option<String>, String> {
    match covers::curl(LATEST, &[]) {
        Ok(answer) => Ok(newer(&answer, env!("CARGO_PKG_VERSION"))),
        Err(Refused::Missing) => Ok(None),
        Err(Refused::Unreachable) => Err("Não consegui falar com o GitHub".to_string()),
    }
}

/// O app se atualiza sozinho quando foi instalado em uma pasta da pessoa.
fn can_install(app: &Path) -> bool {
    let published = cfg!(all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "x86")
    ));
    let Some(dir) = app.parent() else {
        return false;
    };
    // Quem compila o projeto atualiza pelo código.
    let built_here = dir.components().any(|part| part.as_os_str() == "target");
    let probe = dir.join(STAGING);
    published
        && !built_here
        && app.file_name().is_some_and(|name| name == PROGRAMS[0])
        && fs::create_dir_all(&probe).is_ok()
        && fs::remove_dir_all(&probe).is_ok()
}

fn download(url: &str, file: &Path) -> Result<(), String> {
    let done = Command::new("curl")
        .args(["-fsSL", "--proto", "=https", "--proto-redir", "=https"])
        .args(["--max-time", "600", "--max-filesize", "200000000", "-o"])
        .arg(file)
        .arg(url)
        .status();
    match done {
        Ok(status) if status.success() => Ok(()),
        _ => Err("O download não terminou. Tente de novo".to_string()),
    }
}

/// Baixa, confere e só então troca os programas; em erro, os atuais continuam.
fn install(dir: &Path, version: &str, download: Download<'_>) -> Result<(), String> {
    let staging = dir.join(STAGING);
    let _ = fs::remove_dir_all(&staging);
    fs::create_dir(&staging)
        .map_err(|err| format!("Não consegui gravar na pasta do app: {err}"))?;
    let done = prepare(&staging, version, download).and_then(|new| swap(&new, dir));
    let _ = fs::remove_dir_all(&staging);
    done
}

fn prepare(staging: &Path, version: &str, download: Download<'_>) -> Result<PathBuf, String> {
    let package = format!("{PACKAGE}.tar.gz");
    let (file, sums) = (staging.join(&package), staging.join(SUMS));
    let from = format!("{RELEASES}/download/v{version}");
    download(&format!("{from}/{SUMS}"), &sums)?;
    download(&format!("{from}/{package}"), &file)?;
    let listed = fs::read_to_string(&sums).unwrap_or_default();
    let bytes = fs::read(&file).map_err(|err| err.to_string())?;
    if !matches_sum(&listed, &package, &bytes) {
        return Err("O arquivo baixado não confere. Nada foi trocado".to_string());
    }
    let unpacked = Command::new("tar")
        .arg("-xzf")
        .arg(&file)
        .arg("-C")
        .arg(staging)
        .status();
    let new = staging.join(PACKAGE);
    if !unpacked.is_ok_and(|status| status.success()) || !works(&new, version) {
        return Err("A versão nova não abre neste computador. Nada foi trocado".to_string());
    }
    Ok(new)
}

fn matches_sum(listed: &str, name: &str, bytes: &[u8]) -> bool {
    let sum = hex::encode(Sha256::digest(bytes));
    listed.lines().any(|line| {
        let mut parts = line.split_whitespace();
        parts.next() == Some(sum.as_str())
            && parts.next().map(|file| file.trim_start_matches('*')) == Some(name)
    })
}

/// Os programas novos rodam e dizem a versão esperada.
fn works(new: &Path, version: &str) -> bool {
    PROGRAMS.iter().all(|program| {
        let said = Command::new(new.join(program)).arg("--version").output();
        said.is_ok_and(|said| {
            String::from_utf8_lossy(&said.stdout).trim() == format!("{program} {version}")
        })
    })
}

/// Troca pelo nome: quem está aberto continua com o arquivo antigo até fechar.
fn swap(new: &Path, dir: &Path) -> Result<(), String> {
    // O app por último: se algo falhar antes, ele ainda é o antigo e oferece a atualização de novo.
    for program in PROGRAMS.iter().rev() {
        fs::rename(new.join(program), dir.join(program))
            .map_err(|err| format!("Não consegui trocar o {program}: {err}"))?;
    }
    refresh_menu(new, dir);
    Ok(())
}

/// Atalho e ícones da versão nova. Só na pasta que o instalador usa; sem eles o app funciona igual.
fn refresh_menu(new: &Path, dir: &Path) {
    let Some(prefix) = dir.parent().filter(|_| dir.ends_with("bin")) else {
        return;
    };
    let done = Command::new("sh")
        .arg(new.join("install.sh"))
        .arg("--menu")
        .env("ESTUDY_PREFIX", prefix)
        .status();
    if !done.is_ok_and(|status| status.success()) {
        tracing::warn!(target: "estudy.desktop", "atalho e ícones não atualizados");
    }
}

/// Abre a versão instalada depois que esta fechou e gravou tudo.
pub fn reopen_if_asked() -> std::io::Result<()> {
    if let (true, Some(app)) = (REOPEN.load(Ordering::Relaxed), app_file()) {
        Command::new(app)
            .args(std::env::args_os().skip(1))
            .spawn()?;
    }
    Ok(())
}

impl DesktopShell {
    pub(crate) fn check_version(&mut self) -> iced::Task<ShellMessage> {
        self.app.settings_state.version.stage = UpdateStage::Checking;
        iced::Task::perform(async { check() }, ShellMessage::VersionChecked)
    }

    pub(crate) fn version_checked(&mut self, result: Result<Option<String>, String>) {
        let version = &mut self.app.settings_state.version;
        version.stage = match result {
            Ok(None) => UpdateStage::Latest,
            Ok(Some(newer)) => {
                version.newer = Some(newer);
                version.can_install = app_file().is_some_and(can_install);
                UpdateStage::Found
            }
            Err(why) => UpdateStage::Failed(why),
        };
    }

    pub(crate) fn install_version(&mut self) -> iced::Task<ShellMessage> {
        let version = &mut self.app.settings_state.version;
        let dir = app_file().and_then(Path::parent);
        let (Some(newer), Some(dir)) = (version.newer.clone(), dir) else {
            return iced::Task::none();
        };
        version.stage = UpdateStage::Installing;
        iced::Task::perform(
            async move { install(dir, &newer, &download) },
            ShellMessage::VersionInstalled,
        )
    }

    pub(crate) fn version_installed(&mut self, result: Result<(), String>) {
        if let Err(problem) = &result {
            tracing::warn!(target: "estudy.desktop", problem, "atualização não instalada");
        }
        self.app.settings_state.version.stage =
            result.map_or_else(UpdateStage::Failed, |()| UpdateStage::Installed);
    }

    /// Página da versão nova; sem versão, a lista delas.
    pub(crate) fn version_page(&self) -> String {
        self.app.settings_state.version.newer.as_ref().map_or_else(
            || RELEASES.to_string(),
            |newer| format!("{RELEASES}/tag/v{newer}"),
        )
    }
}

/// Pede para abrir de novo assim que o app fechar.
pub fn ask_reopen() {
    REOPEN.store(true, Ordering::Relaxed);
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn only_a_newer_published_version_is_offered() {
        let answer = |tag: &str| format!(r#"{{"tag_name":"{tag}"}}"#).into_bytes();
        assert_eq!(
            newer(&answer("v0.12.0"), "0.11.0").as_deref(),
            Some("0.12.0")
        );
        assert_eq!(
            newer(&answer("v0.10.0"), "0.9.9").as_deref(),
            Some("0.10.0")
        );
        for tag in [
            "v0.11.0",
            "v0.9.9",
            "v0.12.0-rc.1",
            "v9/../../x",
            "",
            "v1.2",
        ] {
            assert_eq!(newer(&answer(tag), "0.11.0"), None, "{tag}");
        }
        assert_eq!(newer(b"<html>", "0.11.0"), None);
    }

    /// Pacote como o do GitHub, com programas que só dizem a versão.
    fn publish(at: &Path, version: &str) {
        let inside = at.join(PACKAGE);
        fs::create_dir_all(&inside).unwrap();
        for program in PROGRAMS {
            let file = inside.join(program);
            fs::write(&file, format!("#!/bin/sh\necho {program} {version}\n")).unwrap();
            let done = Command::new("chmod").arg("+x").arg(&file).status();
            assert!(done.unwrap().success());
        }
        let package = format!("{PACKAGE}.tar.gz");
        let packed = Command::new("tar")
            .arg("-czf")
            .arg(at.join(&package))
            .arg("-C")
            .arg(at)
            .arg(PACKAGE)
            .status();
        assert!(packed.unwrap().success());
        let sum = hex::encode(Sha256::digest(fs::read(at.join(&package)).unwrap()));
        fs::write(at.join(SUMS), format!("{sum}  {package}\n")).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn programs_are_swapped_only_when_the_download_checks_out() {
        let root = std::env::temp_dir().join(format!(
            "estudy_troca_{}",
            estudy_domain::EntityId::new_v7()
        ));
        let (site, home) = (root.join("site"), root.join("bin"));
        fs::create_dir_all(&home).unwrap();
        fs::write(home.join(PROGRAMS[0]), "antigo").unwrap();
        publish(&site, "0.12.0");
        let download = |url: &str, file: &Path| {
            assert!(url.starts_with("https://github.com/"));
            let name = url.rsplit('/').next().unwrap();
            fs::copy(site.join(name), file)
                .map(|_| ())
                .map_err(|err| err.to_string())
        };
        let current = || fs::read_to_string(home.join(PROGRAMS[0])).unwrap();

        // Versão anunciada diferente da que veio no pacote.
        assert!(install(&home, "0.13.0", &download).is_err());
        assert_eq!(current(), "antigo");
        install(&home, "0.12.0", &download).unwrap();
        assert!(current().contains("0.12.0"));
        assert!(home.join(PROGRAMS[1]).is_file());

        fs::write(home.join(PROGRAMS[0]), "antigo").unwrap();
        fs::write(site.join(format!("{PACKAGE}.tar.gz")), "estragado").unwrap();
        assert!(install(&home, "0.12.0", &download).is_err());
        assert_eq!(current(), "antigo");
        assert!(!home.join(STAGING).exists());
        fs::remove_dir_all(root).unwrap();
    }
}
