//! A API que o Dart usa, chamada direto de Rust.
#![allow(clippy::unwrap_used)]

use estudy_bridge::api::cloud::{CloudFile, CloudKeyStep};
use estudy_bridge::api::garden::PetMood;
use estudy_bridge::api::shop::Offering;
use estudy_bridge::api::studies::Recall;
use estudy_bridge::api::{Core, FailureKind};

/// 30/12/2026, quarta-feira, 12:00 no relógio da pessoa.
const NOW: i64 = 1_798_632_000;

fn core() -> (tempfile::TempDir, Core) {
    let root = tempfile::tempdir().unwrap();
    let core = Core::open(root.path().display().to_string(), NOW).unwrap();
    (root, core)
}

#[test]
fn a_task_goes_from_created_to_done_and_back() {
    let (_root, core) = core();
    core.add_task("Lista 3".to_string(), Some(0), NOW).unwrap();
    core.add_task("Ler artigo".to_string(), None, NOW).unwrap();
    core.add_task("Prova".to_string(), Some(2), NOW).unwrap();

    let days: Vec<_> = core.open_tasks(NOW).unwrap();
    let days: Vec<_> = days
        .iter()
        .map(|t| (t.title.as_str(), t.days_from_today))
        .collect();
    assert_eq!(days.len(), 3);
    assert!(days.contains(&("Lista 3", Some(0))));
    assert!(days.contains(&("Ler artigo", None)));
    assert!(days.contains(&("Prova", Some(2))));

    let today = core.today(NOW).unwrap().tasks;
    assert_eq!(today.len(), 1);
    let id = today[0].id.clone();
    core.set_task_done(id.clone(), true, NOW).unwrap();
    assert_eq!(core.open_tasks(NOW).unwrap().len(), 2);
    assert!(core.today(NOW).unwrap().tasks[0].done);
    core.set_task_done(id, false, NOW).unwrap();
    assert_eq!(core.open_tasks(NOW).unwrap().len(), 3);
}

#[test]
fn a_habit_is_marked_and_unmarked_today() {
    let (_root, core) = core();
    core.add_habit("Correr".to_string(), 3, 1, NOW).unwrap();
    let id = core.habits(NOW).unwrap()[0].id.clone();
    core.mark_habit(id.clone(), true, NOW).unwrap();
    let habit = core.today(NOW).unwrap().habits[0].clone();
    assert!(habit.done_today);
    assert_eq!((habit.today_index, habit.days[2]), (2, true));
    core.mark_habit(id, false, NOW).unwrap();
    assert!(!core.habits(NOW).unwrap()[0].done_today);
}

#[test]
fn a_block_runs_pauses_and_is_recorded() {
    let (root, core) = core();
    assert_eq!(core.focus(NOW).unwrap(), None);
    core.start_focus(25, None, None, NOW).unwrap();
    core.pause_focus(NOW + 60).unwrap();
    core.resume_focus(NOW + 120).unwrap();
    drop(core);

    let core = Core::open(root.path().display().to_string(), NOW + 180).unwrap();
    let running = core.focus(NOW + 180).unwrap().unwrap();
    assert_eq!(
        (running.remaining_seconds, running.paused),
        (23 * 60, false)
    );
    let done = core.finish_focus(NOW + 3600).unwrap().unwrap();
    assert_eq!((done.minutes, done.coins), (25, 5));
    assert_eq!(core.today(NOW).unwrap().focus_minutes, 25);
}

#[test]
fn refused_requests_say_why() {
    let (_root, core) = core();
    let empty = core.add_task("  ".to_string(), None, NOW).unwrap_err();
    assert_eq!(empty.kind, FailureKind::Invalid);
    assert!(empty.message.contains("vazio"));
    let gone = "0190a3c0-0000-7000-8000-000000000000".to_string();
    let missing = core.set_task_done(gone, true, NOW).unwrap_err();
    assert_eq!(missing.kind, FailureKind::NotFound);
    assert_eq!(core.today(i64::MAX).unwrap_err().kind, FailureKind::Invalid);
}

