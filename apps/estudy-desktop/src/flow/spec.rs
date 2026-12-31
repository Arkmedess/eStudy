//! Formato do roteiro: JSON convertido em passos tipados antes de abrir o app.

use crate::screenshot_cli::parse_route;
use estudy_ui::AppRoute;
use iced::keyboard::{Key, Modifiers, key::Named};
use serde::Deserialize;

/// Roteiro completo.
#[derive(Debug, PartialEq)]
pub struct FlowSpec {
    pub size: (f32, f32),
    pub dark: bool,
    /// `true`: dados de exemplo em memória; `false`: banco temporário vazio.
    pub sample: bool,
    /// Trechos de avisos do registro que este roteiro provoca de propósito.
    pub allowed_logs: Vec<String>,
    pub steps: Vec<Step>,
}

/// Uma ação ou verificação de quem usa o app.
#[derive(Debug, PartialEq)]
pub enum Step {
    Click {
        text: String,
        nth: usize,
    },
    ClickAt {
        x: f32,
        y: f32,
    },
    /// Segura um texto e solta sobre outro.
    Drag {
        text: String,
        to: String,
    },
    /// Abre uma tela direto pelo nome usado em `--route`.
    Go(AppRoute),
    /// Faz o tempo do Foco correr, em segundos.
    Advance(u32),
    Hover {
        text: String,
        nth: usize,
    },
    Type(String),
    /// Seleciona tudo no campo focado e apaga.
    Clear,
    Key(Key, Modifiers),
    /// Roda a rolagem sobre um texto (ou o centro da janela); `dy` positivo desce.
    Scroll {
        over: Option<String>,
        dy: f32,
    },
    Expect(String),
    /// Algum texto visível contém este trecho.
    ExpectPart(String),
    ExpectAbsent(String),
    /// Lista os textos visíveis no relatório.
    Texts,
    /// Só captura, com um nome para achar depois.
    Shot(String),
    /// Fecha o app e abre de novo sobre o mesmo banco temporário.
    Reopen,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSpec {
    #[serde(default)]
    size: Option<(f32, f32)>,
    #[serde(default)]
    dark: bool,
    #[serde(default)]
    sample: bool,
    #[serde(default)]
    allowed_logs: Vec<String>,
    /// Frase para quem lê o roteiro; o robô ignora.
    #[serde(default, rename = "about")]
    _about: Option<String>,
    steps: Vec<RawStep>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields, default)]
struct RawStep {
    click: Option<String>,
    click_at: Option<(f32, f32)>,
    drag: Option<String>,
    to: Option<String>,
    go: Option<String>,
    advance: Option<u32>,
    hover: Option<String>,
    nth: Option<usize>,
    #[serde(rename = "type")]
    text: Option<String>,
    clear: Option<bool>,
    key: Option<String>,
    scroll: Option<f32>,
    over: Option<String>,
    expect: Option<String>,
    expect_part: Option<String>,
    expect_absent: Option<String>,
    texts: Option<bool>,
    shot: Option<String>,
    reopen: Option<bool>,
}

impl FlowSpec {
    pub fn parse(raw: &str) -> Result<Self, String> {
        let spec: RawSpec =
            serde_json::from_str(raw).map_err(|err| format!("roteiro inválido: {err}"))?;
        let steps = spec
            .steps
            .into_iter()
            .enumerate()
            .map(|(index, step)| {
                step.into_step()
                    .map_err(|err| format!("passo {}: {err}", index + 1))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            size: spec.size.unwrap_or((1366.0, 768.0)),
            dark: spec.dark,
            sample: spec.sample,
            allowed_logs: spec.allowed_logs,
            steps,
        })
    }
}

