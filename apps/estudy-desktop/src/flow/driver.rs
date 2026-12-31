//! Laço do app sem janela: monta a árvore de widgets, entrega eventos, aplica as
//! mensagens no `DesktopShell` real (com persistência) e desenha a tela com `wgpu`.

use super::logbook::Logbook;
use super::spec::{FlowSpec, Step};
use crate::screenshot_cli::{ScreenshotOptions, save_screenshot_png};
use crate::{DesktopShell, ShellMessage};
use estudy_domain::{ClockPort, SystemClock};
use estudy_storage::AppPaths;
use estudy_ui::features::focus::FocusMessage;
use estudy_ui::{AppMessage, ProjectsMessage, map_shortcut};
use estudy_ui_kit::{FONT_SANS, ThemeMode, embedded_fonts};
use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::mouse;
use iced::{Event, Point, Rectangle, Size, Theme, window};
use iced_test::core::clipboard;
use iced_test::core::renderer::{Headless, Style};
use iced_test::core::theme::Base;
use iced_test::core::widget::operation;
use iced_test::runtime::UserInterface;
use iced_test::runtime::user_interface::Cache;
use iced_test::selector::{Candidate, Selector};
use serde::Serialize;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// Rodadas de redesenho até a tela parar de emitir mensagens.
const SETTLE_ROUNDS: usize = 4;
/// Paradas do ponteiro no meio de um arraste.
const DRAG_STEPS: u8 = 6;

#[derive(Debug, Serialize)]
pub struct Report {
    pub ok: bool,
    pub steps: Vec<StepReport>,
    /// Exame do banco depois do último passo.
    pub database: String,
    /// Registro completo do app durante o roteiro.
    pub log: String,
}

#[derive(Debug, Serialize)]
pub struct StepReport {
    pub index: usize,
    pub action: String,
    pub ok: bool,
    pub detail: String,
    /// Avisos e erros que o app registrou neste passo.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub logs: Vec<String>,
    pub screenshot: String,
}

/// Texto que a pessoa enxerga; campo vazio aparece pelo placeholder.
#[derive(Debug, Clone)]
struct Seen {
    content: String,
    area: Rectangle,
}

struct Session {
    shell: Option<DesktopShell>,
    cache: Cache,
    renderer: iced::Renderer,
    size: Size,
    cursor: mouse::Cursor,
    theme: Theme,
    spec_sample: bool,
    spec_dark: bool,
    paths: AppPaths,
}

/// Executa o roteiro até o fim ou até o primeiro passo que falhar.
///
/// Um passo também falha quando o app registra aviso ou erro que o roteiro não esperava.
pub fn run(spec: &FlowSpec, out: &Path) -> Result<Report, String> {
    std::fs::create_dir_all(out).map_err(|err| err.to_string())?;
    let logbook = Logbook::start(&spec.allowed_logs);
    let mut session = Session::new(spec, out)?;
    let mut steps = Vec::new();
    logbook.fail_on_problems()?;
    for (offset, step) in spec.steps.iter().enumerate() {
        let report = session.report(offset + 1, step, out, &logbook)?;
        let ok = report.ok;
        steps.push(report);
        if !ok {
            break;
        }
    }
    let paths = session.paths.clone();
    // Soltar o app grava o que está pendente, como ao fechar a janela.
    drop(session);
    let database = if spec.sample {
        Ok("dados de exemplo, sem banco".to_string())
    } else {
        examine(&paths)
    };
    let closing = logbook.fail_on_problems();
    let log = out.join("app.log");
    std::fs::write(&log, logbook.everything()).map_err(|err| err.to_string())?;
    let ok = database.is_ok()
        && closing.is_ok()
        && steps.len() == spec.steps.len()
        && steps.iter().all(|step| step.ok);
    let database = database.unwrap_or_else(|err| err);
    Ok(Report {
        ok,
        steps,
        database: closing.map_or_else(
            |err| format!("{database}; ao fechar: {err}"),
            |()| database.clone(),
        ),
        log: log.display().to_string(),
    })
}

/// Confere se o arquivo está inteiro e se nenhum registro aponta para algo que não existe.
fn examine(paths: &AppPaths) -> Result<String, String> {
    let conn = estudy_storage::open_existing(&paths.db_path()).map_err(|err| err.to_string())?;
    let state: String = conn
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .map_err(|err| err.to_string())?;
    if state != "ok" {
        return Err(format!("banco com defeito: {state}"));
    }
    let orphans: i64 = conn
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .map_err(|err| err.to_string())?;
    if orphans > 0 {
        return Err(format!(
            "{orphans} registros apontam para algo que não existe"
        ));
    }
    Ok("inteiro".to_string())
}