#[test]
fn a_folder_that_cannot_be_used_is_reported() {
    let file = tempfile::NamedTempFile::new().unwrap();
    let refused = Core::open(file.path().display().to_string(), NOW).err();
    assert_eq!(refused.unwrap().kind, FailureKind::Storage);
}

#[test]
fn the_day_written_in_the_task_wins_over_the_chosen_one() {
    let (_root, core) = core();
    let days = core
        .add_task("Lista 4 amanhã".to_string(), Some(0), NOW)
        .unwrap();
    assert_eq!(days, Some(1));
    let task = &core.open_tasks(NOW).unwrap()[0];
    assert_eq!(
        (task.title.as_str(), task.days_from_today),
        ("Lista 4", Some(1))
    );
}

#[test]
fn a_card_is_answered_and_leaves_the_day() {
    let (_root, core) = core();
    core.add_subject("Cálculo".to_string(), NOW).unwrap();
    let pair = ("Derivada de x²?".to_string(), "2x".to_string());
    core.add_card("Cálculo".to_string(), pair.0, pair.1, NOW)
        .unwrap();
    core.add_review("Cálculo".to_string(), "Limites".to_string(), 0, NOW)
        .unwrap();
    let day = core.studies(NOW).unwrap();
    assert_eq!(
        (day.cards.len(), day.reviews.len(), day.week.len()),
        (1, 1, 7)
    );
    let card = &day.cards[0];
    assert_eq!(
        (card.subject.as_str(), card.back.as_str()),
        ("Cálculo", "2x")
    );
    assert_eq!(card.next_days.len(), 4);
    assert!(card.next_days[3] >= card.next_days[2] && card.next_days[2] > 0);
    core.rate_card(card.id.clone(), Recall::Good, NOW).unwrap();
    core.rate_review(day.reviews[0].id.clone(), Recall::Easy, NOW)
        .unwrap();
    let after = core.studies(NOW).unwrap();
    assert_eq!((after.cards.len(), after.reviews.len()), (0, 0));
}

#[test]
fn a_block_grows_a_plant_that_shows_in_the_garden() {
    let (_root, core) = core();
    core.start_focus(25, None, None, NOW).unwrap();
    core.finish_focus(NOW + 1500).unwrap();
    let garden = core.garden(360.0, 300.0, false, NOW + 1500).unwrap();
    assert_eq!(
        (garden.week_plants, garden.plants, garden.minutes),
        (1, 1, 25)
    );
    assert_eq!(garden.week[garden.today_index as usize], 25);
    assert_eq!(garden.seed, "margarida");
    assert!(garden.scene.starts_with("<svg") && garden.seeds.len() > 20);
    assert!(core.choose_seed("nenhuma".to_string(), NOW).is_err());
    let plant = core.plant(None, 25, None, false, NOW).unwrap();
    assert!(plant.contains("</svg>"));
    let frame = core.pet(PetMood::Sit, 0.0, None).unwrap().unwrap();
    assert!(frame.svg.contains("</svg>") && frame.wait_ms > 0);
    assert!(
        core.landscape(360.0, 180.0, true)
            .unwrap()
            .unwrap()
            .contains("</svg>")
    );
}

