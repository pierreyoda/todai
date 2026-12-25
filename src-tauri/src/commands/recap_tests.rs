use std::{path::PathBuf, sync::mpsc, thread, time::Duration};

use super::*;
use crate::{
    commands::{
        ticket_statuses::tests::{cancel, with_release},
        ticket_sync::tests::{apply_at, start_with, ticket, two_chantiers},
    },
    database::{open_test_database, APP, WORKSPACE},
    notion::tickets::tests::{fetched, ticket_json},
};

const NOW: i64 = 1_800_000_000;

fn person(id: &str, name: Option<&str>) -> NotionPerson {
    NotionPerson {
        id: id.into(),
        name: name.map(Into::into),
    }
}

/// A workspace that knows these people, by their ID and name.
fn workspace(people: &[(&str, &str)]) -> Connection {
    let db = open_test_database(&WORKSPACE);
    let people: Vec<_> = people
        .iter()
        .map(|(id, name)| person(id, Some(name)))
        .collect();
    save_names(&db, people.iter()).unwrap();
    db
}

/// A synced ticket of the sprint `sprint`, that `people` have in Notion.
fn insert_ticket(db: &Connection, id: &str, sprint: Option<&str>, people: &[&str]) {
    db.execute(
        "INSERT INTO tickets (id, title, sprint_id, notion_page_id, position, created_at, updated_at)
         VALUES (?1, ?1, ?2, printf('%032s', ?1), '80', 0, 0)",
        (id, sprint),
    )
    .unwrap();
    let snapshot = serde_json::json!({ "v": 1, "data": { "synced": { "personIds": people } } });
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, created_at)
         VALUES ('l-' || ?1, ?1, 'https://www.notion.so/x', 'notion', printf('%032s', ?1), ?2, 0)",
        (id, snapshot.to_string()),
    )
    .unwrap();
}

/// The team of `me`, whose members have these usernames and names.
fn team(me: (Option<&str>, Option<&str>), members: &[(&str, &str)]) -> Team {
    let member = |(login, name): &(&str, &str)| Member {
        login: (*login).try_into().unwrap(),
        github_id: 1,
        name: Some((*name).into()),
    };
    Team {
        me: Me {
            login: me.0.map(Into::into),
            notion_user_id: me.1.map(Into::into),
        },
        members: members.iter().map(member).collect(),
    }
}

fn pick(db: &mut Connection, team: &Team, ids: &[&str]) {
    for id in ids {
        change(db, team, NOW, |db, people| add(db, team, people, id)).unwrap();
    }
}

/// The people of the recap, with their username.
fn picked(db: &Connection, team: &Team) -> Vec<(String, Option<String>)> {
    let people = load(db, team).unwrap().into_iter();
    people
        .map(|person| (person.id, person.github_login))
        .collect()
}

fn order(db: &Connection) -> Vec<String> {
    let people = picked(db, &Team::default()).into_iter();
    people.map(|(id, _)| id).collect()
}

