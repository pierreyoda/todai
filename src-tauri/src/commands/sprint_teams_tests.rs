//! The teams whose tickets a sprint has: `openspec/changes/sprint-teams/specs/notion-sprint-tickets/spec.md`.

use serde_json::{json, Value};

use super::{
    sprint_tests::{raw, sprint, timeless},
    tests::{all_of, apply_at, insert_regular, plan},
    *,
};
use crate::{
    commands::{
        chantiers::tests::{group, setup as connected, Setup, NOW},
        ticket_places::tests::{id_of, place_of, row, set_synced, some},
    },
    database::WORKSPACE,
    models::integrations::NotionAccount,
    notion::{
        teams::tests::{in_teams, team_id, team_json, teams_schema_json, with_teams, COLUMN},
        tickets::tests::{fetched, schema_json, setup as tickets_setup, with_sprints},
    },
    team::files::{PersonId, PickedTeam},
    testing::{ok, FakeServer, Request, Response},
    workspaces,
};

/// The user, by Notion's ID.
pub(in crate::commands) const ME: &str = "5a0c1c5e-3f1b-4b57-9a77-0c1f2d3e4f50";

pub(in crate::commands) fn teams(picked: Option<&[u32]>, without_team: bool) -> SprintTeams {
    let team = |n: &u32| PickedTeam {
        id: team_id(*n),
        name: format!("Team {n}"),
    };
    SprintTeams {
        column: NotionName {
            id: COLUMN.into(),
            name: "Teams".into(),
        },
        picked: picked.map(|picked| picked.iter().map(team).collect()),
        without_team,
    }
}

fn choice(picked: Option<&[u32]>, without_team: bool, people: &[&str]) -> TeamChoice {
    TeamChoice {
        teams: teams(picked, without_team),
        people: people
            .iter()
            .map(|id| PersonId::try_from(*id).unwrap())
            .collect(),
    }
}

/// The page of the ticket `n` of the sprint 43, with these teams, assigned to `people`.
pub(in crate::commands) fn raw_of(n: u32, teams: &[u32], people: &[&str]) -> Value {
    let mut page = in_teams(raw(n, &[43], &[]), teams);
    let people: Vec<Value> = people.iter().map(|id| json!({ "id": id })).collect();
    page["properties"]["Assignee"]["people"] = json!(people);
    page
}

fn cut(mut page: Value) -> Value {
    page["properties"]["Teams"]["has_more"] = json!(true);
    page
}

pub(in crate::commands) fn schema() -> Response {
    ok(with_teams(with_sprints(schema_json())).to_string())
}

/// An open workspace, connected to Notion as `ME`.
pub(in crate::commands) fn connected_as_me(db: Connection) -> Setup {
    let s = connected(db);
    let account = NotionAccount {
        user_id: ME.into(),
        name: None,
        email: None,
        workspace_name: None,
    };
    workspaces::set_notion_account(&s.state.app_db(), &s.workspace_id, Some(&account)).unwrap();
    s
}

fn all_teams() -> Vec<Response> {
    vec![
        ok(teams_schema_json().to_string()),
        group(vec![
            team_json(1, "Team B", &["u9"]),
            team_json(2, "team a", &[]),
            team_json(3, "Team C", &[ME]),
        ]),
    ]
}

async fn choices_with(
    s: &Setup,
    n: u32,
    responses: Vec<Response>,
) -> (SprintTeamChoices, Option<ReadSprint>, Vec<Request>) {
    let expected = responses.len();
    let server = FakeServer::serve(responses);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let id = format!("s{n}");
    let setup = tickets_setup();
    let found = team_choices(&s.state, &notion, &s.secrets, &id, setup, None, |_| {}).await;
    let (choices, read) = found.unwrap();
    let requests = server.requests();
    assert_eq!(requests.len(), expected);
    (choices, read, requests)
}