#[test]
fn notes_events_and_money_come_back_as_written() {
    let (_root, core) = core();
    core.save_note(
        None,
        "Ideia".into(),
        "texto".into(),
        vec!["aula".into()],
        NOW,
    )
    .unwrap();
    let note = core.notes().unwrap().remove(0);
    core.save_note(
        Some(note.id.clone()),
        "Ideia 2".into(),
        note.body,
        note.tags,
        NOW,
    )
    .unwrap();
    let note = core.notes().unwrap().remove(0);
    assert_eq!((note.title.as_str(), note.tags.len()), ("Ideia 2", 1));
    core.delete_note(note.id, NOW).unwrap();
    assert_eq!(core.notes().unwrap().len(), 0);

    core.add_event("Dentista amanhã 15h".to_string(), NOW)
        .unwrap();
    let day = core.agenda(7, NOW).unwrap().remove(0);
    let event = &day.events[0];
    assert_eq!((day.days_from_today, event.start_minute), (1, 900));
    core.delete_event(event.id.clone(), NOW).unwrap();
    assert_eq!(core.agenda(7, NOW).unwrap().len(), 0);

    core.add_money("mercado 35,50".to_string(), NOW).unwrap();
    let money = core.money(NOW).unwrap();
    assert_eq!((money.out, money.recent[0].cents), (3550, 3550));
    core.delete_money(money.recent[0].id.clone(), NOW).unwrap();
    assert_eq!(core.money(NOW).unwrap().out, 0);
    assert_eq!(core.shelf(NOW).unwrap().reading.len(), 0);
}

fn cloud_file(name: &str) -> CloudFile {
    CloudFile {
        id: format!("id-{name}"),
        name: name.to_string(),
        version: "a".to_string(),
        created: "2026-12-31T10:00:00.000Z".to_string(),
    }
}

#[test]
fn two_devices_of_the_same_account_end_up_equal() {
    let (_a, first) = core();
    let (_b, second) = core();
    first
        .add_task("Do primeiro".to_string(), Some(0), NOW)
        .unwrap();
    second
        .add_task("Do segundo".to_string(), Some(0), NOW)
        .unwrap();
    let plan = first.cloud_key_step(Vec::new()).unwrap();
    assert_eq!(plan.step, CloudKeyStep::Publish);
    let (key, content) = (cloud_file(&plan.name), plan.content);
    assert!(first.cloud_take_key(key.clone(), content.clone()).unwrap());
    let sent = first.cloud_outgoing(true).unwrap().unwrap();
    first.cloud_sent(sent.digest.clone()).unwrap();
    assert!(first.cloud_outgoing(false).unwrap().is_none());

    let data = cloud_file(&first.cloud_file_name().unwrap().unwrap());
    let waiting = second.cloud_key_step(vec![data.clone()]).unwrap();
    assert_eq!(
        (waiting.step, waiting.file),
        (CloudKeyStep::Ask, Some(data.clone()))
    );
    let files = vec![data.clone(), key.clone()];
    let plan = second.cloud_key_step(files.clone()).unwrap();
    assert_eq!(
        (plan.step, plan.file),
        (CloudKeyStep::Read, Some(key.clone()))
    );
    assert!(second.cloud_take_key(key, content).unwrap());
    let plan = second.cloud_key_step(files.clone()).unwrap();
    assert_eq!((plan.step, plan.others), (CloudKeyStep::Settled, 1));

    assert_eq!(
        second.cloud_news(files.clone()).unwrap(),
        std::slice::from_ref(&data)
    );
    let news = second.cloud_receive(data, sent.content).unwrap();
    assert!(news.changed && news.complete);
    assert_eq!(second.cloud_news(files).unwrap().len(), 0);
    assert_eq!(second.open_tasks(NOW).unwrap().len(), 2);

    second.cloud_leave().unwrap();
    assert!(second.cloud_code().unwrap().is_none());
    assert_eq!(second.cloud_note().unwrap_err().kind, FailureKind::NotFound);
}

