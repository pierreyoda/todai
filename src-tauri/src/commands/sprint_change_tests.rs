use super::*;
use crate::{
    commands::{
        chantiers::tests::setup as connected,
        ticket_places::tests::{id_of, set_synced, some, ticket, workspace},
        ticket_sync::sprint_tests::{schema, start_sprint},
        ticket_sync::tests::{insert_regular, start_with},
    },
    notion::tickets::tests::{schema_json, with_sprints},
    testing::{ok, FakeServer, Response},
};

/// The 2026-12-22: 41 and 42 ended, 43 is the current sprint, and 44 and 45 are next.
pub(in crate::commands) const AT: i64 = 1_797_940_800;

fn today() -> Day {
    day_at(Timestamp::from_second(AT).unwrap()).unwrap()
}

/// `(ended, open, can leave)` of the ticket 1 once in the sprint `to`.
fn once_in(db: &Connection, to: Option<&str>, is_single: bool) -> (String, String, bool) {
    let mut previews = preview(db, &[id_of(db, 1)], to, is_single, &today()).unwrap();
    assert_eq!(previews.len(), 1);
    let it = previews.remove(0);
    (it.ended.join(" "), it.open.join(" "), it.can_leave)
}

fn can_leave(db: &Connection, to: Option<&str>) -> bool {
    once_in(db, to, false).2
}

fn choose(db: &Connection, sprint: &str, teams: &str, people: &str) {
    db.execute(
        "UPDATE sprints SET teams = ?2, team_people = ?3 WHERE id = ?1",
        [sprint, teams, people],
    )
    .unwrap();
}

#[test]
fn tells_the_sprints_of_the_tickets_and_which_ones_stay() {
    let mut db = workspace(&[43]);
    start_sprint(&mut db, 43, vec![ticket(1, &[43, 41, 42, 44], &[1])], &[]);
    insert_regular(&db, "regular", 2);
    let (ended, open, _) = once_in(&db, Some("s45"), false);
    assert_eq!((&*ended, &*open), ("s41 s42", "s43 s44"));

    let ids = ["regular".to_string(), "unknown".to_string()];
    assert_eq!(preview(&db, &ids, None, false, &today()).unwrap(), []);
    // Only the last one that ended can be picked
    assert!(preview(&db, &ids, Some("s42"), false, &today()).is_ok());
    assert!(preview(&db, &ids, Some("s41"), false, &today()).is_err());
}

#[test]
fn the_previous_sprint_replaces_those_that_did_not_end() {
    let mut db = workspace(&[43]);
    start_sprint(&mut db, 43, vec![ticket(1, &[41, 42, 43], &[1])], &[]);
    let (ended, open, can_leave) = once_in(&db, Some("s42"), false);
    assert_eq!((&*ended, &*open, can_leave), ("s41", "s42 s43", true));
    set_synced(&db, "sprints", "s42", true);
    assert!(!once_in(&db, Some("s42"), false).2);
    assert!(!once_in(&db, Some("s42"), true).2);
}

#[test]
fn a_ticket_can_leave_once_no_synced_chantier_nor_sprint_has_it() {
    let mut db = workspace(&[43, 45]);
    start_sprint(&mut db, 43, vec![ticket(1, &[42, 43], &[1])], &[]);
    assert!(can_leave(&db, Some("s44")) && can_leave(&db, None));
    assert!(!can_leave(&db, Some("s45")) && !can_leave(&db, Some("s43")));

    // The ended one stays, unless there can only be one
    set_synced(&db, "sprints", "s42", true);
    assert!(!can_leave(&db, Some("s44")) && !can_leave(&db, None));
    assert!(once_in(&db, Some("s44"), true).2 && !once_in(&db, None, true).2);

    let mut db = workspace(&[]);
    start_with(&mut db, 1, vec![ticket(1, &[43], &[1])]);
    assert!(!can_leave(&db, Some("s44")) && !can_leave(&db, None));
}