/// O texto de uma parada inesperada.
fn panic_text(payload: &(dyn std::any::Any + Send)) -> String {
    let said = payload
        .downcast_ref::<String>()
        .map(String::as_str)
        .or_else(|| payload.downcast_ref::<&str>().copied());
    format!("O APP PAROU: {}", said.unwrap_or("sem mensagem"))
}

impl Session {
    fn new(spec: &FlowSpec, out: &Path) -> Result<Self, String> {
        // Uma rodada anterior na mesma pasta não pode deixar dados para esta.
        let root = out.join("banco");
        if root.is_dir() {
            std::fs::remove_dir_all(&root).map_err(|err| err.to_string())?;
        }
        let paths = AppPaths::from_sandbox_root(&root);
        paths.ensure_dirs().map_err(|err| err.to_string())?;
        let mut fonts = iced_test::renderer::graphics::text::font_system()
            .write()
            .map_err(|err| err.to_string())?;
        for bytes in embedded_fonts() {
            fonts.load_font(bytes);
        }
        drop(fonts);
        let renderer = iced_test::futures::futures::executor::block_on(
            <iced::Renderer as Headless>::new(FONT_SANS, 16.0.into(), None),
        )
        .ok_or("sem adaptador wgpu para desenhar fora da janela")?;
        let mut session = Self {
            shell: None,
            cache: Cache::new(),
            renderer,
            size: Size::new(spec.size.0, spec.size.1),
            cursor: mouse::Cursor::Unavailable,
            theme: if spec.dark { Theme::Dark } else { Theme::Light },
            spec_sample: spec.sample,
            spec_dark: spec.dark,
            paths,
        };
        session.open()?;
        Ok(session)
    }

    fn report(
        &mut self,
        index: usize,
        step: &Step,
        out: &Path,
        logbook: &Logbook,
    ) -> Result<StepReport, String> {
        let attempt = catch_unwind(AssertUnwindSafe(|| self.perform(step)));
        let crashed = attempt.is_err();
        let outcome = attempt.unwrap_or_else(|payload| Err(panic_text(payload.as_ref())));
        let logs = logbook.problems();
        let name = match step {
            Step::Shot(name) => format!("{index:02}-{}.png", slug(name)),
            _ => format!("{index:02}.png"),
        };
        // Depois de uma parada, a árvore de widgets não é confiável.
        let screenshot = if crashed {
            String::new()
        } else {
            self.shoot(&out.join(name))?
        };
        Ok(StepReport {
            index,
            action: format!("{step:?}"),
            ok: outcome.is_ok() && logs.is_empty(),
            detail: outcome.unwrap_or_else(|err| err),
            logs,
            screenshot,
        })
    }

    /// Abre o app como o binário faz, mas com o banco dentro da pasta de saída.
    fn open(&mut self) -> Result<(), String> {
        let shell = if self.spec_sample {
            DesktopShell::boot_sample(ScreenshotOptions {
                width: self.size.width,
                height: self.size.height,
                ..ScreenshotOptions::default()
            })
        } else {
            let clock: Arc<dyn ClockPort> = Arc::new(SystemClock);
            let (conn, profile) =
                estudy_app::open(&self.paths, SystemClock.now()).map_err(|err| err.to_string())?;
            let mut shell = DesktopShell::boot_loaded_shell(
                clock,
                conn,
                profile.id,
                profile.name,
                self.paths.clone(),
                Instant::now(),
                None,
                None,
            );
            shell.lock_if_protected();
            shell
        };
        self.shell = Some(shell);
        self.cache = Cache::new();
        let size = self.size;
        if let Some(shell) = &mut self.shell {
            if self.spec_dark {
                shell.app.loadout.theme_mode = ThemeMode::Dark;
            }
            // A rede fica de fora do roteiro.
            shell.app.settings_state.book_covers = false;
        }
        self.apply(vec![ShellMessage::App(AppMessage::WindowResized(
            size.width,
            size.height,
        ))]);
        self.settle();
        Ok(())
    }