#[test]
fn a_typed_code_links_only_when_it_opens_the_data() {
    let (_a, first) = core();
    let (_b, second) = core();
    let plan = first.cloud_key_step(Vec::new()).unwrap();
    first
        .cloud_take_key(cloud_file(&plan.name), plan.content)
        .unwrap();
    let sent = first.cloud_outgoing(true).unwrap().unwrap();
    let code = first.cloud_code().unwrap().unwrap();
    let other = code.replace(&code[..1], if code.starts_with('7') { "8" } else { "7" });
    let refused = second.cloud_start(other, sent.content.clone());
    assert_eq!(refused.unwrap_err().kind, FailureKind::Invalid);
    assert!(second.cloud_file_name().unwrap().is_none());
    second
        .cloud_start(code.to_lowercase(), sent.content)
        .unwrap();
    assert!(second.cloud_file_name().unwrap().is_some());
}

#[test]
fn the_phone_asks_often_in_use_and_rarely_when_it_fails() {
    let (_root, core) = core();
    assert!(core.cloud_wait(0, 0) <= 10);
    assert!(core.cloud_wait(600, 0) > core.cloud_wait(0, 0));
    assert_eq!(core.cloud_wait(0, 20), 300);
}

#[test]
fn a_copy_brings_the_old_state_back() {
    let (_root, core) = core();
    let copy = core.copy_now(NOW).unwrap();
    core.add_task("Depois".to_string(), None, NOW).unwrap();
    core.restore(copy, NOW).unwrap();
    assert_eq!(core.open_tasks(NOW).unwrap().len(), 0);
    let copies = core.copies();
    assert!(copies.iter().any(|copy| copy.automatic) && copies.len() >= 2);
}

#[test]
fn what_was_deleted_by_mistake_comes_back_once() {
    let (_root, core) = core();
    core.add_event("Dentista amanhã 15h".into(), NOW).unwrap();
    core.add_money("mercado 35,50".into(), NOW).unwrap();
    let event = core.agenda(30, NOW).unwrap()[0].events[0].clone();
    core.delete_event(event.id.clone(), NOW).unwrap();
    assert_eq!(core.agenda(30, NOW).unwrap(), []);
    assert!(core.undo_delete(NOW).unwrap());
    assert_eq!(core.agenda(30, NOW).unwrap()[0].events[0], event);

    let spent = core.money(NOW).unwrap().recent[0].clone();
    core.delete_money(spent.id.clone(), NOW).unwrap();
    assert_eq!(core.money(NOW).unwrap().recent, []);
    assert!(core.undo_delete(NOW).unwrap());
    assert_eq!(core.money(NOW).unwrap().recent, [spent]);
    assert!(!core.undo_delete(NOW).unwrap());
}

#[test]
fn the_shop_pays_the_check_in_refuses_what_is_too_dear_and_dresses_the_app() {
    let (_root, core) = core();
    let page = core.shop(NOW).unwrap();
    assert!(page.can_check_in && page.balance == 0);
    assert_eq!(core.check_in(NOW).unwrap(), 5);
    let page = core.shop(NOW).unwrap();
    assert!(!page.can_check_in);
    assert_eq!((page.balance, page.check_ins), (5, 1));
    assert!(
        page.offers
            .iter()
            .all(|offer| !offer.key.starts_with("tabua_"))
    );

    let refusal = core.buy("cometa".into(), NOW).unwrap_err();
    assert_eq!(refusal.kind, FailureKind::Invalid);
    assert_eq!(refusal.message, "faltam 1095 moedas");

    core.equip("tema_sakura".into(), NOW).unwrap();
    core.equip("relogio_orbita".into(), NOW).unwrap();
    let look = core.look().unwrap();
    assert_eq!(
        (look.theme.as_str(), look.clock.as_str()),
        ("sakura", "orbit")
    );
    assert!(!look.shop_hidden);
    let page = core.shop(NOW).unwrap();
    let theme = page.offers.iter().find(|offer| offer.key == "tema_sakura");
    assert_eq!(theme.unwrap().offering, Offering::Worn);
    let set = page
        .offers
        .iter()
        .find(|offer| offer.key == "conjunto_cerejeira");
    let set = set.unwrap();
    assert_eq!(set.elsewhere, ["Cerejeira clara"]);
    assert_eq!(set.preview.clock.as_deref(), Some("flower"));
    let pet = core
        .pet_wearing(set.preview.pet.clone(), PetMood::Sit, 0.0, None)
        .unwrap();
    assert!(pet.svg.contains("</svg>"));
    let scene = set.preview.backdrop.clone().unwrap();
    assert!(core.backdrop(scene, 320.0, 140.0, false).unwrap().is_some());
}

