//! Capas dos livros: procura na Open Library, guarda reduzidas e reaproveita do disco.
//!
//! Só o título, o autor ou o código do livro saem do computador.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use chrono::NaiveDate;
use estudy_domain::{CoverCandidate, CoverQuery, CoverRef, best_cover};
use estudy_ui::{CoverBatch, CoverJob, CoverOption, CoverOutcome};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use serde_json::Value;

/// Livros procurados na rede por rodada; o resultado aparece aos poucos.
const BATCH: usize = 6;
/// Buscas ao mesmo tempo.
const PARALLEL: usize = 3;
/// Largura guardada: nítida na maior capa da tela, com cerca de 19 KB por livro.
const WIDTH: u32 = 240;
const QUALITY: u8 = 80;
/// Menor que isto é um quadradinho de "sem imagem".
const SMALLEST: u32 = 40;
/// Dias até procurar de novo um livro que não tinha capa.
const RETRY_DAYS: i64 = 30;
const MISSES: &str = "sem_capa.json";
/// Capas oferecidas na troca manual.
const OPTIONS: usize = 10;

/// Por que um endereço não trouxe nada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    /// Não existe.
    Missing,
    /// Sem rede, servidor fora ou limite de pedidos atingido.
    Unreachable,
}

type Fetched<T> = Result<T, Refused>;
/// Como buscar um endereço, com os campos da consulta; trocado nos testes.
type Get<'a> = &'a (dyn Fn(&str, &[(&str, &str)]) -> Fetched<Vec<u8>> + Sync);

/// Busca com o `curl`, sem identificar a pessoa nem o app.
pub fn curl(url: &str, fields: &[(&str, &str)]) -> Fetched<Vec<u8>> {
    let mut command = Command::new("curl");
    command.args(["-sGL", "--proto", "=https", "--proto-redir", "=https"]);
    command.args(["--max-time", "10", "--max-filesize", "5000000"]);
    // O código da resposta vai nos três últimos bytes.
    command.args(["-w", "%{http_code}"]);
    for (name, value) in fields {
        command
            .arg("--data-urlencode")
            .arg(format!("{name}={value}"));
    }
    let output = command
        .arg(url)
        .output()
        .map_err(|_| Refused::Unreachable)?;
    let mut body = output.stdout;
    let code = body.split_off(body.len().saturating_sub(3));
    match code.as_slice() {
        b"200" if output.status.success() && !body.is_empty() => Ok(body),
        b"404" => Err(Refused::Missing),
        _ => Err(Refused::Unreachable),
    }
}

/// Atende os pedidos: primeiro tudo que já está no disco; depois, alguns pela rede.
pub fn resolve(
    dir: &Path,
    jobs: Vec<CoverJob>,
    online: bool,
    today: NaiveDate,
    get: Get<'_>,
) -> CoverBatch {
    let mut misses = read_misses(dir);
    let (mut outcomes, mut waiting) = (Vec::new(), Vec::new());
    for job in jobs {
        let file = job.cover.as_ref().map(|cover| path_of(dir, cover));
        let file = file.filter(|path| path.is_file());
        let recent_miss = misses
            .get(&miss_key(&job))
            .is_some_and(|day| (today - *day).num_days() < RETRY_DAYS);
        if file.is_some() || recent_miss || !online {
            outcomes.push(CoverOutcome {
                job,
                found: None,
                file,
            });
        } else {
            waiting.push(job);
        }
    }
    if !outcomes.is_empty() || waiting.is_empty() {
        return CoverBatch {
            outcomes,
            offline: false,
        };
    }

    waiting.truncate(BATCH);
    let mut offline = false;
    for (job, result) in in_parallel(waiting, |job| obtain(dir, job, get)) {
        match result {
            Ok((cover, file)) => outcomes.push(CoverOutcome {
                found: job.cover.is_none().then_some(cover),
                file: Some(file),
                job,
            }),
            Err(Refused::Missing) => {
                misses.insert(miss_key(&job), today);
                outcomes.push(CoverOutcome {
                    job,
                    found: None,
                    file: None,
                });
            }
            Err(Refused::Unreachable) => offline = true,
        }
    }
    misses.retain(|_, day| (today - *day).num_days() < RETRY_DAYS);
    write_misses(dir, &misses);
    CoverBatch {
        // Uma falha solta volta para a fila; sem nenhuma resposta, a rede é que caiu.
        offline: offline && outcomes.is_empty(),
        outcomes,
    }
}