/// When the recap last changed, if it ever did.
fn updated_at(db: &Connection) -> Option<i64> {
    db.query_row("SELECT MAX(updated_at) FROM recap_state", [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[test]
fn the_team_is_loaded_without_waiting_for_itself() {
    let state = AppState::new(open_test_database(&APP), None, PathBuf::from("backups"));
    let (loaded, team) = mpsc::channel();
    // Apart: it would never end if it kept a database locked while asking for it again
    thread::spawn(move || loaded.send(Team::load(&state).unwrap().members));
    let members = team.recv_timeout(Duration::from_secs(10));
    assert_eq!(members.expect("still waiting").len(), 0);
}

#[test]
fn the_people_of_the_tickets_are_listed_with_their_number_in_the_sprint() {
    let mut db = workspace(&[("u1", "Mona"), ("u2", "Zoe"), ("u3", "Ada"), ("u4", "Gone")]);
    insert_ticket(&db, "a", Some("s1"), &["u1", "u2"]);
    insert_ticket(&db, "b", Some("s1"), &["u2", "nameless"]);
    insert_ticket(&db, "c", Some("s2"), &["u3"]);
    insert_ticket(&db, "d", None, &["u1"]);
    insert_ticket(&db, "e", Some("s1"), &["u3"]);
    db.execute("UPDATE tickets SET deleted_at = 1 WHERE id = 'e'", [])
        .unwrap();
    let me = Me {
        login: None,
        notion_user_id: Some("u1".into()),
    };
    let list = |db: &Connection, sprint: Option<&str>| -> Vec<(String, u32, bool)> {
        let people = ticket_people(db, sprint, &me).unwrap().into_iter();
        people.map(|it| (it.name, it.tickets, it.is_me)).collect()
    };
    let expect = |people: &[(&str, u32, bool)]| -> Vec<(String, u32, bool)> {
        let people = people.iter();
        people
            .map(|(name, n, me)| ((*name).into(), *n, *me))
            .collect()
    };
    let in_sprint = [("Zoe", 2, false), ("Mona", 1, true), ("Ada", 0, false)];
    assert_eq!(list(&db, Some("s1")), expect(&in_sprint));
    let nowhere = [("Ada", 0, false), ("Mona", 0, true), ("Zoe", 0, false)];
    assert_eq!(list(&db, None), expect(&nowhere));

    // Someone of the recap stays without any ticket
    pick(&mut db, &Team::default(), &["u4"]);
    assert_eq!(list(&db, Some("s1"))[3], ("Gone".into(), 0, false));
}

#[test]
fn people_are_added_at_the_end_moved_and_removed() {
    let mut db = workspace(&[("u1", "Mona"), ("u2", "Zoe"), ("u3", "Zoe")]);
    let team = Team::default();
    assert_eq!(updated_at(&db), None);
    pick(&mut db, &team, &["u2", "u1", "u3", "u1"]);
    assert_eq!(order(&db), ["u2", "u1", "u3"]);

    let mut move_to = |id: &str, before: Option<&str>| {
        change(&mut db, &team, NOW, |_, people| {
            move_before(people, id, before)
        })
        .unwrap();
        order(&db)
    };
    assert_eq!(move_to("u3", Some("u2")), ["u3", "u2", "u1"]);
    assert_eq!(move_to("u3", None), ["u2", "u1", "u3"]);
    assert_eq!(move_to("u1", Some("u1")), ["u2", "u1", "u3"]);

    let mut remove = |id: &str, now: i64| {
        change(&mut db, &team, now, |_, people| {
            people.retain(|person| person.id != id);
            Ok(())
        })
        .unwrap();
        (order(&db), updated_at(&db))
    };
    let rest = vec!["u2".to_string(), "u3".into()];
    assert_eq!(remove("u1", NOW + 1), (rest.clone(), Some(NOW + 1)));
    // Nothing to share then
    assert_eq!(remove("u1", NOW + 2), (rest, Some(NOW + 1)));
}

#[test]
fn only_known_people_are_added_and_not_too_many() {
    let ids: Vec<String> = (0..=MAX_RECAP_PEOPLE).map(|n| format!("u{n}")).collect();
    let people: Vec<(&str, &str)> = ids.iter().map(|id| (id.as_str(), "Someone")).collect();
    let mut db = workspace(&people);
    let team = Team::default();
    let mut try_add =
        |id: &str| change(&mut db, &team, NOW, |db, people| add(db, &team, people, id));
    assert!(try_add("unknown").is_err());
    for id in &ids[..MAX_RECAP_PEOPLE] {
        try_add(id).unwrap();
    }
    assert!(try_add(&ids[MAX_RECAP_PEOPLE]).is_err());
    assert_eq!(order(&db).len(), MAX_RECAP_PEOPLE);
}

#[test]
fn a_new_name_in_notion_is_shown_but_is_not_a_change() {
    let mut db = workspace(&[("u1", "Mona"), ("u2", "Zoe")]);
    let team = Team::default();
    pick(&mut db, &team, &["u1"]);
    save_names(
        &db,
        [person("u1", Some(" Mona P. ")), person("u1", None)].iter(),
    )
    .unwrap();
    assert_eq!(load(&db, &team).unwrap()[0].name, "Mona P.");
    let kept = |db: &Connection| -> String {
        let query = "SELECT name FROM recap_people WHERE id = 'u1'";
        db.query_row(query, [], |row| row.get(0)).unwrap()
    };
    assert_eq!(kept(&db), "Mona");
    // With the next change
    pick(&mut db, &team, &["u2"]);
    assert_eq!(kept(&db), "Mona P.");
}

#[test]
fn a_check_of_the_tickets_tells_the_names_of_their_people() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1)]);
    let names = |db: &Connection| -> Vec<(String, Option<String>)> {
        let people = known_people(db).unwrap().into_iter();
        people.map(|person| (person.id, person.name)).collect()
    };
    // Notion doesn't name the second one
    assert_eq!(names(&db), [("u1".to_string(), Some("Ada".to_string()))]);
    let mut page = ticket_json(1, &[]);
    page["properties"]["Assignee"]["people"][1]["name"] = "Zoe".into();
    apply_at(&db, &[fetched(page)], NOW);
    assert_eq!(names(&db)[1], ("u2".into(), Some("Zoe".into())));
}