#[test]
fn the_first_block_earns_a_medal_and_fills_the_day() {
    let (_root, core) = core();
    assert_eq!(core.new_medals(NOW).unwrap(), Vec::<String>::new());
    core.start_focus(25, None, None, NOW).unwrap();
    core.finish_focus(NOW + 1500).unwrap();
    assert_ne!(core.new_medals(NOW + 1500).unwrap(), Vec::<String>::new());
    assert_eq!(core.new_medals(NOW + 1500).unwrap(), Vec::<String>::new());
    let page = core.medals(NOW + 1500).unwrap();
    assert_eq!((page.days.len(), page.days[34], page.streak), (35, 1, 1));
    assert!(page.medals.iter().any(|medal| medal.days_ago == Some(0)));
    let locked = page.prizes.iter().find(|prize| !prize.owned).unwrap();
    assert!(core.toggle_prize(locked.key.clone(), NOW).is_err());
    for prize in &page.prizes {
        assert!(
            core.prize_art(prize.key.clone())
                .unwrap()
                .contains("</svg>")
        );
    }
}

#[test]
fn the_chosen_sound_is_written_once_and_silence_has_no_file() {
    let (_root, core) = core();
    assert_eq!(core.sound_file().unwrap(), None);
    let sounds = core.sound().unwrap();
    assert_eq!((sounds.chosen.as_str(), sounds.volume), ("silence", 60));
    let rain = sounds.sounds[1].key.clone();
    core.choose_sound(rain.clone(), 30, NOW).unwrap();
    let file = core.sound_file().unwrap().unwrap();
    let written = std::fs::metadata(&file).unwrap();
    assert!(written.len() > 500_000 && written.len() < 900_000);
    core.sound_file().unwrap();
    let again = std::fs::metadata(&file).unwrap();
    assert_eq!(written.modified().unwrap(), again.modified().unwrap());
    assert_eq!(
        (core.sound().unwrap().chosen, core.sound().unwrap().volume),
        (rain, 30)
    );
    assert!(core.choose_sound("nenhum".into(), 30, NOW).is_err());
}

#[test]
fn the_journal_never_carries_what_the_person_wrote() {
    let (_root, core) = core();
    core.add_task("segredo".into(), None, NOW).unwrap();
    core.note_screen("tarefas".into());
    core.note_failure("StateError".into(), "today_screen.dart:12".into());
    let file = core.journal_file().unwrap();
    assert!(!std::fs::read_to_string(file).unwrap().contains("segredo"));
}

#[test]
fn the_profile_sums_up_the_person() {
    let (_root, core) = core();
    core.rename("Bia".to_string(), NOW).unwrap();
    let me = core.profile(NOW).unwrap();
    assert_eq!((me.name.as_str(), me.coins, me.medals), ("Bia", Some(0), 0));
    assert!(!me.pet.is_empty() && me.medals_total > 0);
    assert_eq!(
        core.rename(String::new(), NOW).unwrap_err().kind,
        FailureKind::Invalid
    );
}

#[test]
fn the_herbarium_says_how_rare_each_plant_is() {
    let (_root, core) = core();
    let seeds = core.garden(300.0, 200.0, false, NOW).unwrap().seeds;
    for rarity in 0..3 {
        assert!(seeds.iter().any(|seed| seed.rarity == rarity));
    }
    assert!(
        seeds
            .iter()
            .all(|seed| !seed.kind.is_empty() && seed.grown == 0)
    );
}