impl RawStep {
    fn into_step(self) -> Result<Step, String> {
        let nth = self.nth.unwrap_or(1).max(1);
        let mut found = Vec::new();
        found.extend(self.click.map(|text| Step::Click { text, nth }));
        found.extend(self.click_at.map(|(x, y)| Step::ClickAt { x, y }));
        if let Some(text) = self.drag {
            let to = self.to.ok_or("`drag` precisa de `to`")?;
            found.push(Step::Drag { text, to });
        }
        if let Some(name) = self.go {
            let route = parse_route(&name).ok_or_else(|| format!("tela desconhecida: '{name}'"))?;
            found.push(Step::Go(route));
        }
        found.extend(self.advance.map(Step::Advance));
        found.extend(self.hover.map(|text| Step::Hover { text, nth }));
        found.extend(self.text.map(Step::Type));
        found.extend(self.clear.map(|_| Step::Clear));
        if let Some(name) = self.key {
            let (key, modifiers) = parse_key(&name)?;
            found.push(Step::Key(key, modifiers));
        }
        let over = self.over;
        found.extend(self.scroll.map(|dy| Step::Scroll { over, dy }));
        found.extend(self.expect.map(Step::Expect));
        found.extend(self.expect_part.map(Step::ExpectPart));
        found.extend(self.expect_absent.map(Step::ExpectAbsent));
        found.extend(self.texts.map(|_| Step::Texts));
        found.extend(self.shot.map(Step::Shot));
        found.extend(self.reopen.map(|_| Step::Reopen));
        match (found.pop(), found.is_empty()) {
            (Some(step), true) => Ok(step),
            _ => Err("cada passo precisa de exatamente uma ação".to_string()),
        }
    }
}

/// `enter`, `escape`, `ctrl+k`, `ctrl+6`, `a`...
fn parse_key(name: &str) -> Result<(Key, Modifiers), String> {
    let mut modifiers = Modifiers::empty();
    let mut parts: Vec<&str> = name.split('+').collect();
    let last = parts.pop().unwrap_or_default();
    for part in parts {
        modifiers |= match part.to_ascii_lowercase().as_str() {
            "ctrl" => Modifiers::COMMAND,
            "shift" => Modifiers::SHIFT,
            "alt" => Modifiers::ALT,
            other => return Err(format!("modificador desconhecido: '{other}'")),
        };
    }
    let named = match last.to_ascii_lowercase().as_str() {
        "enter" => Named::Enter,
        "escape" | "esc" => Named::Escape,
        "tab" => Named::Tab,
        "backspace" => Named::Backspace,
        "delete" => Named::Delete,
        "space" => Named::Space,
        "up" => Named::ArrowUp,
        "down" => Named::ArrowDown,
        "left" => Named::ArrowLeft,
        "right" => Named::ArrowRight,
        single if single.chars().count() == 1 => {
            return Ok((Key::Character(single.into()), modifiers));
        }
        other => return Err(format!("tecla desconhecida: '{other}'")),
    };
    Ok((Key::Named(named), modifiers))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_each_step_with_its_options() {
        let spec = FlowSpec::parse(
            r#"{"steps":[{"click":"Salvar","nth":2},{"type":"Cálculo"},{"key":"ctrl+k"}]}"#,
        );
        let expected = vec![
            Step::Click {
                text: "Salvar".to_string(),
                nth: 2,
            },
            Step::Type("Cálculo".to_string()),
            Step::Key(Key::Character("k".into()), Modifiers::COMMAND),
        ];
        assert_eq!(spec.map(|spec| spec.steps), Ok(expected));
    }

    #[test]
    fn rejects_step_without_exactly_one_action_and_says_which() {
        for raw in [
            r#"{"steps":[{}]}"#,
            r#"{"steps":[{"click":"a","type":"b"}]}"#,
        ] {
            let error = FlowSpec::parse(raw).err().unwrap_or_default();
            assert!(error.starts_with("passo 1:"), "{error}");
        }
    }

    #[test]
    fn rejects_unknown_fields_and_keys() {
        assert!(FlowSpec::parse(r#"{"steps":[{"clik":"a"}]}"#).is_err());
        assert!(FlowSpec::parse(r#"{"steps":[{"key":"f13x"}]}"#).is_err());
    }
}