    /// Entrega mensagens ao app. As tarefas devolvidas (rede, janela) são descartadas.
    fn apply(&mut self, messages: Vec<ShellMessage>) {
        let Some(shell) = &mut self.shell else {
            return;
        };
        for message in messages {
            drop(shell.update(message));
        }
        shell.app.snap_animations();
    }

    /// Um quadro: eventos entram, mensagens saem. Devolve se algum widget usou o evento
    /// e quantas mensagens saíram.
    fn frame(&mut self, events: &[Event]) -> (bool, usize) {
        let Some(shell) = &self.shell else {
            return (false, 0);
        };
        let mut messages = Vec::new();
        let mut ui = UserInterface::build(
            shell.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let (_, statuses) = ui.update(
            events,
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut messages,
        );
        self.cache = ui.into_cache();
        let used = statuses.contains(&iced::event::Status::Captured);
        let emitted = messages.len();
        self.apply(messages);
        (used, emitted)
    }

    fn settle(&mut self) {
        for _ in 0..SETTLE_ROUNDS {
            let redraw = Event::Window(window::Event::RedrawRequested(Instant::now()));
            if self.frame(&[redraw]).1 == 0 {
                break;
            }
        }
    }

    /// Todos os textos e campos dentro da janela, na ordem da árvore de widgets.
    fn visible_texts(&mut self) -> Vec<Seen> {
        let Some(shell) = &self.shell else {
            return Vec::new();
        };
        let window = Rectangle::with_size(self.size);
        let mut operation = (move |candidate: Candidate<'_>| {
            let content = match &candidate {
                Candidate::Text { content, .. } => (*content).to_string(),
                Candidate::TextInput { state, .. } => state.text().to_string(),
                _ => return None,
            };
            let area = candidate.visible_bounds()?.intersection(&window)?;
            Some(Seen { content, area })
        })
        .find_all();
        let mut ui = UserInterface::build(
            shell.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        ui.operate(&self.renderer, &mut operation::black_box(&mut operation));
        self.cache = ui.into_cache();
        match operation::Operation::finish(&operation) {
            operation::Outcome::Some(found) => found,
            _ => Vec::new(),
        }
    }

    fn locate(&mut self, text: &str, nth: usize) -> Result<(Point, usize), String> {
        let seen = self.visible_texts();
        let matches: Vec<&Seen> = seen.iter().filter(|item| item.content == text).collect();
        match matches.get(nth - 1) {
            Some(item) => Ok((item.area.center(), matches.len())),
            None => Err(format!(
                "alvo não encontrado na tela: '{text}' (ocorrência {nth}, há {}). Visíveis: {}",
                matches.len(),
                listing(&seen)
            )),
        }
    }

    fn move_to(&mut self, point: Point) {
        self.cursor = mouse::Cursor::Available(point);
        // Fora da árvore de widgets: a `Subscription` do app segue o ponteiro nestas telas.
        self.apply(vec![ShellMessage::App(AppMessage::Projects(
            ProjectsMessage::CursorMoved(point.x, point.y),
        ))]);
        self.frame(&[Event::Mouse(mouse::Event::CursorMoved { position: point })]);
        self.settle();
    }

    fn click(&mut self, point: Point) -> Result<String, String> {
        self.move_to(point);
        let pressed = self.frame(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        let released = self.frame(&[Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
        self.settle();
        let place = format!("clique em ({:.0}, {:.0})", point.x, point.y);
        if pressed.0 || released.0 || pressed.1 + released.1 > 0 {
            Ok(place)
        } else {
            Err(format!("{place} SEM EFEITO: nenhum widget reagiu"))
        }
    }

    /// Segura um item, anda até o destino em passos e solta.
    fn drag(&mut self, text: &str, to: &str) -> Result<String, String> {
        let (from, _) = self.locate(text, 1)?;
        let (target, _) = self.locate(to, 1)?;
        self.move_to(from);
        self.frame(&[Event::Mouse(mouse::Event::ButtonPressed(
            mouse::Button::Left,
        ))]);
        for part in 1..=DRAG_STEPS {
            let ratio = f32::from(part) / f32::from(DRAG_STEPS);
            let way = target - from;
            self.move_to(from + iced::Vector::new(way.x * ratio, way.y * ratio));
        }
        self.frame(&[Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left,
        ))]);
        self.settle();
        Ok(format!("levou '{text}' até '{to}'"))
    }

    /// O relógio do app conta segundos reais; sem a marca anterior, ele aceita os do roteiro.
    fn advance(&mut self, seconds: u32) -> String {
        if let Some(shell) = &mut self.shell {
            shell.last_focus_tick = None;
        }
        self.apply(vec![ShellMessage::App(AppMessage::Focus(
            FocusMessage::TickSeconds(seconds),
        ))]);
        self.settle();
        format!("passaram {seconds} s")
    }

    /// Tecla solta, como no app: primeiro os widgets; se ninguém usar, o atalho global.
    fn press(&mut self, key: &Key, modifiers: Modifiers, text: Option<&str>) -> bool {
        let pressed = Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: text.map(Into::into),
            repeat: false,
        });
        self.frame(&[Event::Keyboard(keyboard::Event::ModifiersChanged(
            modifiers,
        ))]);
        let (used, emitted) = self.frame(&[pressed]);
        let released = Event::Keyboard(keyboard::Event::KeyReleased {
            key: key.clone(),
            modified_key: key.clone(),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
        });
        self.frame(&[released]);
        self.frame(&[Event::Keyboard(keyboard::Event::ModifiersChanged(
            Modifiers::empty(),
        ))]);
        if used {
            self.settle();
            return true;
        }
        let shortcut = map_shortcut(key, modifiers);
        let handled = shortcut.is_some() || emitted > 0;
        self.apply(shortcut.map(ShellMessage::App).into_iter().collect());
        self.settle();
        handled
    }