#[test]
fn the_same_person_is_found_by_who_the_user_is_and_by_a_name_that_only_they_have() {
    let mut db = workspace(&[
        ("u1", "Mona Petit"),
        ("u2", "Zoe Martin"),
        ("u3", "Tom Weber"),
        ("u4", "Tom Weber"),
        ("u5", "Ada Benali"),
        ("u6", "Ines Roche"),
    ]);
    let team = team(
        (Some("mona"), Some("u1")),
        &[
            ("mona", "The octocat"),
            ("zoe", " zoe martin"),
            ("tom", "Tom Weber"),
            ("ada", "Ada Benali"),
            ("ada-2", "Ada Benali"),
        ],
    );
    let missing = |db: &Connection| -> Vec<(String, String)> {
        let missing = recap_people(db, &team).unwrap().missing_members;
        let missing = missing.into_iter();
        missing.map(|it| (it.login, it.person_id)).collect()
    };
    let pair = |login: &str, id: &str| (login.to_string(), id.to_string());
    assert_eq!(missing(&db), [pair("mona", "u1"), pair("zoe", "u2")]);

    pick(&mut db, &team, &["u1", "u2", "u3", "u5", "u6"]);
    let person = |id: &str, login: Option<&str>| (id.to_string(), login.map(String::from));
    let expected = [
        person("u1", Some("mona")),
        person("u2", Some("zoe")),
        person("u3", None),
        person("u5", None),
        person("u6", None),
    ];
    assert_eq!(picked(&db, &team), expected);
    assert_eq!(missing(&db), []);
}

#[test]
fn the_correction_of_the_user_is_kept() {
    let mut db = workspace(&[("u2", "Zoe Martin"), ("u3", "Tom Weber")]);
    let team = team((None, None), &[("zoe", "Zoe Martin"), ("tom", "Tom")]);
    pick(&mut db, &team, &["u2", "u3"]);
    let mut set = |id: &str, login: Option<&str>| {
        change(&mut db, &team, NOW, |_, people| {
            set_member(people, id, login.map(Into::into))
        })
        .unwrap();
        picked(&db, &team)
            .into_iter()
            .map(|(_, login)| login)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        set("u3", Some("tom")),
        [Some("zoe".into()), Some("tom".into())]
    );
    // A member is one person at most
    assert_eq!(set("u3", Some("zoe")), [None, Some("zoe".into())]);
    assert_eq!(set("u3", None), [None, None]);
    pick(&mut db, &team, &["u2"]);
    assert_eq!(picked(&db, &team)[0].1, None);
}

#[test]
fn the_user_is_known_once_the_workspace_has_a_team() {
    let mut db = workspace(&[("u1", "Mona"), ("u2", "Zoe")]);
    pick(&mut db, &team((None, Some("u1")), &[]), &["u1", "u2"]);
    let mut team = team((Some("mona"), Some("u1")), &[("mona", "Mona")]);
    assert_eq!(picked(&db, &team)[0].1.as_deref(), Some("mona"));
    // But for someone who already is that member
    change(&mut db, &team, NOW, |_, people| {
        set_member(people, "u2", Some("mona".into()))
    })
    .unwrap();
    assert_eq!(picked(&db, &team)[0].1, None);
    team.me = Me::default();
    assert_eq!(picked(&db, &team)[1].1.as_deref(), Some("mona"));
}

