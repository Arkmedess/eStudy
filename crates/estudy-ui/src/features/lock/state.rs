//! O que a pessoa está digitando e para quê. Quem confere a senha é o app hospedeiro.

use std::fmt;

/// Texto digitado que nunca aparece em registros.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// Guarda o que foi digitado.
    #[must_use]
    pub const fn new(text: String) -> Self {
        Self(text)
    }

    /// O texto, para conferir a senha ou mostrar no campo mascarado.
    #[must_use]
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(…)")
    }
}

/// Para que a senha está sendo pedida.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockPrompt {
    /// Abrir o app bloqueado.
    Open,
    /// Cadastrar a primeira senha.
    Create,
    /// Trocar a senha.
    Change,
    /// Ficar sem senha.
    Remove,
    /// Deixar agentes criarem e mudarem itens.
    AllowWrites,
    /// Mostrar os valores de Finanças.
    RevealValues,
}

/// Campos das janelas de senha.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LockField {
    /// Senha atual.
    Current,
    /// Senha nova.
    New,
    /// Senha nova, de novo.
    Again,
}

impl LockPrompt {
    /// Campos pedidos, em ordem.
    #[must_use]
    pub const fn fields(self) -> &'static [LockField] {
        match self {
            Self::Create => &[LockField::New, LockField::Again],
            Self::Change => &[LockField::Current, LockField::New, LockField::Again],
            Self::Open | Self::Remove | Self::AllowWrites | Self::RevealValues => {
                &[LockField::Current]
            }
        }
    }
}

impl LockField {
    /// Identificador do campo na tela, para receber o cursor.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Current => "lock-current",
            Self::New => "lock-new",
            Self::Again => "lock-again",
        }
    }
}

/// Resposta de quem conferiu a senha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockAnswer {
    /// Conferiu e o pedido foi feito.
    Accepted,
    /// Senha errada.
    Wrong,
    /// Não deu para concluir; o texto explica.
    Failed(String),
}

/// Pedido à espera do app hospedeiro.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockRequest {
    /// Para quê.
    pub prompt: LockPrompt,
    /// Senha atual digitada.
    pub current: Secret,
    /// Senha nova, ao criar ou trocar.
    pub new: Secret,
}

/// Mensagens da senha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LockMessage {
    /// Bloqueia agora; sem senha cadastrada, oferece criar uma.
    Lock,
    /// Abre a janela para este fim.
    Ask(LockPrompt),
    /// Fecha a janela sem mudar nada.
    Cancel,
    /// Texto de um campo.
    Typed(LockField, Secret),
    /// `Enter`: vai ao próximo campo ou confirma no último.
    Submit(LockField),
    /// Confirma.
    Confirm,
    /// Resposta à conferência.
    Answered(LockAnswer),
}

/// Estado da senha.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LockState {
    /// Há senha cadastrada.
    pub has_password: bool,
    /// Janela aberta; [`LockPrompt::Open`] cobre o app inteiro.
    pub prompt: Option<LockPrompt>,
    /// O que deu errado na última tentativa.
    pub problem: Option<String>,
    current: Secret,
    new: Secret,
    again: Secret,
    request: Option<LockRequest>,
    focus: Option<LockField>,
}

impl LockState {
    /// O app está coberto pela tela de bloqueio.
    #[must_use]
    pub fn is_locked(&self) -> bool {
        self.prompt == Some(LockPrompt::Open)
    }

    /// Pedido para o app hospedeiro, uma vez só.
    pub fn take_request(&mut self) -> Option<LockRequest> {
        self.request.take()
    }

    /// Campo que deve receber o cursor, uma vez só.
    pub fn take_focus(&mut self) -> Option<LockField> {
        self.focus.take()
    }

    pub(crate) fn typed(&self, field: LockField) -> &str {
        match field {
            LockField::Current => self.current.reveal(),
            LockField::New => self.new.reveal(),
            LockField::Again => self.again.reveal(),
        }
    }