    fn type_text(&mut self, text: &str) -> Result<String, String> {
        for ch in text.chars() {
            let value = ch.to_string();
            let key = if ch == ' ' {
                Key::Named(Named::Space)
            } else {
                Key::Character(value.as_str().into())
            };
            if !self.press(&key, Modifiers::empty(), Some(&value)) {
                return Err(format!(
                    "'{ch}' não foi para lugar nenhum: nenhum campo de texto está focado"
                ));
            }
        }
        Ok(format!("digitou {} caracteres", text.chars().count()))
    }

    fn scroll(&mut self, over: Option<&str>, dy: f32) -> Result<String, String> {
        let point = match over {
            Some(text) => self.locate(text, 1)?.0,
            None => Point::new(self.size.width / 2.0, self.size.height / 2.0),
        };
        self.move_to(point);
        let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: -dy };
        let (used, _) = self.frame(&[Event::Mouse(mouse::Event::WheelScrolled { delta })]);
        self.settle();
        if used {
            Ok(format!("rolou {dy:.0} px"))
        } else {
            Ok("rolagem SEM EFEITO: nada rola neste ponto".to_string())
        }
    }

    fn perform(&mut self, step: &Step) -> Result<String, String> {
        match step {
            Step::Click { text, nth } => {
                let (point, total) = self.locate(text, *nth)?;
                let detail = self.click(point)?;
                if total > 1 {
                    Ok(format!(
                        "{detail}; {total} alvos com esse texto, usei o {nth}º"
                    ))
                } else {
                    Ok(detail)
                }
            }
            Step::ClickAt { x, y } => self.click(Point::new(*x, *y)),
            Step::Drag { text, to } => self.drag(text, to),
            Step::Go(route) => {
                self.apply(vec![ShellMessage::App(AppMessage::Navigate(*route))]);
                self.settle();
                Ok(format!("na tela {}", route.label()))
            }
            Step::Advance(seconds) => Ok(self.advance(*seconds)),
            Step::Hover { text, nth } => {
                let (point, _) = self.locate(text, *nth)?;
                self.move_to(point);
                Ok(format!("ponteiro em ({:.0}, {:.0})", point.x, point.y))
            }
            Step::Type(text) => self.type_text(text),
            Step::Clear => {
                let all = Key::Character("a".into());
                self.press(&all, Modifiers::COMMAND, None);
                if self.press(&Key::Named(Named::Backspace), Modifiers::empty(), None) {
                    Ok("campo limpo".to_string())
                } else {
                    Err("nada para limpar: nenhum campo de texto está focado".to_string())
                }
            }
            Step::Key(key, modifiers) => {
                let text = matches!(key, Key::Named(Named::Space)).then_some(" ");
                if self.press(key, *modifiers, text) {
                    Ok("tecla usada".to_string())
                } else {
                    Ok("tecla SEM EFEITO".to_string())
                }
            }
            Step::Scroll { over, dy } => self.scroll(over.as_deref(), *dy),
            Step::Expect(text) => self.locate(text, 1).map(|_| "presente".to_string()),
            Step::ExpectPart(part) => {
                let seen = self.visible_texts();
                match seen
                    .iter()
                    .find(|item| item.content.contains(part.as_str()))
                {
                    Some(item) => Ok(format!("presente em '{}'", item.content)),
                    None => Err(format!(
                        "nenhum texto contém '{part}'. Visíveis: {}",
                        listing(&seen)
                    )),
                }
            }
            Step::ExpectAbsent(text) => {
                if self
                    .visible_texts()
                    .iter()
                    .any(|seen| seen.content == *text)
                {
                    Err(format!("'{text}' não deveria estar na tela"))
                } else {
                    Ok("ausente".to_string())
                }
            }
            Step::Texts => Ok(listing(&self.visible_texts())),
            Step::Shot(_) => Ok("captura".to_string()),
            Step::Reopen => {
                // Soltar o shell grava o que está pendente, como ao fechar a janela.
                self.shell = None;
                self.open()?;
                Ok("app fechado e reaberto".to_string())
            }
        }
    }

    fn shoot(&mut self, path: &Path) -> Result<String, String> {
        let Some(shell) = &self.shell else {
            return Ok(String::new());
        };
        let base = self.theme.base();
        let mut ui = UserInterface::build(
            shell.view(),
            self.size,
            std::mem::take(&mut self.cache),
            &mut self.renderer,
        );
        let mut ignored = Vec::new();
        let _ = ui.update(
            &[Event::Window(
                window::Event::RedrawRequested(Instant::now()),
            )],
            self.cursor,
            &mut self.renderer,
            &mut clipboard::Null,
            &mut ignored,
        );
        ui.draw(
            &mut self.renderer,
            &self.theme,
            &Style {
                text_color: base.text_color,
            },
            self.cursor,
        );
        self.cache = ui.into_cache();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let pixels = Size::new(self.size.width as u32, self.size.height as u32);
        let rgba = Headless::screenshot(&mut self.renderer, pixels, 1.0, base.background_color);
        save_screenshot_png(&window::Screenshot::new(rgba, pixels, 1.0), path)?;
        Ok(path.display().to_string())
    }
}

