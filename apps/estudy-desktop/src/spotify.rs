//! Sincronização da última música do Spotify (MPRIS D-Bus e oEmbed) e cache local de capas.

use estudy_storage::AppPaths;
use estudy_ui::SpotifyTrackInfo;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Debug, Serialize, Deserialize)]
struct StoredSpotifyTrack {
    title: String,
    artist: String,
    cover_url: Option<String>,
    track_url: Option<String>,
}

fn track_json_path(paths: &AppPaths) -> PathBuf {
    paths.db_path().with_file_name("last_spotify_track.json")
}

fn spotify_cover_path(paths: &AppPaths) -> PathBuf {
    paths.covers_cache_dir().join("last_spotify_cover.img")
}

/// Carrega a última faixa do Spotify persistida localmente, se existir.
pub fn load_saved_spotify_track(paths: &AppPaths) -> Option<SpotifyTrackInfo> {
    let raw = fs::read_to_string(track_json_path(paths)).ok()?;
    let stored: StoredSpotifyTrack = serde_json::from_str(&raw).ok()?;
    let cover_bytes = fs::read(spotify_cover_path(paths))
        .ok()
        .filter(|b| !b.is_empty());
    Some(SpotifyTrackInfo {
        title: stored.title,
        artist: stored.artist,
        cover_url: stored.cover_url,
        cover_bytes,
        track_url: stored.track_url,
    })
}

/// Persiste em disco a última faixa do Spotify e os bytes da capa.
pub fn save_spotify_track(paths: &AppPaths, track: &SpotifyTrackInfo) {
    let stored = StoredSpotifyTrack {
        title: track.title.clone(),
        artist: track.artist.clone(),
        cover_url: track.cover_url.clone(),
        track_url: track.track_url.clone(),
    };
    if let Ok(json) = serde_json::to_string_pretty(&stored) {
        let _ = fs::write(track_json_path(paths), json);
    }
    let cover_path = spotify_cover_path(paths);
    if let Some(bytes) = &track.cover_bytes
        && !bytes.is_empty()
    {
        let _ = fs::write(cover_path, bytes);
    } else {
        let _ = fs::remove_file(cover_path);
    }
}

/// Descobre o serviço MPRIS ativo no D-Bus (priorizando Spotify, mas aceitando qualquer player ativo).
fn discover_mpris_destination() -> Option<String> {
    let output = Command::new("dbus-send")
        .args([
            "--session",
            "--dest=org.freedesktop.DBus",
            "--type=method_call",
            "--print-reply",
            "/org/freedesktop/DBus",
            "org.freedesktop.DBus.ListNames",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut candidates: Vec<String> = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("string \"")
            && let Some(name) = rest.strip_suffix('"')
            && name.starts_with("org.mpris.MediaPlayer2.")
        {
            candidates.push(name.to_string());
        }
    }

    if let Some(spotify) = candidates
        .iter()
        .find(|n| n.eq_ignore_ascii_case("org.mpris.MediaPlayer2.spotify"))
    {
        return Some(spotify.clone());
    }
    candidates.into_iter().next()
}

/// Consulta o player MPRIS ativo no barramento D-Bus (`Spotify` ou outro compatível) e baixa a capa.
pub fn fetch_mpris_spotify_track() -> Result<SpotifyTrackInfo, String> {
    let dest = discover_mpris_destination()
        .unwrap_or_else(|| "org.mpris.MediaPlayer2.spotify".to_string());

    let output = Command::new("dbus-send")
        .args([
            "--print-reply",
            &format!("--dest={dest}"),
            "/org/mpris/MediaPlayer2",
            "org.freedesktop.DBus.Properties.Get",
            "string:org.mpris.MediaPlayer2.Player",
            "string:Metadata",
        ])
        .output()
        .map_err(|err| format!("Falha ao consultar D-Bus: {err}"))?;

    if !output.status.success() {
        return Err("Nenhum player MPRIS (ex.: Spotify) está ativo no momento.".to_string());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut info = parse_mpris_metadata(&stdout)
        .ok_or_else(|| "Nenhuma faixa ativa encontrada no player.".to_string())?;
    if let Some(url) = &info.cover_url {
        info.cover_bytes = fetch_url_bytes(url);
    }
    Ok(info)
}

/// Resolve título, autor e capa a partir de uma URL ou URI do Spotify via oEmbed.
pub fn fetch_spotify_oembed(raw_input: &str) -> Result<SpotifyTrackInfo, String> {
    let normalized = normalize_spotify_url(raw_input)
        .ok_or_else(|| "Informe um link válido do Spotify.".to_string())?;
    let endpoint = format!("https://open.spotify.com/oembed?url={normalized}");
    let output = Command::new("curl")
        .args(["-sL", "--fail", "--max-time", "5", &endpoint])
        .output()
        .map_err(|err| format!("Falha ao consultar Spotify: {err}"))?;

    if !output.status.success() {
        return Err("Não foi possível ler o link do Spotify.".to_string());
    }

    let payload: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|_| "Resposta inválida do Spotify oEmbed.".to_string())?;

    let raw_title = payload
        .get("title")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Link do Spotify sem título identificável.".to_string())?;

    let author_opt = payload
        .get("author_name")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let (title, artist) = if let Some(author) = author_opt {
        (raw_title.to_string(), author.to_string())
    } else if let Some((left, right)) = raw_title.split_once(" - ") {
        (left.trim().to_string(), right.trim().to_string())
    } else {
        (raw_title.to_string(), "Spotify".to_string())
    };

    let cover_url = payload
        .get("thumbnail_url")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let cover_bytes = cover_url.as_deref().and_then(fetch_url_bytes);

    Ok(SpotifyTrackInfo {
        title,
        artist,
        cover_url,
        cover_bytes,
        track_url: Some(normalized),
    })
}

/// Carrega a capa do livro do cache em disco ou baixa da URL fornecida salvando em cache.
pub fn load_or_fetch_book_cover(covers_dir: &Path, book_id: &str, url: &str) -> Option<Vec<u8>> {
    let safe_name: String = book_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let cache_path = covers_dir.join(format!("book_{safe_name}.img"));
    if let Ok(cached) = fs::read(&cache_path)
        && !cached.is_empty()
    {
        return Some(cached);
    }
    let bytes = fetch_url_bytes(url)?;
    if bytes.is_empty() {
        return None;
    }
    let _ = fs::create_dir_all(covers_dir);
    let _ = fs::write(cache_path, &bytes);
    Some(bytes)
}

/// Baixa bytes de uma URL `https://`/`http://` (via `curl`) ou lê arquivo `file://`.
pub fn fetch_url_bytes(url: &str) -> Option<Vec<u8>> {
    if let Some(local_path) = url.strip_prefix("file://") {
        return fs::read(local_path).ok().filter(|b| !b.is_empty());
    }
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return None;
    }
    let output = Command::new("curl")
        .args(["-sL", "--fail", "--max-time", "5", url])
        .output()
        .ok()?;
    if output.status.success() && !output.stdout.is_empty() {
        Some(output.stdout)
    } else {
        None
    }
}

