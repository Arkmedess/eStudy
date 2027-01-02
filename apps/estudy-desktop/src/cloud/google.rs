//! Entrada na conta Google pelo navegador, sem que o app veja a senha.
//!
//! O navegador volta para um endereço deste computador com um código, trocado aqui por uma
//! autorização que alcança só a pasta do eStudy (`drive.appdata`).

use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{TcpListener, TcpStream};
use std::path::Path;
use std::time::{Duration, Instant};

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use estudy_app::write_private;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest as _, Sha256};

use super::session::Token;
use super::web::{Refusal, Request, send};

const SIGN_IN: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const TOKENS: &str = "https://oauth2.googleapis.com/token";
const SCOPE: &str = "https://www.googleapis.com/auth/drive.appdata";
/// Tempo para a pessoa escolher a conta.
const PATIENCE: Duration = Duration::from_secs(300);

/// Cadastro do eStudy no Google. Vem da compilação do pacote ou de um arquivo de quem compila.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Client {
    pub client_id: String,
    /// Em programas de computador, o Google não o trata como segredo.
    pub client_secret: String,
}

impl Client {
    pub fn find(config_dir: &Path) -> Option<Self> {
        let built = match (
            option_env!("ESTUDY_GOOGLE_CLIENT_ID").unwrap_or_default(),
            option_env!("ESTUDY_GOOGLE_CLIENT_SECRET").unwrap_or_default(),
        ) {
            ("", _) => None,
            (id, secret) => Some(Self {
                client_id: id.to_string(),
                client_secret: secret.to_string(),
            }),
        };
        built.or_else(|| {
            let raw = std::fs::read(config_dir.join("google-client.json")).ok()?;
            let raw: Value = serde_json::from_slice(&raw).ok()?;
            // O arquivo baixado do Google Cloud põe tudo dentro de `installed`.
            let inner = raw.get("installed").unwrap_or(&raw).clone();
            serde_json::from_value(inner).ok()
        })
    }
}

/// Autorização guardada neste computador.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    refresh_token: String,
}

impl Account {
    pub fn load(file: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(file).ok()?).ok()
    }

    pub fn save(&self, file: &Path) -> Result<(), String> {
        let raw = serde_json::to_vec(self).map_err(|err| err.to_string())?;
        write_private(file, &raw).map_err(|err| err.to_string())
    }

    /// Acesso ao Drive, que costuma valer uma hora.
    pub fn token(&self, client: &Client) -> Result<Token, Refusal> {
        let answer = tokens(&[
            ("grant_type", "refresh_token"),
            ("refresh_token", &self.refresh_token),
            ("client_id", &client.client_id),
            ("client_secret", &client.client_secret),
        ])
        // 400 aqui é autorização retirada ou vencida.
        .map_err(|refusal| match refusal {
            Refusal::Status(400) => Refusal::SignedOut,
            other => other,
        })?;
        Ok(Token {
            text: text(&answer, "access_token").ok_or(Refusal::Offline)?,
            lasts: Duration::from_secs(answer["expires_in"].as_u64().unwrap_or(0)),
        })
    }
}

fn tokens(form: &[(&str, &str)]) -> Result<Value, Refusal> {
    let answer = send(&Request {
        method: "POST",
        url: TOKENS,
        form,
        ..Request::default()
    })?;
    serde_json::from_slice(&answer).map_err(|_| Refusal::Offline)
}

fn text(answer: &Value, key: &str) -> Option<String> {
    answer[key].as_str().map(str::to_string)
}

fn random_text() -> String {
    let bytes: Vec<u8> = [
        uuid::Uuid::new_v4(),
        uuid::Uuid::new_v4(),
        uuid::Uuid::new_v4(),
    ]
    .iter()
    .flat_map(|id| *id.as_bytes())
    .collect();
    URL_SAFE_NO_PAD.encode(bytes)
}

fn encoded(text: &str) -> String {
    use std::fmt::Write as _;
    text.bytes().fold(String::new(), |mut out, byte| {
        if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
            out.push(char::from(byte));
        } else {
            let _ = write!(out, "%{byte:02X}");
        }
        out
    })
}

fn sign_in_url(client: &Client, back: &str, state: &str, verifier: &str) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let fields = [
        ("client_id", client.client_id.as_str()),
        ("redirect_uri", back),
        ("response_type", "code"),
        ("scope", SCOPE),
        ("state", state),
        ("code_challenge", &challenge),
        ("code_challenge_method", "S256"),
        ("access_type", "offline"),
        ("prompt", "consent"),
    ];
    let fields: Vec<String> = fields
        .iter()
        .map(|(name, value)| format!("{name}={}", encoded(value)))
        .collect();
    format!("{SIGN_IN}?{}", fields.join("&"))
}