/// The choices for the sprint `n`, whose tickets are `pages`.
async fn choices(s: &Setup, n: u32, pages: Vec<Value>) -> (SprintTeamChoices, ReadSprint) {
    let mut responses = vec![schema()];
    responses.extend(all_teams());
    responses.extend([schema(), group(pages)]);
    let (choices, read, _) = choices_with(s, n, responses).await;
    (choices, read.unwrap())
}

/// Reads the sprint 43 with these teams, from what was read to pick them.
async fn read_known(s: &Setup, teams: Option<SprintTeams>, known: ReadSprint) -> ReadTickets {
    // Nothing is asked for again
    let notion = Notion::with_endpoint("http://127.0.0.1:1").unwrap();
    let to_read = ToRead {
        teams,
        known: Some(known),
        ..all_of(sprint(43))
    };
    read(&s.state, &notion, &s.secrets, to_read, |_| {})
        .await
        .unwrap()
}

fn set_choice(db: &Connection, n: u32, choice: Option<&TeamChoice>) {
    sprint_teams::save(db, &format!("s{n}"), choice, NOW).unwrap();
}

/// Which of the tickets 1 to 9 are in the sprint 43.
pub(in crate::commands) fn in_sprint(db: &Connection) -> Vec<u32> {
    let is_in = |n: &u32| place_of(db, *n).is_some_and(|(sprint, _)| sprint == some("s43"));
    (1..=9).filter(is_in).collect()
}

#[test]
fn a_sprint_takes_the_tickets_of_its_teams_and_of_its_people() {
    let takes = |choice: &TeamChoice, page: Value| choice.takes(&fetched(page).page);
    let one = choice(Some(&[1, 2]), false, &[ME]);
    assert_eq!(takes(&one, raw_of(1, &[1], &[])), Some(true));
    assert_eq!(takes(&one, raw_of(1, &[3, 2], &[])), Some(true));
    assert_eq!(takes(&one, raw_of(1, &[3], &[])), Some(false));
    assert_eq!(takes(&one, raw_of(1, &[], &[])), Some(false));
    assert_eq!(takes(&one, raw_of(1, &[3], &["u9", ME])), Some(true));
    // Without its teams, or with only some of them
    assert_eq!(takes(&one, raw(1, &[43], &[])), None);
    assert_eq!(takes(&one, cut(raw_of(1, &[3], &[]))), None);
    assert_eq!(takes(&one, cut(raw_of(1, &[1], &[]))), Some(true));

    let without = choice(Some(&[1]), true, &[]);
    assert_eq!(takes(&without, raw_of(1, &[], &[])), Some(true));
    assert_eq!(takes(&without, raw_of(1, &[2], &[])), Some(false));
    let any = choice(None, false, &[]);
    assert_eq!(takes(&any, raw_of(1, &[8], &[])), Some(true));
    assert_eq!(takes(&any, raw_of(1, &[], &[])), Some(false));
    assert_eq!(
        takes(&choice(None, true, &[]), raw(1, &[43], &[])),
        Some(true)
    );
}

#[tokio::test]
async fn the_teams_are_listed_with_their_tickets() {
    let s = connected_as_me(timeless(&[]));
    let pages = vec![
        raw_of(1, &[1], &[]),
        raw_of(2, &[2, 1], &[ME]),
        raw_of(3, &[1, 2], &["u9"]),
        raw_of(4, &[1], &["u9"]),
        raw_of(5, &[], &[]),
        raw_of(6, &[7], &[]),
    ];
    let (found, _) = choices(&s, 43, pages).await;
    let names: Vec<(&str, bool)> = found
        .teams
        .iter()
        .map(|it| (&*it.team.name, it.is_mine))
        .collect();
    // With the one of a ticket that Notion doesn't list, untitled
    let expected = [
        ("Team C", true),
        ("", false),
        ("team a", false),
        ("Team B", false),
    ];
    assert_eq!(names, expected);
    let groups: Vec<(Vec<PageId>, bool, u32)> = found
        .groups
        .into_iter()
        .map(|it| (it.team_ids, it.is_mine, it.count))
        .collect();
    let of = |teams: &[u32]| teams.iter().copied().map(team_id).collect::<Vec<_>>();
    let expected = [
        (of(&[]), false, 1),
        (of(&[1]), false, 2),
        (of(&[1, 2]), false, 1),
        (of(&[1, 2]), true, 1),
        (of(&[7]), false, 1),
    ];
    assert_eq!(groups, expected);
    assert_eq!(found.column.unwrap().name, "Teams");
    // Those of the user first
    assert_eq!(found.suggested, [team_id(3)]);
    assert!(!found.suggests_without_team);
}