#[test]
fn the_tickets_of_a_sprint_are_given_with_who_has_them() {
    let db = workspace(&[]);
    assert!(!recap_tickets(&db, None).unwrap().has_synced);
    insert_ticket(&db, "a", Some("s1"), &["u1", "u2"]);
    insert_ticket(&db, "b", Some("s1"), &[]);
    insert_ticket(&db, "c", Some("s2"), &["u1"]);
    insert_ticket(&db, "gone", Some("s1"), &["u1"]);
    db.execute_batch(
        "UPDATE tickets SET deleted_at = 1 WHERE id = 'gone';
         UPDATE tickets SET started_at = 1, position = '90' WHERE id = 'a';
         UPDATE tickets SET started_at = 1, completed_at = 1 WHERE id = 'b';
         UPDATE tickets SET estimate = 8, estimate_unit = 'points' WHERE id = 'a';
         UPDATE tickets SET estimate = 30, estimate_unit = 'minutes' WHERE id = 'b';
         INSERT INTO tickets (id, title, sprint_id, chantier_id, assignee, position, created_at, updated_at)
         VALUES ('own', 'Mine', 's1', 'ch', 'mona', '95', 0, 0);
         -- As a pull adds it: without its link first, then without what Notion tells of it
         INSERT INTO tickets (id, title, sprint_id, notion_page_id, position, created_at, updated_at)
         VALUES ('pulled', '', 's1', printf('%032s', 'p'), '96', 0, 0),
                ('unread', '', 's1', printf('%032s', 'q'), '97', 0, 0);
         INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, created_at)
         VALUES ('l-unread', 'unread', 'https://www.notion.so/q', 'notion', printf('%032s', 'q'), 0);",
    )
    .unwrap();
    let ticket = |id: &str, title: &str, status, page| RecapTicket {
        id: id.into(),
        title: title.into(),
        chantier_id: None,
        status,
        is_almost_done: false,
        weight: None,
        assignee: None,
        page,
    };
    let page = |url: Option<&str>, people: Option<&[&str]>| {
        Some(RecapPage {
            url: url.map(Into::into),
            people: people.map(|ids| ids.iter().map(|id| (*id).into()).collect()),
        })
    };
    let read = |people| page(Some("https://www.notion.so/x"), Some(people));
    use RecapStatus::*;
    let weighed = RecapTicket {
        weight: Some(8),
        ..ticket("a", "a", InProgress, read(&["u1", "u2"]))
    };
    let own = RecapTicket {
        chantier_id: Some("ch".into()),
        assignee: Some("mona".into()),
        ..ticket("own", "Mine", ToDo, None)
    };
    assert_eq!(
        recap_tickets(&db, Some("s1")).unwrap(),
        RecapTickets {
            tickets: vec![
                ticket("b", "b", Done, read(&[])),
                weighed,
                own,
                ticket("pulled", "", ToDo, page(None, None)),
                ticket(
                    "unread",
                    "",
                    ToDo,
                    page(Some("https://www.notion.so/q"), None)
                ),
            ],
            has_synced: true,
        }
    );
    let nowhere = recap_tickets(&db, None).unwrap();
    assert!(nowhere.tickets.is_empty() && nowhere.has_synced);
}

#[test]
fn the_almost_done_tickets_are_told_among_those_in_progress() {
    let (db, _) = with_release();
    // Their status in Notion, whether they're started and completed
    for (id, status, started, completed) in [
        ("a", "STABLE", true, false),
        // In the "To do" group there
        ("b", "PREPROD CHECK", false, false),
        ("c", "STABLE", true, true),
        ("d", "Doing", true, false),
        ("e", "Later", false, false),
    ] {
        insert_ticket(&db, id, Some("s1"), &[]);
        db.execute(
            "UPDATE tickets SET started_at = ?2, completed_at = ?3 WHERE id = ?1",
            (id, started.then_some(1), completed.then_some(1)),
        )
        .unwrap();
        db.execute(
            "UPDATE ticket_links SET snapshot = json_set(snapshot, '$.data.status', json_object('name', ?2))
             WHERE ticket_id = ?1",
            [id, status],
        )
        .unwrap();
    }
    let tickets = recap_tickets(&db, Some("s1")).unwrap().tickets;
    let told: Vec<_> = tickets
        .iter()
        .map(|it| (&*it.id, it.status, it.is_almost_done))
        .collect();
    use RecapStatus::*;
    assert_eq!(
        told,
        [
            ("a", InProgress, true),
            ("b", InProgress, true),
            ("c", Done, false),
            ("d", InProgress, false),
            ("e", ToDo, false),
        ]
    );

    // Completed or not
    cancel(&db, &["stable"]);
    let tickets = recap_tickets(&db, Some("s1")).unwrap().tickets;
    let told: Vec<_> = tickets.iter().map(|it| it.status).collect();
    assert_eq!(told, [Cancelled, InProgress, Cancelled, InProgress, ToDo]);
}