#[test]
fn a_ticket_can_leave_for_a_sprint_whose_teams_may_not_have_it() {
    let mut db = workspace(&[43, 44]);
    start_sprint(&mut db, 43, vec![ticket(1, &[43], &[1])], &[]);
    let column = r#""column":{"id":"tE","name":"Teams"}"#;
    let team = "36d1a7bfbfe38098ab42e540f7e9f557";
    let picked =
        format!(r#"{{{column},"picked":[{{"id":"{team}","name":"Blue"}}],"withoutTeam":false}}"#);
    choose(&db, "s44", &picked, "[]");
    assert!(can_leave(&db, Some("s44")));

    // Unless it's in the current one with the same teams, or has one of the people
    choose(&db, "s43", &picked, "[]");
    assert!(!can_leave(&db, Some("s44")));
    choose(
        &db,
        "s43",
        &picked,
        r#"["2d2c3b4a-5f6e-4d7c-8b9a-0f1e2d3c4b5a"]"#,
    );
    assert!(can_leave(&db, Some("s44")));
    let ada = "1d2c3b4a-5f6e-4d7c-8b9a-0f1e2d3c4b5a";
    choose(&db, "s44", &picked, &format!(r#"["{ada}"]"#));
    assert!(can_leave(&db, Some("s44")));
    db.execute(
        "UPDATE ticket_links SET snapshot = json_set(snapshot, '$.data.synced.personIds[0]', ?1) WHERE kind = 'notion'",
        [ada],
    )
    .unwrap();
    assert!(!can_leave(&db, Some("s44")));

    let all = format!(r#"{{{column},"picked":null,"withoutTeam":true}}"#);
    choose(&db, "s44", &all, "[]");
    assert!(!can_leave(&db, Some("s44")));
}

#[test]
fn puts_a_ticket_in_a_sprint() {
    let mut db = workspace(&[43]);
    start_sprint(&mut db, 43, vec![ticket(1, &[43], &[1])], &[]);
    let id = id_of(&db, 1);
    db.execute("UPDATE tickets SET updated_at = 0", []).unwrap();
    let now = Timestamp::from_second(AT + 5).unwrap();
    for (to, updated_at) in [(Some("s43"), 0), (Some("s44"), AT + 5), (None, AT + 5)] {
        let edit = SprintEdit {
            expected: Vec::new(),
            sprint_id: to.map(String::from),
            is_single: false,
        };
        edit.put(&db, &id, now).unwrap();
        let row: (Option<String>, i64) = db
            .query_row(
                "SELECT sprint_id, updated_at FROM tickets WHERE id = ?1",
                [&id],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(row, (to.and_then(some), updated_at));
    }
}

#[tokio::test]
async fn only_a_single_column_for_the_sprints_can_be_changed() {
    let relation = |limit: Option<u32>| {
        let mut schema = with_sprints(schema_json());
        schema["properties"]["Sprint"]["relation"]["limit"] = serde_json::json!(limit);
        schema
    };
    let mut twice = relation(None);
    twice["properties"]["Planned"] = twice["properties"]["Sprint"].clone();
    twice["properties"]["Planned"]["id"] = "pL".into();
    let column = |is_single| Some(SprintColumn { is_single });
    let cases: [(Response, _); 5] = [
        (schema(), column(false)),
        (ok(relation(None).to_string()), column(false)),
        (ok(relation(Some(1)).to_string()), column(true)),
        (ok(twice.to_string()), None),
        (ok(schema_json().to_string()), None),
    ];
    for (response, expected) in cases {
        let mut db = workspace(&[43]);
        start_sprint(&mut db, 43, vec![ticket(1, &[43], &[1])], &[]);
        let s = connected(db);
        let server = FakeServer::serve(vec![response]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let found = sprint_column(&s.state, &notion, &s.secrets).await.unwrap();
        assert_eq!(found, expected);
        assert_eq!(server.requests().len(), 1);
    }
}