#[tokio::test]
async fn the_last_choice_is_suggested() {
    let s = connected_as_me(timeless(&[41, 42]));
    let suggested = async |n: u32| {
        let (found, _) = choices(&s, n, vec![]).await;
        (found.suggested, found.suggests_without_team)
    };
    let everything = (vec![team_id(3), team_id(2), team_id(1)], true);
    // A synced sprint without a choice has all its tickets
    assert_eq!(suggested(42).await, everything);
    {
        let db = s.state.db().unwrap();
        set_choice(&db, 41, Some(&choice(Some(&[1]), false, &[])));
        set_choice(&db, 42, Some(&choice(Some(&[2]), true, &[])));
    }
    assert_eq!(suggested(43).await, (vec![team_id(2)], true));
    assert_eq!(suggested(41).await, (vec![team_id(1)], false));
    // Teams that are gone
    set_choice(
        &s.state.db().unwrap(),
        42,
        Some(&choice(Some(&[8]), false, &[])),
    );
    assert_eq!(suggested(43).await, (vec![team_id(3)], false));
    set_choice(&s.state.db().unwrap(), 42, Some(&choice(None, true, &[])));
    assert_eq!(suggested(43).await, everything);
}

#[tokio::test]
async fn nothing_is_suggested_without_teams_to_read() {
    let s = connected_as_me(timeless(&[]));
    let none = vec![ok(with_sprints(schema_json()).to_string())];
    let (found, read, _) = choices_with(&s, 43, none).await;
    // Its other relation doesn't have the name of teams
    let names: Vec<&str> = found.columns.iter().map(|it| &*it.name).collect();
    assert_eq!(names, ["Partners"]);
    assert!(found.column.is_none() && read.is_none());

    let refused = (404, Vec::new(), r#"{"code":"object_not_found"}"#.into());
    let (found, read, _) = choices_with(&s, 43, vec![schema(), refused]).await;
    assert!(found.column.is_none() && read.is_none());
    assert_eq!(found.columns.len(), 2);
}

#[tokio::test]
async fn a_start_only_adds_the_tickets_of_the_teams_and_of_the_user() {
    let s = connected_as_me(timeless(&[]));
    let pages = vec![
        raw_of(1, &[1], &["u9"]),
        raw_of(2, &[2], &["u9"]),
        raw_of(3, &[2], &[ME]),
        raw_of(4, &[], &[]),
    ];
    let (_, known) = choices(&s, 43, pages).await;
    let read = read_known(&s, Some(teams(Some(&[1]), false)), known).await;
    let mut db = s.state.db().unwrap();
    let ready = ready(&db, &read, None).unwrap();
    assert_eq!((ready.count, ready.left), (2, Departures::default()));
    start(&mut db, &read, &[], NOW).unwrap();
    assert_eq!(in_sprint(&db), [1, 3]);
    assert_eq!(place_of(&db, 2), None);
    let saved = sprint_teams::load(&db, "s43").unwrap();
    assert_eq!(saved, Some(choice(Some(&[1]), false, &[ME])));
}

#[tokio::test]
async fn other_teams_can_be_picked_for_a_synced_sprint() {
    let s = connected_as_me(timeless(&[]));
    let pages = || {
        vec![
            raw_of(1, &[1], &[]),
            raw_of(2, &[2], &[]),
            raw_of(3, &[2], &[]),
            raw_of(4, &[3], &[ME]),
        ]
    };
    let (_, known) = choices(&s, 43, pages()).await;
    let read = read_known(&s, None, known).await;
    {
        let mut db = s.state.db().unwrap();
        start(&mut db, &read, &[], NOW).unwrap();
        assert_eq!(in_sprint(&db), [1, 2, 3, 4]);
        plan(&db, &id_of(&db, 3));
    }

    let (_, known) = choices(&s, 43, pages()).await;
    let read = read_known(&s, Some(teams(Some(&[1]), false)), known).await;
    let mut db = s.state.db().unwrap();
    let ready = ready(&db, &read, None).unwrap();
    let left = Departures {
        deleted: 1,
        kept: 1,
    };
    assert_eq!((ready.count, ready.left), (2, left));
    start(&mut db, &read, &[], NOW).unwrap();
    assert_eq!(in_sprint(&db), [1, 4]);
    // The one with a day is a regular ticket now
    assert_eq!(place_of(&db, 2), None);
    let kept: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM tickets WHERE deleted_at IS NULL AND notion_page_id IS NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(kept, 1);
}

#[test]
fn a_ticket_follows_its_teams() {
    let db = timeless(&[43]);
    set_choice(&db, 43, Some(&choice(Some(&[1]), false, &[ME])));
    let apply = |page: Value| {
        apply_at(&db, &[fetched(page)], NOW);
        in_sprint(&db)
    };
    assert!(apply(raw_of(1, &[2], &[])).is_empty());
    assert_eq!(apply(raw_of(1, &[1], &[])), [1]);
    // Unknown: it stays
    assert_eq!(apply(raw(1, &[43], &[])), [1]);
    assert!(apply(raw_of(1, &[2], &[])).is_empty());
    assert_eq!(apply(raw_of(1, &[2], &[ME])), [1]);
    // Unknown: it isn't added
    assert_eq!(apply(raw(2, &[43], &[])), [1]);
}

#[test]
fn a_ticket_of_another_team_stays_in_its_synced_chantier() {
    let db = timeless(&[43]);
    set_synced(&db, "chantiers", "c1", true);
    set_choice(&db, 43, Some(&choice(Some(&[1]), false, &[])));
    let page = |teams: &[u32]| in_teams(raw(1, &[43], &[1]), teams);
    apply_at(&db, &[fetched(page(&[1]))], NOW);
    assert_eq!(place_of(&db, 1), Some((some("s43"), some("c1"))));
    apply_at(&db, &[fetched(page(&[2]))], NOW);
    assert_eq!(place_of(&db, 1), Some((None, some("c1"))));

    // Stopping the chantier doesn't leave it to the sprint
    let id = id_of(&db, 1);
    plan(&db, &id);
    let stop = synced_tickets::stop(&db, &[SyncScope::Chantier { id: "c1".into() }], NOW).unwrap();
    assert_eq!((stop.departures.kept, stop.synced), (1, 0));
    assert_eq!(row(&db, &id), (None, some("c1"), false, false));
}

#[test]
fn a_regular_ticket_is_not_touched() {
    let db = timeless(&[43]);
    set_choice(&db, 43, Some(&choice(Some(&[1]), false, &[])));
    insert_regular(&db, "mine", 5);
    apply_at(&db, &[fetched(raw_of(5, &[2], &[]))], NOW);
    assert!(!row(&db, "mine").3);
}

#[test]
fn a_sprint_without_a_page_has_no_choice() {
    let db = crate::database::open_test_database(&WORKSPACE);
    assert_eq!(sprint_teams::load(&db, "s1").unwrap(), None);
    let db = timeless(&[43]);
    set_choice(&db, 43, Some(&choice(Some(&[1]), false, &[ME])));
    assert_eq!(sprint_teams::columns(&db).unwrap().len(), 1);
    db.execute("UPDATE sprints SET notion_page_id = NULL", [])
        .unwrap();
    assert_eq!(sprint_teams::load(&db, "s43").unwrap(), None);
    assert!(sprint_teams::columns(&db).unwrap().is_empty());
}
