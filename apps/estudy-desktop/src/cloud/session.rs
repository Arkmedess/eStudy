//! O que dura de uma troca para a outra: o acesso ao Drive e o que ainda não subiu.

use std::time::{Duration, Instant};

use super::web::Refusal;

/// Acesso dado pelo Google, com validade.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub lasts: Duration,
}

/// Folga para o acesso não vencer no meio de uma troca.
const MARGIN: Duration = Duration::from_secs(120);

pub struct Session {
    token: Option<(String, Instant)>,
    /// Há mudança daqui que ainda não subiu. Ao abrir não se sabe, então confere.
    pub owes: bool,
}

impl Default for Session {
    fn default() -> Self {
        Self {
            token: None,
            owes: true,
        }
    }
}

impl Session {
    /// Acesso guardado, ou um novo quando ele venceu.
    pub fn token(
        &mut self,
        now: Instant,
        ask: impl FnOnce() -> Result<Token, Refusal>,
    ) -> Result<String, Refusal> {
        if let Some((text, until)) = &self.token
            && now < *until
        {
            return Ok(text.clone());
        }
        let fresh = ask()?;
        let until = now + fresh.lasts.saturating_sub(MARGIN);
        self.token = Some((fresh.text.clone(), until));
        Ok(fresh.text)
    }

    /// Esquece o acesso. Diz se havia um.
    pub fn drop_token(&mut self) -> bool {
        self.token.take().is_some()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    fn token(text: &str) -> Token {
        Token {
            text: text.to_string(),
            lasts: Duration::from_secs(3_600),
        }
    }

    #[test]
    fn one_token_serves_until_it_is_about_to_expire() {
        let mut session = Session::default();
        let start = Instant::now();
        let first = session.token(start, || Ok(token("um"))).unwrap();
        let reused = session.token(start + Duration::from_secs(3_000), || Ok(token("dois")));
        assert_eq!((first.as_str(), reused.unwrap().as_str()), ("um", "um"));
        let renewed = session.token(start + Duration::from_secs(3_500), || Ok(token("dois")));
        assert_eq!(renewed.unwrap(), "dois");
        assert!(session.drop_token() && !session.drop_token());
    }
}
