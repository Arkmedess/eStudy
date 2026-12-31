//! Troca de arquivos trancados entre dois aparelhos, com uma nuvem de mentira.

#![allow(clippy::unwrap_used)]

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use estudy_app::{
    AppError, AppPaths, Connection, NewTask, Profile, RecoveryCode, RemoteFile, SyncIdentity,
    SyncService, TasksService,
};
use estudy_domain::TaskPriority;

struct Device {
    conn: Connection,
    me: SyncIdentity,
    _dir: tempfile::TempDir,
}

fn at(seconds: i64) -> DateTime<Utc> {
    DateTime::from_timestamp(1_769_904_000 + seconds, 0).unwrap()
}

fn device(name: &str, code: &RecoveryCode) -> Device {
    let dir = tempfile::tempdir().unwrap();
    let paths = AppPaths::from_sandbox_root(dir.path());
    paths.ensure_dirs().unwrap();
    let (conn, _): (Connection, Profile) = estudy_app::open(&paths, at(0)).unwrap();
    Device {
        conn,
        me: SyncIdentity::new(name, code.clone()),
        _dir: dir,
    }
}

/// Nome do arquivo, versão e conteúdo.
type Cloud = BTreeMap<String, (u32, Vec<u8>)>;

fn exchange(device: &mut Device, cloud: &mut Cloud, now: i64) -> usize {
    let files: Vec<RemoteFile> = cloud
        .iter()
        .map(|(name, (version, _))| RemoteFile {
            id: name.clone(),
            name: name.clone(),
            version: version.to_string(),
        })
        .collect();
    let news = SyncService::news(&device.conn, &device.me, &files).unwrap();
    for file in &news {
        let content = &cloud[&file.id].1;
        SyncService::receive(&mut device.conn, &device.me, file, content, at(now)).unwrap();
    }
    let mine = device.me.file_name();
    let missing = !cloud.contains_key(&mine);
    let sending = SyncService::outgoing(&mut device.conn, &device.me, missing, at(now)).unwrap();
    let mut moved = news.len();
    if let Some(outgoing) = sending {
        let version = cloud.get(&mine).map_or(1, |(version, _)| version + 1);
        cloud.insert(mine, (version, outgoing.content.clone()));
        SyncService::sent(&device.conn, &outgoing, at(now)).unwrap();
        moved += 1;
    }
    moved
}

fn add_task(device: &mut Device, title: &str) {
    let task = NewTask {
        title: title.to_string(),
        notes_md: String::new(),
        priority: TaskPriority::Medium,
        day: NaiveDate::from_ymd_opt(2026, 2, 1),
    };
    TasksService::create(&mut device.conn, &task, at(1)).unwrap();
}

fn titles(device: &Device) -> Vec<String> {
    let mut titles: Vec<String> = TasksService::open(&device.conn)
        .unwrap()
        .into_iter()
        .map(|task| task.title)
        .collect();
    titles.sort();
    titles
}

#[test]
fn two_devices_meet_and_then_go_quiet() {
    let code = RecoveryCode::generate();
    let (mut pc, mut phone) = (device("Notebook", &code), device("Celular", &code));
    let mut cloud = Cloud::new();
    add_task(&mut pc, "Do computador");
    add_task(&mut phone, "Do celular");
    for now in [10, 20] {
        exchange(&mut pc, &mut cloud, now);
        exchange(&mut phone, &mut cloud, now + 1);
    }
    exchange(&mut pc, &mut cloud, 30);
    assert_eq!(titles(&pc), ["Do celular", "Do computador"]);
    assert_eq!(titles(&pc), titles(&phone));
    // Sem novidade, nada desce nem sobe: é o que poupa bateria e dados.
    let quiet: usize = [40, 50]
        .into_iter()
        .map(|now| exchange(&mut pc, &mut cloud, now) + exchange(&mut phone, &mut cloud, now))
        .sum::<usize>();
    assert!(quiet <= 2, "{quiet} idas e vindas sem novidade");
    assert_eq!(
        exchange(&mut pc, &mut cloud, 60) + exchange(&mut phone, &mut cloud, 60),
        0
    );
}

#[test]
fn a_lost_phone_comes_back_from_the_cloud() {
    let code = RecoveryCode::generate();
    let mut lost = device("Celular", &code);
    let mut cloud = Cloud::new();
    add_task(&mut lost, "Importante");
    exchange(&mut lost, &mut cloud, 10);
    drop(lost);

    let typed = RecoveryCode::parse(&code.to_string().to_lowercase()).unwrap();
    let mut fresh = device("Celular novo", &typed);
    exchange(&mut fresh, &mut cloud, 20);
    assert_eq!(titles(&fresh), ["Importante"]);
}

#[test]
fn the_file_reveals_nothing_and_needs_the_right_code() {
    let code = RecoveryCode::generate();
    let mut pc = device("Notebook", &code);
    add_task(&mut pc, "Consulta médica");
    let content = SyncService::export(&mut pc.conn, &pc.me, at(10)).unwrap();
    let readable = String::from_utf8_lossy(&content);
    assert!(!readable.contains("Consulta") && !readable.contains("tasks"));
    assert!(SyncService::opens(&code, &content).is_ok());

    let wrong = SyncService::opens(&RecoveryCode::generate(), &content);
    assert!(matches!(wrong, Err(AppError::Invalid(text)) if text.contains("chave")));
    let cut = SyncService::opens(&code, &content[..content.len() - 1]);
    assert!(cut.is_err());
    assert!(SyncService::opens(&code, b"foto.jpg").is_err());
}

#[test]
fn the_identity_file_is_private_and_the_code_stays_out_of_logs() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("sync.json");
    assert_eq!(SyncIdentity::load(&file).unwrap(), None);
    let me = SyncIdentity::new("Notebook", RecoveryCode::generate());
    me.save(&file).unwrap();
    assert_eq!(SyncIdentity::load(&file).unwrap(), Some(me.clone()));
    assert!(!format!("{me:?}").contains(&me.code.to_string()[..4]));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&file).unwrap().permissions().mode();
        assert_eq!(mode & 0o077, 0);
    }
}
