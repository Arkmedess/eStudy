//! Troca de arquivos trancados entre dois aparelhos, com uma nuvem de mentira.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeMap;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use estudy_app::{
    AppError, AppPaths, Connection, KEY_FILE, KeyStep, NewTask, Profile, RecoveryCode, RemoteFile,
    SyncIdentity, SyncPace, SyncService, TasksService,
};
use estudy_domain::TaskPriority;

struct Device {
    conn: Connection,
    me: SyncIdentity,
    dir: tempfile::TempDir,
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
        dir,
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
            created: String::new(),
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

/// Arquivo de chave como o Drive o lista: quem nasceu antes tem `created` menor.
fn key(id: &str, created: &str) -> RemoteFile {
    RemoteFile {
        id: id.to_string(),
        name: KEY_FILE.to_string(),
        version: format!("v-{id}"),
        created: format!("2026-12-31T10:00:{created}.000Z"),
    }
}

fn from_device(name: &str) -> RemoteFile {
    RemoteFile {
        id: name.to_string(),
        name: format!("estudy-{name}.bin"),
        version: "1".to_string(),
        created: "2026-12-01T10:00:00.000Z".to_string(),
    }
}

/// Aparelho sem vínculo, com o lugar onde a identidade será gravada.
fn unlinked() -> (Connection, std::path::PathBuf, tempfile::TempDir) {
    let fresh = device("Novo", &RecoveryCode::generate());
    let file = fresh.dir.path().join("sync.json");
    (fresh.conn, file, fresh.dir)
}

#[test]
fn the_first_device_of_the_account_makes_the_key() {
    let (conn, ..) = unlinked();
    let step = SyncService::key_step(&conn, None, &[]).unwrap();
    assert!(matches!(step, KeyStep::Publish(_)));
}

#[test]
fn a_new_device_reads_the_key_and_opens_the_data() {
    let code = RecoveryCode::generate();
    let mut pc = device("Notebook", &code);
    add_task(&mut pc, "Do computador");
    let sent = SyncService::export(&mut pc.conn, &pc.me, at(1)).unwrap();

    let (mut conn, file, _dir) = unlinked();
    let files = [from_device("pc"), key("k", "01")];
    let step = SyncService::key_step(&conn, None, &files).unwrap();
    assert_eq!(step, KeyStep::Read(files[1].clone()));
    let content = code.to_key_file();
    assert!(SyncService::take_key(&conn, &file, "Celular", &files[1], &content, at(2)).unwrap());

    let me = SyncIdentity::load(&file).unwrap().unwrap();
    SyncService::receive(&mut conn, &me, &files[0], &sent, at(3)).unwrap();
    assert_eq!(TasksService::open(&conn).unwrap().len(), 1);
    let step = SyncService::key_step(&conn, Some(&me), &files).unwrap();
    assert_eq!(step, KeyStep::Settled, "a chave lida não desce de novo");
}

#[test]
fn a_device_from_before_the_key_file_publishes_its_own() {
    let code = RecoveryCode::generate();
    let pc = device("Notebook", &code);
    let step = SyncService::key_step(&pc.conn, Some(&pc.me), &[from_device("pc")]).unwrap();
    assert_eq!(step, KeyStep::Publish(code));
}

#[test]
fn data_without_a_key_file_waits_for_the_other_device() {
    let (conn, ..) = unlinked();
    let step = SyncService::key_step(&conn, None, &[from_device("pc")]).unwrap();
    assert_eq!(step, KeyStep::Ask);
}

#[test]
fn two_keys_born_together_end_up_as_the_oldest() {
    let (first, second) = (RecoveryCode::generate(), RecoveryCode::generate());
    let files = [key("b", "02"), key("a", "01")];
    let contents = |id: &str| if id == "a" { &first } else { &second }.to_key_file();
    // Quem criou a mais nova já a usava; o outro ainda não tem nada.
    let (linked, linked_file, _keep) = unlinked();
    SyncIdentity::new("Celular", second.clone())
        .save(&linked_file)
        .unwrap();
    let (fresh, fresh_file, _keep_too) = unlinked();
    for (conn, file) in [(&linked, &linked_file), (&fresh, &fresh_file)] {
        let me = SyncIdentity::load(file).unwrap();
        let KeyStep::Read(chosen) = SyncService::key_step(conn, me.as_ref(), &files).unwrap()
        else {
            panic!("há chave para ler");
        };
        let content = contents(&chosen.id);
        assert!(SyncService::take_key(conn, file, "x", &chosen, &content, at(1)).unwrap());
        assert_eq!(SyncIdentity::load(file).unwrap().unwrap().code, first);
    }
}

#[test]
fn a_tie_in_time_is_decided_by_the_identifier() {
    let (conn, ..) = unlinked();
    for files in [
        [key("b", "01"), key("a", "01")],
        [key("a", "01"), key("b", "01")],
    ] {
        let step = SyncService::key_step(&conn, None, &files).unwrap();
        assert_eq!(step, KeyStep::Read(key("a", "01")));
    }
}

#[test]
fn an_unreadable_key_does_not_break_a_linked_device() {
    let code = RecoveryCode::generate();
    let pc = device("Notebook", &code);
    let file = pc.dir.path().join("sync.json");
    pc.me.save(&file).unwrap();
    let chosen = key("k", "01");
    assert!(!SyncService::take_key(&pc.conn, &file, "x", &chosen, b"lixo", at(1)).unwrap());
    assert_eq!(SyncIdentity::load(&file).unwrap(), Some(pc.me.clone()));
    let step =
        SyncService::key_step(&pc.conn, Some(&pc.me), std::slice::from_ref(&chosen)).unwrap();
    assert_eq!(step, KeyStep::Settled);

    let (conn, file, _dir) = unlinked();
    assert!(SyncService::take_key(&conn, &file, "x", &chosen, b"lixo", at(1)).is_err());
    assert_eq!(SyncIdentity::load(&file).unwrap(), None);
}

#[test]
fn the_key_file_is_not_a_device() {
    let pc = device("Notebook", &RecoveryCode::generate());
    let files = [key("k", "01"), from_device("celular")];
    let news = SyncService::news(&pc.conn, &pc.me, &files).unwrap();
    assert_eq!(news, [files[1].clone()]);
    assert_eq!(SyncService::others(&pc.me, &files), 1);
}

#[test]
fn only_what_changed_here_asks_for_a_new_upload() {
    let code = RecoveryCode::generate();
    let (mut pc, mut phone) = (device("Notebook", &code), device("Celular", &code));
    add_task(&mut pc, "Do computador");
    assert!(SyncService::note(&mut pc.conn, &pc.me, at(2)).unwrap() > 0);
    assert_eq!(SyncService::note(&mut pc.conn, &pc.me, at(3)).unwrap(), 0);

    SyncService::note(&mut phone.conn, &phone.me, at(3)).unwrap();
    let sent = SyncService::export(&mut pc.conn, &pc.me, at(3)).unwrap();
    SyncService::receive(&mut phone.conn, &phone.me, &from_device("pc"), &sent, at(4)).unwrap();
    assert_eq!(
        SyncService::note(&mut phone.conn, &phone.me, at(5)).unwrap(),
        0,
        "o que veio do outro aparelho não volta para ele"
    );
}

#[test]
fn the_pace_is_quick_in_use_and_slow_when_left_alone_or_failing() {
    let wait = |in_use, idle, failures| {
        let idle = Duration::from_secs(idle);
        SyncPace {
            in_use,
            idle,
            failures,
        }
        .wait()
        .as_secs()
    };
    assert!(wait(true, 0, 0) <= 8);
    assert!(wait(true, 600, 0) >= 30);
    assert!(wait(false, 0, 0) >= 30);
    assert!(wait(false, 3_600, 0) >= 120);
    let failing: Vec<u64> = (1..8).map(|times| wait(true, 0, times)).collect();
    assert!(failing.is_sorted() && failing[0] > 8);
    assert_eq!(failing.last(), Some(&300));
    assert_eq!(wait(true, 0, u32::MAX), 300);
}