/// Capas para escolher: as edições em português antes das demais.
pub fn options(query: &CoverQuery, get: Get<'_>) -> Fetched<Vec<CoverOption>> {
    let mut found = match query {
        CoverQuery::Cover(cover_id) => vec![CoverCandidate {
            cover_id: *cover_id,
            title: format!("Capa {cover_id}"),
            author: String::new(),
            work: String::new(),
        }],
        CoverQuery::Isbn(isbn) => search(&format!("isbn:{isbn}"), get)?,
        CoverQuery::Library(code) if code.ends_with('W') => {
            search(&format!("key:/works/{code}"), get)?
        }
        CoverQuery::Library(code) => search(&format!("edition_key:{code}"), get)?,
        CoverQuery::Words(words) => search_words(&plain_words(words), get)?,
    };
    if let Some(first) = found.first() {
        let mut editions = editions(first, get);
        editions.truncate(OPTIONS / 2);
        editions.append(&mut found);
        found = editions;
    }
    let mut seen = BTreeSet::new();
    found.retain(|candidate| seen.insert(candidate.cover_id));
    found.truncate(OPTIONS);
    let thumbs = in_parallel(found, |candidate| {
        let url = format!(
            "https://covers.openlibrary.org/b/id/{}-M.jpg?default=false",
            candidate.cover_id
        );
        get(&url, &[])
    });
    let mut options = Vec::new();
    let mut offline = false;
    for (candidate, image) in thumbs {
        match image {
            Ok(image) => options.push(CoverOption { candidate, image }),
            Err(refused) => offline |= refused == Refused::Unreachable,
        }
    }
    if options.is_empty() && offline {
        return Err(Refused::Unreachable);
    }
    Ok(options)
}

/// Apaga as imagens que nenhum livro usa mais; devolve quantas saíram.
pub fn prune(dir: &Path, used: &[CoverRef]) -> usize {
    let used: BTreeSet<String> = used.iter().map(CoverRef::file_stem).collect();
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| is_leftover(path, &used))
        .filter(|path| fs::remove_file(path).is_ok())
        .count()
}

fn is_leftover(path: &Path, used: &BTreeSet<String>) -> bool {
    let part = |piece: Option<&std::ffi::OsStr>| piece.and_then(|p| p.to_str()).map(str::to_string);
    let (Some(stem), Some(kind)) = (part(path.file_stem()), part(path.extension())) else {
        return false;
    };
    let ours = ["id-", "isbn-", "ol-"].iter().any(|p| stem.starts_with(p));
    // Até a 0.8.2 a capa levava o nome do livro e ficava no tamanho original.
    let old = kind == "img" && stem.starts_with("book_");
    old || (ours && kind == "jpg" && !used.contains(&stem))
}