fn normalize_spotify_url(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("spotify:") {
        let mut parts = rest.split(':');
        let kind = parts.next()?;
        let id = parts.next()?;
        if !kind.is_empty() && !id.is_empty() {
            return Some(format!("https://open.spotify.com/{kind}/{id}"));
        }
    }
    if trimmed.contains("open.spotify.com/") {
        let clean = trimmed.split('?').next().unwrap_or(trimmed);
        return Some(clean.to_string());
    }
    None
}

fn parse_mpris_metadata(raw: &str) -> Option<SpotifyTrackInfo> {
    let mut title: Option<String> = None;
    let mut artists: Vec<String> = Vec::new();
    let mut cover_url: Option<String> = None;
    let mut track_url: Option<String> = None;
    let mut active_key: Option<&str> = None;

    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("dict entry(") {
            active_key = None;
            continue;
        }
        if let Some(key) = extract_dbus_string(trimmed) {
            if active_key.is_none() {
                active_key = match key.as_str() {
                    "xesam:title" => Some("title"),
                    "xesam:artist" => Some("artist"),
                    "mpris:artUrl" => Some("artUrl"),
                    "xesam:url" => Some("url"),
                    _ => Some("other"),
                };
                continue;
            }
            match active_key {
                Some("title") if title.is_none() && !key.is_empty() => title = Some(key),
                Some("artist") if !key.is_empty() => artists.push(key),
                Some("artUrl") if cover_url.is_none() && !key.is_empty() => {
                    cover_url = Some(key);
                }
                Some("url") if track_url.is_none() && !key.is_empty() => {
                    track_url = Some(key);
                }
                _ => {}
            }
        } else if let Some(val) = extract_variant_string(trimmed) {
            match active_key {
                Some("title") if title.is_none() && !val.is_empty() => title = Some(val),
                Some("artUrl") if cover_url.is_none() && !val.is_empty() => {
                    cover_url = Some(val);
                }
                Some("url") if track_url.is_none() && !val.is_empty() => track_url = Some(val),
                _ => {}
            }
        }
    }

    let title = title?;
    let artist = if artists.is_empty() {
        "Spotify".to_string()
    } else {
        artists.join(", ")
    };

    Some(SpotifyTrackInfo {
        title,
        artist,
        cover_url,
        cover_bytes: None,
        track_url,
    })
}

fn extract_dbus_string(line: &str) -> Option<String> {
    let rest = line.strip_prefix("string \"")?;
    rest.strip_suffix('"').map(ToString::to_string)
}

fn extract_variant_string(line: &str) -> Option<String> {
    let rest = line.strip_prefix("variant")?.trim_start();
    extract_dbus_string(rest)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn should_parse_mpris_metadata_output_into_spotify_track() {
        let sample = r#"
method return time=1700000000.123 sender=:1.45 -> destination=:1.99 serial=2
   variant       array [
      dict entry(
         string "mpris:artUrl"
         variant             string "https://i.scdn.co/image/ab67616d0000b273"
      )
      dict entry(
         string "xesam:artist"
         variant             array [
               string "Nujabes"
               string "Uyama Hiroto"
            ]
      )
      dict entry(
         string "xesam:title"
         variant             string "Modal Soul"
      )
      dict entry(
         string "xesam:url"
         variant             string "https://open.spotify.com/track/12345"
      )
   ]
"#;
        let parsed = parse_mpris_metadata(sample).expect("metadata válido");
        assert_eq!(parsed.title, "Modal Soul");
        assert_eq!(parsed.artist, "Nujabes, Uyama Hiroto");
        assert_eq!(
            parsed.cover_url.as_deref(),
            Some("https://i.scdn.co/image/ab67616d0000b273")
        );
        assert_eq!(
            parsed.track_url.as_deref(),
            Some("https://open.spotify.com/track/12345")
        );
    }

    #[test]
    fn should_normalize_spotify_uri_and_share_link() {
        assert_eq!(
            normalize_spotify_url("spotify:track:4uLU6hMCjMI75M1A2tKUQC").as_deref(),
            Some("https://open.spotify.com/track/4uLU6hMCjMI75M1A2tKUQC")
        );
        assert_eq!(
            normalize_spotify_url("https://open.spotify.com/track/abc123?si=xyz").as_deref(),
            Some("https://open.spotify.com/track/abc123")
        );
        assert!(normalize_spotify_url("just some song name").is_none());
    }
}