#[test]
fn the_same_tickets_of_the_chantiers_and_of_the_sprint_are_counted_together() {
    let (db, _) = with_release();
    for (id, sprint, people) in [
        ("a", Some("s1"), &["u1"][..]),
        ("b", Some("s1"), &["u1"]),
        ("c", Some("s2"), &["u1"]),
        ("d", None, &["u1", "u2"]),
        ("no-chantier", Some("s1"), &[]),
        ("gone", Some("s1"), &["u1"]),
        // Neither in a chantier nor in the asked sprint
        ("elsewhere", Some("s2"), &["u1"]),
    ] {
        insert_ticket(&db, id, sprint, people);
    }
    db.execute_batch(
        "UPDATE tickets SET chantier_id = 'ch1' WHERE id IN ('a', 'b', 'c', 'd', 'gone');
         UPDATE tickets SET deleted_at = 1 WHERE id = 'gone';
         UPDATE tickets SET started_at = 1, estimate = 5, estimate_unit = 'points' WHERE id = 'c';
         UPDATE ticket_links SET snapshot = json_set(snapshot, '$.data.status', json_object('name', 'STABLE'))
         WHERE ticket_id = 'c';
         INSERT INTO tickets (id, title, sprint_id, chantier_id, assignee, completed_at, position, created_at, updated_at)
         VALUES ('own', 'Mine', 's1', 'ch2', 'mona', 1, '95', 0, 0);
         -- As a pull adds it
         INSERT INTO tickets (id, title, chantier_id, notion_page_id, position, created_at, updated_at)
         VALUES ('pulled', '', 'ch2', printf('%032s', 'p'), '96', 0, 0);",
    )
    .unwrap();
    use ProgressState::*;
    let synced = |people: &[&str], chantier: Option<&str>, is_in_sprint, state| PeopleTickets {
        people: Some(people.iter().map(|id| (*id).into()).collect()),
        assignee: None,
        is_synced: true,
        chantier_id: chantier.map(Into::into),
        is_in_sprint,
        state,
        weight: None,
        count: 1,
    };
    let no_chantier = synced(&[], None, true, Left);
    let twice = PeopleTickets {
        count: 2,
        ..synced(&["u1"], Some("ch1"), true, Left)
    };
    let weighed = PeopleTickets {
        weight: Some(5),
        ..synced(&["u1"], Some("ch1"), false, AlmostDone)
    };
    let own = PeopleTickets {
        people: None,
        assignee: Some("mona".into()),
        is_synced: false,
        ..synced(&[], Some("ch2"), true, Completed)
    };
    let pulled = PeopleTickets {
        people: None,
        ..synced(&[], Some("ch2"), false, Left)
    };
    assert_eq!(
        people_tickets(&db, Some("s1")).unwrap(),
        [
            no_chantier,
            twice.clone(),
            synced(&["u1", "u2"], Some("ch1"), false, Left),
            weighed,
            own.clone(),
            pulled,
        ]
    );
    // Only those of the chantiers without a sprint
    let all = people_tickets(&db, None).unwrap();
    assert!(all
        .iter()
        .all(|it| it.chantier_id.is_some() && !it.is_in_sprint));
    assert_eq!(all.iter().map(|it| it.count).sum::<u32>(), 6);
}

#[test]
fn a_member_who_joined_later_is_suggested_and_not_linked() {
    let mut db = workspace(&[("u1", "Zoe Martin"), ("u2", "Ada"), ("u3", "Ada")]);
    let alone = Team::default();
    pick(&mut db, &alone, &["u1", "u2"]);
    let suggested = |db: &Connection, team: &Team| -> Vec<(String, String)> {
        let suggestions = recap_people(db, team).unwrap().suggestions.into_iter();
        suggestions.map(|it| (it.person_id, it.login)).collect()
    };
    assert_eq!(suggested(&db, &alone), []);

    // Two people are called as the other one
    let joined = team((None, None), &[("zoe-m", "zoe martin"), ("ada", "Ada")]);
    let zoe = ("u1".to_owned(), "zoe-m".to_owned());
    assert_eq!(suggested(&db, &joined), [zoe]);
    assert_eq!(picked(&db, &joined)[0], ("u1".into(), None));

    // Already someone else
    change(&mut db, &joined, NOW, |_, people| {
        set_member(people, "u2", Some("zoe-m".into()))
    })
    .unwrap();
    assert_eq!(suggested(&db, &joined), []);
}