/// Roda `work` em poucas linhas de execução e devolve cada item com o seu resultado.
fn in_parallel<T: Send, R: Send>(items: Vec<T>, work: impl Fn(&T) -> R + Sync) -> Vec<(T, R)> {
    let total = items.len();
    let queue = Mutex::new(items.into_iter().enumerate());
    let done = Mutex::new(Vec::with_capacity(total));
    std::thread::scope(|scope| {
        for _ in 0..PARALLEL.min(total) {
            scope.spawn(|| {
                while let Some((at, item)) = queue.lock().ok().and_then(|mut q| q.next()) {
                    let result = work(&item);
                    if let Ok(mut done) = done.lock() {
                        done.push((at, item, result));
                    }
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap_or_default();
    done.sort_by_key(|(at, ..)| *at);
    done.into_iter()
        .map(|(_, item, result)| (item, result))
        .collect()
}

/// Baixa a capa que o livro aponta ou, sem ela, a que a busca encontrar.
fn obtain(dir: &Path, job: &CoverJob, get: Get<'_>) -> Fetched<(CoverRef, PathBuf)> {
    if let Some(cover) = &job.cover {
        match keep(dir, cover, cover, get) {
            Err(Refused::Missing) => {}
            settled => return settled.map(|file| (cover.clone(), file)),
        }
    }
    let words = plain_words(&format!("{} {}", job.title, job.author));
    let found = search(&words, get)?;
    let best = best_cover(&job.title, &job.author, &found).ok_or(Refused::Missing)?;
    let local = editions(best, get).into_iter().next();
    let source = CoverRef::Id(local.map_or(best.cover_id, |edition| edition.cover_id));
    let target = job.cover.clone().unwrap_or_else(|| source.clone());
    let file = keep(dir, &source, &target, get)?;
    Ok((target, file))
}

/// Baixa `source` e guarda reduzida com o nome de `target`.
fn keep(dir: &Path, source: &CoverRef, target: &CoverRef, get: Get<'_>) -> Fetched<PathBuf> {
    let small = shrink(&get(&source.url(), &[])?).ok_or(Refused::Missing)?;
    let path = path_of(dir, target);
    let partial = path.with_extension("part");
    fs::create_dir_all(dir)
        .and_then(|()| fs::write(&partial, small))
        .and_then(|()| fs::rename(&partial, &path))
        .map_err(|error| {
            tracing::warn!(target: "estudy.desktop", %error, "capa não foi gravada");
            Refused::Unreachable
        })?;
    Ok(path)
}

fn path_of(dir: &Path, cover: &CoverRef) -> PathBuf {
    dir.join(format!("{}.jpg", cover.file_stem()))
}

/// Parte da capa que entra no 2:3 da estante. Até 12% de diferença a imagem só é
/// ajustada, para não cortar o título nas beiradas; o que passa disso é aparado.
fn kept_area(width: u32, height: u32) -> (u32, u32) {
    let widest = height * 2 * 112 / 300;
    let tallest = width * 3 * 112 / 200;
    (width.min(widest).max(1), height.min(tallest).max(1))
}

fn shrink(raw: &[u8]) -> Option<Vec<u8>> {
    let picture = image::load_from_memory(raw).ok()?;
    if picture.width() < SMALLEST {
        return None;
    }
    let (wide, tall) = kept_area(picture.width(), picture.height());
    let (left, top) = ((picture.width() - wide) / 2, (picture.height() - tall) / 2);
    let width = wide.min(WIDTH);
    let picture = picture.crop_imm(left, top, wide, tall).resize_exact(
        width,
        width * 3 / 2,
        FilterType::Lanczos3,
    );
    let mut small = Cursor::new(Vec::new());
    picture
        .to_rgb8()
        .write_with_encoder(JpegEncoder::new_with_quality(&mut small, QUALITY))
        .ok()?;
    Some(small.into_inner())
}

/// Sem os sinais que a busca lê como comando. O hífen sai junto: com ele, título e autor na
/// mesma busca não acham nada.
fn plain_words(text: &str) -> String {
    let kept = |c: char| c.is_alphanumeric() || c == '\'';
    let words: String = text
        .chars()
        .map(|c| if kept(c) { c } else { ' ' })
        .collect();
    words.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Sem resultado, tenta sem as duas últimas palavras, que costumam ser o autor.
fn search_words(words: &str, get: Get<'_>) -> Fetched<Vec<CoverCandidate>> {
    let found = search(words, get)?;
    let shorter: Vec<&str> = words.rsplitn(3, ' ').collect();
    match shorter.get(2) {
        Some(start) if found.is_empty() => search(start, get),
        _ => Ok(found),
    }
}

fn search(query: &str, get: Get<'_>) -> Fetched<Vec<CoverCandidate>> {
    let fields = [
        ("q", query),
        ("fields", "key,title,author_name,cover_i"),
        ("limit", "10"),
    ];
    let raw = get("https://openlibrary.org/search.json", &fields)?;
    let reply: Value = serde_json::from_slice(&raw).map_err(|_| Refused::Unreachable)?;
    let docs = reply["docs"].as_array().map_or(&[][..], Vec::as_slice);
    Ok(docs
        .iter()
        .filter_map(|doc| {
            let authors = doc["author_name"].as_array().map_or(&[][..], Vec::as_slice);
            let authors: Vec<&str> = authors.iter().filter_map(Value::as_str).take(2).collect();
            Some(CoverCandidate {
                cover_id: doc["cover_i"].as_u64()?,
                title: doc["title"].as_str()?.to_string(),
                author: authors.join(", "),
                work: doc["key"].as_str()?.rsplit('/').next()?.to_string(),
            })
        })
        .collect())
}

/// Edições em português da mesma obra que têm capa; vazio também quando não responde.
fn editions(of: &CoverCandidate, get: Get<'_>) -> Vec<CoverCandidate> {
    if of.work.is_empty() {
        return Vec::new();
    }
    let url = format!("https://openlibrary.org/works/{}/editions.json", of.work);
    let reply = get(&url, &[("limit", "150")])
        .ok()
        .and_then(|raw| serde_json::from_slice::<Value>(&raw).ok())
        .unwrap_or_default();
    let entries = reply["entries"].as_array().map_or(&[][..], Vec::as_slice);
    entries
        .iter()
        .filter(|entry| {
            let languages = entry["languages"].as_array();
            languages.is_some_and(|all| all.iter().any(|l| l["key"] == "/languages/por"))
        })
        .filter_map(|entry| {
            Some(CoverCandidate {
                // A Open Library marca capa retirada com -1.
                cover_id: entry["covers"].as_array()?.iter().find_map(Value::as_u64)?,
                title: entry["title"].as_str()?.to_string(),
                author: of.author.clone(),
                work: of.work.clone(),
            })
        })
        .collect()
}

/// Mudar título, autor ou código vale como um pedido novo.
fn miss_key(job: &CoverJob) -> String {
    let code = job.cover.as_ref().map(CoverRef::key).unwrap_or_default();
    format!("{}|{}|{code}", job.title, job.author).to_lowercase()
}

fn read_misses(dir: &Path) -> BTreeMap<String, NaiveDate> {
    let raw = fs::read(dir.join(MISSES)).ok();
    raw.and_then(|raw| serde_json::from_slice(&raw).ok())
        .unwrap_or_default()
}

fn write_misses(dir: &Path, misses: &BTreeMap<String, NaiveDate>) {
    let _ = fs::create_dir_all(dir);
    if let Ok(raw) = serde_json::to_vec(misses) {
        let _ = fs::write(dir.join(MISSES), raw);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use estudy_domain::EntityId;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn day(d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, d).unwrap()
    }

    fn folder() -> PathBuf {
        std::env::temp_dir().join(format!("estudy_covers_{}", EntityId::new_v7()))
    }

    fn job(title: &str, cover: Option<CoverRef>) -> CoverJob {
        CoverJob {
            book_id: EntityId::new_v7(),
            title: title.to_string(),
            author: "Frank Herbert".to_string(),
            cover,
        }
    }

    fn picture() -> Vec<u8> {
        let mut raw = Cursor::new(Vec::new());
        image::DynamicImage::new_rgb8(500, 750)
            .write_to(&mut raw, image::ImageFormat::Jpeg)
            .unwrap();
        raw.into_inner()
    }

    /// Open Library de mentira: conhece `Duna`, com uma edição em português.
    fn library(url: &str, fields: &[(&str, &str)]) -> Fetched<Vec<u8>> {
        let query = fields.iter().find(|(name, _)| *name == "q");
        match (url, query) {
            (_, Some((_, words))) if words.starts_with("Duna") => Ok(br#"{"docs":[
                {"key":"/works/OL1W","title":"Dune","author_name":["Frank Herbert"],"cover_i":11},
                {"key":"/works/OL2W","title":"Sem capa","author_name":["Frank Herbert"]}]}"#
                .to_vec()),
            (_, Some(_)) => Ok(br#"{"docs":[]}"#.to_vec()),
            (url, None) if url.ends_with("/OL1W/editions.json") => Ok(br#"{"entries":[
                {"title":"Dune","covers":[12],"languages":[{"key":"/languages/eng"}]},
                {"title":"Duna","covers":[-1,13],"languages":[{"key":"/languages/por"}]}]}"#
                .to_vec()),
            (url, None) if url.contains("/b/id/") => Ok(picture()),
            _ => Err(Refused::Missing),
        }
    }

    #[test]
    fn near_covers_keep_the_whole_picture_and_wide_ones_lose_the_sides() {
        assert_eq!(kept_area(200, 300), (200, 300));
        assert_eq!(kept_area(220, 300), (220, 300));
        assert_eq!(kept_area(300, 300), (224, 300));
        assert_eq!(kept_area(200, 500), (200, 336));
    }

    #[test]
    fn a_title_finds_the_local_edition_and_later_reads_it_from_disk() {
        let dir = folder();
        let batch = resolve(&dir, vec![job("Duna", None)], true, day(1), &library);
        let outcome = &batch.outcomes[0];
        assert_eq!(outcome.found, Some(CoverRef::Id(13)));
        let file = outcome.file.clone().unwrap();
        let saved = image::open(&file).unwrap();
        assert_eq!((saved.width(), saved.height()), (240, 360));

        let offline = |_: &str, _: &[(&str, &str)]| Err(Refused::Unreachable);
        let again = vec![job("Duna", outcome.found.clone())];
        let batch = resolve(&dir, again, true, day(2), &offline);
        assert_eq!(batch.outcomes[0].file, Some(file));
        assert!(!batch.offline);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn an_isbn_without_a_cover_borrows_one_and_keeps_the_isbn() {
        let dir = folder();
        let isbn = CoverRef::Isbn("9788576573135".to_string());
        let jobs = vec![job("Duna", Some(isbn))];
        let batch = resolve(&dir, jobs, true, day(1), &library);
        assert_eq!(batch.outcomes[0].found, None);
        assert!(dir.join("isbn-9788576573135.jpg").is_file());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_book_without_a_cover_is_not_asked_about_every_day() {
        let dir = folder();
        let asked = AtomicUsize::new(0);
        let count = |url: &str, fields: &[(&str, &str)]| {
            asked.fetch_add(1, Ordering::Relaxed);
            library(url, fields)
        };
        for on in [1, 2, 15] {
            let jobs = vec![job("Manuscrito", None)];
            let batch = resolve(&dir, jobs, true, day(on), &count);
            assert_eq!(batch.outcomes[0].file, None);
        }
        assert_eq!(asked.load(Ordering::Relaxed), 1);
        let _ = resolve(&dir, vec![job("Manuscrito", None)], true, day(31), &count);
        assert_eq!(asked.load(Ordering::Relaxed), 2);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn without_network_books_stay_in_the_queue_and_nothing_is_recorded() {
        let dir = folder();
        let offline = |_: &str, _: &[(&str, &str)]| Err(Refused::Unreachable);
        let batch = resolve(&dir, vec![job("Duna", None)], true, day(1), &offline);
        assert!(batch.offline && batch.outcomes.is_empty());
        assert!(read_misses(&dir).is_empty());

        let unused = |_: &str, _: &[(&str, &str)]| -> Fetched<Vec<u8>> {
            unreachable!("com a busca desligada nada sai do computador")
        };
        let batch = resolve(&dir, vec![job("Duna", None)], false, day(1), &unused);
        assert_eq!(batch.outcomes.len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn choices_list_the_local_editions_first() {
        let query = CoverQuery::Words("Duna".to_string());
        let found = options(&query, &library).unwrap();
        let ids: Vec<u64> = found.iter().map(|o| o.candidate.cover_id).collect();
        assert_eq!(ids, [13, 11]);
    }

    #[test]
    fn a_search_that_finds_nothing_drops_the_author_and_hyphens() {
        let strict = |url: &str, fields: &[(&str, &str)]| {
            let words = fields.iter().find(|(name, _)| *name == "q");
            match words {
                Some((_, "Duna Messias")) | None => library(url, fields),
                Some(_) => Ok(br#"{"docs":[]}"#.to_vec()),
            }
        };
        let query = CoverQuery::Words("Duna-Messias Frank Herbert".to_string());
        assert_eq!(options(&query, &strict).unwrap().len(), 2);
    }

    #[test]
    fn pruning_removes_only_covers_no_book_uses() {
        let dir = folder();
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "id-1.jpg",
            "id-2.jpg",
            "book_antigo.img",
            "last_spotify_cover.img",
            MISSES,
        ] {
            fs::write(dir.join(name), "x").unwrap();
        }
        assert_eq!(prune(&dir, &[CoverRef::Id(1)]), 2);
        assert!(dir.join("id-1.jpg").is_file());
        assert!(dir.join("last_spotify_cover.img").is_file());
        assert!(dir.join(MISSES).is_file());
        let _ = fs::remove_dir_all(dir);
    }
}