    /// Aplica a mensagem; devolve o que acabou de ser liberado.
    pub(crate) fn update(&mut self, message: LockMessage) -> Option<LockPrompt> {
        match message {
            LockMessage::Lock if self.has_password => self.open(LockPrompt::Open),
            LockMessage::Lock => self.open(LockPrompt::Create),
            // A tela de bloqueio só sai com a senha.
            _ if self.is_locked()
                && matches!(message, LockMessage::Ask(_) | LockMessage::Cancel) => {}
            LockMessage::Ask(prompt) => self.open(prompt),
            LockMessage::Cancel => self.close(),
            LockMessage::Typed(field, text) => {
                self.problem = None;
                match field {
                    LockField::Current => self.current = text,
                    LockField::New => self.new = text,
                    LockField::Again => self.again = text,
                }
            }
            LockMessage::Submit(field) => match self.after(field) {
                Some(next) => self.focus = Some(next),
                None => self.confirm(),
            },
            LockMessage::Confirm => self.confirm(),
            LockMessage::Answered(answer) => return self.answer(answer),
        }
        None
    }

    fn after(&self, field: LockField) -> Option<LockField> {
        let fields = self.prompt?.fields();
        let at = fields.iter().position(|item| *item == field)?;
        fields.get(at + 1).copied()
    }

    fn open(&mut self, prompt: LockPrompt) {
        self.close();
        self.prompt = Some(prompt);
        self.focus = prompt.fields().first().copied();
    }

    fn close(&mut self) {
        *self = Self {
            has_password: self.has_password,
            ..Self::default()
        };
    }

    fn confirm(&mut self) {
        let Some(prompt) = self.prompt else {
            return;
        };
        let fields = prompt.fields();
        if let Some(empty) = fields.iter().find(|field| self.typed(**field).is_empty()) {
            self.focus = Some(*empty);
            return;
        }
        if self.new != self.again {
            self.problem = Some("As duas senhas novas estão diferentes.".to_string());
            self.again = Secret::default();
            self.focus = Some(LockField::Again);
            return;
        }
        self.request = Some(LockRequest {
            prompt,
            current: self.current.clone(),
            new: self.new.clone(),
        });
    }

    fn answer(&mut self, answer: LockAnswer) -> Option<LockPrompt> {
        let prompt = self.prompt?;
        match answer {
            LockAnswer::Accepted => {
                self.has_password = prompt != LockPrompt::Remove;
                self.close();
                return Some(prompt);
            }
            LockAnswer::Wrong => {
                self.problem = Some("Senha errada.".to_string());
                self.current = Secret::default();
                self.focus = Some(LockField::Current);
            }
            LockAnswer::Failed(why) => self.problem = Some(why),
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typed(field: LockField, text: &str) -> LockMessage {
        LockMessage::Typed(field, Secret::new(text.to_string()))
    }

    #[test]
    fn only_the_password_leaves_the_lock_screen() {
        let mut lock = LockState {
            has_password: true,
            ..LockState::default()
        };
        lock.update(LockMessage::Lock);
        for message in [
            LockMessage::Cancel,
            LockMessage::Ask(LockPrompt::Create),
            LockMessage::Confirm,
        ] {
            lock.update(message);
            assert!(lock.is_locked());
        }
        assert_eq!(lock.take_request(), None);
        lock.update(typed(LockField::Current, "errada"));
        lock.update(LockMessage::Submit(LockField::Current));
        assert!(lock.take_request().is_some());
        lock.update(LockMessage::Answered(LockAnswer::Wrong));
        assert!(lock.is_locked() && lock.problem.is_some());
        assert_eq!(lock.typed(LockField::Current), "");
        let opened = lock.update(LockMessage::Answered(LockAnswer::Accepted));
        assert_eq!(opened, Some(LockPrompt::Open));
        assert!(!lock.is_locked() && lock.has_password);
    }

    #[test]
    fn a_new_password_has_to_be_typed_twice() {
        let mut lock = LockState::default();
        lock.update(LockMessage::Lock);
        assert_eq!(lock.prompt, Some(LockPrompt::Create));
        lock.update(typed(LockField::New, "abacate"));
        lock.update(LockMessage::Submit(LockField::New));
        assert_eq!(lock.take_focus(), Some(LockField::Again));
        lock.update(typed(LockField::Again, "abacaxi"));
        lock.update(LockMessage::Confirm);
        assert_eq!(lock.take_request(), None);
        lock.update(typed(LockField::Again, "abacate"));
        lock.update(LockMessage::Confirm);
        assert_eq!(
            lock.take_request().map(|r| r.prompt),
            Some(LockPrompt::Create)
        );
    }

    #[test]
    fn what_was_typed_never_reaches_a_log() {
        let message = typed(LockField::Current, "abacate");
        assert!(!format!("{message:?}").contains("abacate"));
    }
}
