//! A pasta que o Google Drive guarda só para o eStudy, invisível na lista de arquivos da pessoa.

use std::path::Path;

use estudy_app::{RemoteFile, write_private};
use serde_json::{Value, json};

use super::web::{Refusal, Request, send};

const FILES: &str = "https://www.googleapis.com/drive/v3/files";
const UPLOADS: &str = "https://www.googleapis.com/upload/drive/v3/files";

/// Acesso aberto por alguns minutos.
pub struct Drive<'a> {
    token: String,
    /// Pasta privada para o corpo dos envios.
    scratch: &'a Path,
    files: String,
    uploads: String,
}

impl<'a> Drive<'a> {
    pub fn new(token: String, scratch: &'a Path) -> Self {
        Self {
            token,
            scratch,
            files: FILES.to_string(),
            uploads: UPLOADS.to_string(),
        }
    }

    /// Arquivos da pasta. Um envio interrompido deixa arquivo vazio, que não conta.
    pub fn list(&self) -> Result<Vec<RemoteFile>, Refusal> {
        let url = format!(
            "{}?spaces=appDataFolder&pageSize=100&fields=files(id,name,size,md5Checksum,createdTime)",
            self.files
        );
        let answer = self.get(&url)?;
        let answer: Value = serde_json::from_slice(&answer).map_err(|_| Refusal::Offline)?;
        Ok(answer["files"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(remote_file)
            .collect())
    }

    pub fn download(&self, id: &str) -> Result<Vec<u8>, Refusal> {
        self.get(&format!("{}/{id}?alt=media", self.files))
    }

    /// Troca o arquivo deste aparelho, criando-o na primeira vez.
    pub fn upload(&self, id: Option<&str>, name: &str, content: &[u8]) -> Result<(), Refusal> {
        let id = match id {
            Some(id) => id.to_string(),
            None => self.create(name)?,
        };
        let url = format!("{}/{id}?uploadType=media", self.uploads);
        self.write("PATCH", &url, "application/octet-stream", content)
            .map(|_| ())
    }

    fn create(&self, name: &str) -> Result<String, Refusal> {
        let about = json!({ "name": name, "parents": ["appDataFolder"] }).to_string();
        let answer = self.write("POST", &self.files, "application/json", about.as_bytes())?;
        serde_json::from_slice::<Value>(&answer)
            .ok()
            .and_then(|answer| answer["id"].as_str().map(str::to_string))
            .ok_or(Refusal::Offline)
    }

    fn get(&self, url: &str) -> Result<Vec<u8>, Refusal> {
        send(&Request {
            method: "GET",
            url,
            token: Some(&self.token),
            ..Request::default()
        })
    }

    fn write(
        &self,
        method: &str,
        url: &str,
        kind: &str,
        content: &[u8],
    ) -> Result<Vec<u8>, Refusal> {
        let body = self.scratch.join("envio.bin");
        write_private(&body, content).map_err(|_| Refusal::Offline)?;
        let answer = send(&Request {
            method,
            url,
            token: Some(&self.token),
            body: Some((kind, &body)),
            ..Request::default()
        });
        let _ = std::fs::remove_file(&body);
        answer
    }
}

fn remote_file(raw: &Value) -> Option<RemoteFile> {
    let text = |key: &str| raw[key].as_str().map(str::to_string);
    (raw["size"].as_str() != Some("0")).then_some(())?;
    Some(RemoteFile {
        id: text("id")?,
        name: text("name")?,
        version: text("md5Checksum")?,
        created: text("createdTime").unwrap_or_default(),
    })
}

/// Um Drive de mentira neste computador, para os testes.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) mod fake {
    use std::collections::BTreeMap;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::{Arc, Mutex};

    use sha2::{Digest, Sha256};

    use super::Drive;

    /// Nome e conteúdo por identificador.
    type Files = Arc<Mutex<BTreeMap<String, (String, Vec<u8>)>>>;

    pub struct Server {
        address: String,
        pub files: Files,
        /// Pedidos atendidos, como `GET` e `PATCH`.
        pub asked: Arc<Mutex<Vec<String>>>,
    }

    impl Server {
        pub fn start() -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = format!("http://{}", listener.local_addr().unwrap());
            let files = Files::default();
            let asked = Arc::<Mutex<Vec<String>>>::default();
            let (shared, noted) = (Arc::clone(&files), Arc::clone(&asked));
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    answer(stream, &shared, &noted);
                }
            });
            Self {
                address,
                files,
                asked,
            }
        }

        pub fn drive<'a>(&self, scratch: &'a std::path::Path) -> Drive<'a> {
            Drive {
                token: "certo".to_string(),
                scratch,
                files: format!("{}/files", self.address),
                uploads: format!("{}/files", self.address),
            }
        }
    }

    fn answer(mut stream: TcpStream, files: &Files, asked: &Mutex<Vec<String>>) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let (mut head, mut length, mut allowed) = (String::new(), 0, false);
        reader.read_line(&mut head).unwrap();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let line = line.trim().to_ascii_lowercase();
            if line.is_empty() {
                break;
            }
            if let Some(size) = line.strip_prefix("content-length: ") {
                length = size.parse().unwrap();
            }
            allowed |= line == "authorization: bearer certo";
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let mut parts = head.split(' ');
        let (method, path) = (parts.next().unwrap(), parts.next().unwrap());
        asked.lock().unwrap().push(method.to_string());
        let id = path
            .strip_prefix("/files/")
            .map(|rest| rest.split('?').next().unwrap().to_string());
        let mut files = files.lock().unwrap();
        let (code, content) = match (method, id) {
            _ if !allowed => (401, Vec::new()),
            ("GET", None) => (200, listing(&files).into_bytes()),
            ("GET", Some(id)) => (200, files[&id].1.clone()),
            ("POST", None) => {
                let about: serde_json::Value = serde_json::from_slice(&body).unwrap();
                assert_eq!(about["parents"][0], "appDataFolder");
                // Cresce sempre: também é a hora de nascimento na listagem.
                let last = files.keys().next_back();
                let last = last.map_or(0, |id| id[2..].parse::<u32>().unwrap());
                let id = format!("id{:03}", last + 1);
                let name = about["name"].as_str().unwrap().to_string();
                files.insert(id.clone(), (name, Vec::new()));
                (200, format!("{{\"id\":\"{id}\"}}").into_bytes())
            }
            ("PATCH", Some(id)) => {
                files.get_mut(&id).unwrap().1 = body;
                (200, b"{}".to_vec())
            }
            _ => (404, Vec::new()),
        };
        let head = format!(
            "HTTP/1.1 {code} x\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            content.len()
        );
        stream.write_all(head.as_bytes()).unwrap();
        stream.write_all(&content).unwrap();
    }

    fn listing(files: &BTreeMap<String, (String, Vec<u8>)>) -> String {
        let files: Vec<serde_json::Value> = files
            .iter()
            .map(|(id, (name, content))| {
                serde_json::json!({
                    "id": id,
                    "name": name,
                    "size": content.len().to_string(),
                    "md5Checksum": hex::encode(Sha256::digest(content)),
                    "createdTime": id,
                })
            })
            .collect();
        serde_json::json!({ "files": files }).to_string()
    }
}