fn listing(seen: &[Seen]) -> String {
    let items: Vec<String> = seen.iter().map(|s| format!("'{}'", s.content)).collect();
    items.join(", ")
}

fn slug(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run_steps(name: &str, steps: &str) -> Result<Report, String> {
        let out = std::env::temp_dir().join(format!("estudy-flow-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let spec = FlowSpec::parse(&format!(r#"{{"steps":{steps}}}"#))?;
        let report = run(&spec, &out);
        let _ = std::fs::remove_dir_all(&out);
        report
    }

    #[test]
    #[ignore = "precisa de adaptador wgpu (a CI não tem)"]
    fn missing_target_fails_and_stops_the_flow() -> Result<(), String> {
        let report = run_steps(
            "missing",
            r#"[{"click":"Botão que não existe"},{"shot":"depois"}]"#,
        )?;
        assert!(!report.ok);
        assert_eq!(report.steps.len(), 1);
        assert!(report.steps[0].detail.contains("alvo não encontrado"));
        Ok(())
    }

    #[test]
    #[ignore = "precisa de adaptador wgpu (a CI não tem)"]
    fn a_step_fails_when_the_app_logs_a_problem() -> Result<(), String> {
        let raw = r#"{"steps":[{"go":"loja"},{"click":"Fazer check-in · +5"}]}"#;
        let out = std::env::temp_dir().join(format!("estudy-flow-log-{}", std::process::id()));
        let spec = FlowSpec::parse(raw)?;
        let logbook = Logbook::start(&[]);
        let mut session = Session::new(&spec, &out)?;
        let refuse = "CREATE TRIGGER cheio BEFORE INSERT ON wallet_ledger
                      BEGIN SELECT RAISE(ABORT, 'disco cheio'); END";
        let conn = session.shell.as_ref().and_then(|shell| shell.conn.as_ref());
        conn.ok_or("sem banco")?
            .execute_batch(refuse)
            .map_err(|err| err.to_string())?;
        assert!(session.report(1, &spec.steps[0], &out, &logbook)?.ok);
        let report = session.report(2, &spec.steps[1], &out, &logbook)?;
        assert!(!report.ok);
        assert!(report.logs[0].contains("disco cheio"), "{:?}", report.logs);
        drop(session);
        let _ = std::fs::remove_dir_all(&out);
        Ok(())
    }
}