/// Abre o navegador, espera a escolha da conta e troca o código pela autorização.
pub fn sign_in(client: &Client, open: impl Fn(&str) -> bool) -> Result<Account, String> {
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|err| err.to_string())?;
    let port = listener.local_addr().map_err(|err| err.to_string())?.port();
    let back = format!("http://127.0.0.1:{port}");
    let (state, verifier) = (random_text(), random_text());
    if !open(&sign_in_url(client, &back, &state, &verifier)) {
        return Err("Não consegui abrir o navegador.".to_string());
    }
    let code = wait_code(&listener, &state, Instant::now() + PATIENCE)?;
    let answer = tokens(&[
        ("grant_type", "authorization_code"),
        ("code", &code),
        ("redirect_uri", &back),
        ("code_verifier", &verifier),
        ("client_id", &client.client_id),
        ("client_secret", &client.client_secret),
    ])
    .map_err(|refusal| refusal.to_string())?;
    let refresh_token =
        text(&answer, "refresh_token").ok_or("O Google não liberou o acesso. Tente de novo.")?;
    Ok(Account { refresh_token })
}

/// O navegador pode pedir outras coisas (o ícone da página) antes ou depois da resposta.
fn wait_code(listener: &TcpListener, state: &str, until: Instant) -> Result<String, String> {
    listener
        .set_nonblocking(true)
        .map_err(|err| err.to_string())?;
    while Instant::now() < until {
        let Ok((stream, _)) = listener.accept() else {
            std::thread::sleep(Duration::from_millis(150));
            continue;
        };
        if let Some(answer) = hear(stream, state) {
            return answer;
        }
    }
    Err("O navegador não respondeu a tempo. Tente de novo.".to_string())
}

fn hear(mut stream: TcpStream, state: &str) -> Option<Result<String, String>> {
    stream.set_nonblocking(false).ok()?;
    stream.set_read_timeout(Some(Duration::from_secs(3))).ok()?;
    let mut head = String::new();
    BufReader::new(stream.try_clone().ok()?)
        .read_line(&mut head)
        .ok()?;
    let answer = parse_answer(&head, state);
    let words = match &answer {
        Some(Ok(_)) => "Pronto. Pode voltar ao eStudy.",
        Some(Err(_)) => "O acesso não foi liberado. Volte ao eStudy para tentar de novo.",
        None => "",
    };
    let page = format!("<!doctype html><meta charset=\"utf-8\"><title>eStudy</title><p>{words}");
    let _ = write!(
        stream,
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}",
        page.len()
    );
    answer
}

fn parse_answer(head: &str, state: &str) -> Option<Result<String, String>> {
    let query = head.split(' ').nth(1)?.split_once('?')?.1;
    let field = |name: &str| {
        query
            .split('&')
            .filter_map(|pair| pair.split_once('='))
            .find(|(key, _)| *key == name)
            .map(|(_, value)| value)
    };
    // Outra página aberta não pode entregar um código que não foi pedido aqui.
    (field("state")? == state).then_some(())?;
    Some(field("code").map_or_else(
        || Err("O acesso não foi liberado.".to_string()),
        |code| Ok(decoded(code)),
    ))
}

fn decoded(text: &str) -> String {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text.as_bytes();
    while let Some((&first, after)) = rest.split_first() {
        let hex = (first == b'%')
            .then(|| after.get(..2))
            .flatten()
            .and_then(|pair| hex::decode(pair).ok());
        if let Some(byte) = hex {
            bytes.extend(byte);
            rest = &after[2..];
        } else {
            bytes.push(first);
            rest = after;
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn only_the_answer_to_this_request_counts() {
        let good = "GET /?state=abc&code=4%2F0Ab HTTP/1.1";
        assert_eq!(parse_answer(good, "abc"), Some(Ok("4/0Ab".to_string())));
        assert_eq!(parse_answer(good, "outro"), None);
        assert_eq!(parse_answer("GET /favicon.ico HTTP/1.1", "abc"), None);
        let denied = "GET /?state=abc&error=access_denied HTTP/1.1";
        assert!(parse_answer(denied, "abc").unwrap().is_err());
    }

    #[test]
    fn the_browser_brings_the_code_back() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let browser = std::thread::spawn(move || {
            for path in ["/favicon.ico", "/?code=c1&state=s1"] {
                let mut page = TcpStream::connect(address).unwrap();
                write!(page, "GET {path} HTTP/1.1\r\n\r\n").unwrap();
                let _ = std::io::read_to_string(page);
            }
        });
        let until = Instant::now() + Duration::from_secs(10);
        assert_eq!(wait_code(&listener, "s1", until), Ok("c1".to_string()));
        browser.join().unwrap();
    }

    #[test]
    fn the_address_asks_only_for_the_app_folder() {
        let client = Client {
            client_id: "id".to_string(),
            client_secret: "segredo".to_string(),
        };
        let url = sign_in_url(&client, "http://127.0.0.1:1", "s", "v");
        assert!(url.contains("scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fdrive.appdata&"));
        assert!(!url.contains("segredo") && !url.contains("code_verifier"));
    }
}
