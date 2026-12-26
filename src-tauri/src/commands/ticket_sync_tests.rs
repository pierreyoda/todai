use serde_json::{json, Value};

use super::*;
use crate::{
    commands::{
        chantiers::{
            self,
            tests::{group, insert_chantier, setup as connected, workspace, NOW},
        },
        synced_tickets::{Departures, TicketSync},
        ticket_statuses::tests::shown,
        tickets::{query_tickets, TicketFilter},
    },
    models::core::TicketScope,
    notion::chantiers::tests::{schema_json as chantiers_schema_json, SOURCE},
    notion::tickets::{
        tests::{
            chantier_id, fetched, pull_id, pull_json, pull_url, schema_json, setup, ticket_id,
            ticket_json, CHANTIERS, TICKETS,
        },
        PullRequestPage, PullRequestPages,
    },
    testing::{ok, FakeServer},
};

const EDITED: i64 = 1_797_761_520;

/// A workspace with the chantiers `c1` and `c2`, linked to their page, and no synced ticket.
pub(in crate::commands) fn two_chantiers() -> Connection {
    let db = workspace();
    for n in [1, 2] {
        let id = format!("c{n}");
        insert_chantier(&db, &id, &id);
        db.execute(
            "UPDATE chantiers SET notion_page_id = ?2 WHERE id = ?1",
            (id, chantier_id(n).as_str()),
        )
        .unwrap();
    }
    db
}

/// The ticket `n`, once `change` changed its columns.
pub(in crate::commands) fn with(n: u32, change: impl FnOnce(&mut Value)) -> FetchedTicket {
    let mut page = ticket_json(n, &[]);
    change(&mut page["properties"]);
    fetched(page)
}

pub(in crate::commands) fn ticket(n: u32) -> FetchedTicket {
    with(n, |_| {})
}

pub(in crate::commands) fn status(id: &str) -> Value {
    json!({ "id": "sT", "type": "status", "status": { "id": id, "name": id, "color": "blue" } })
}

pub(in crate::commands) fn in_chantiers(ids: &[u32]) -> Value {
    let ids: Vec<Value> = ids
        .iter()
        .map(|n| json!({ "id": chantier_id(*n).as_str() }))
        .collect();
    json!({ "id": "rL%3Dt", "type": "relation", "has_more": false, "relation": ids })
}

/// All the pull requests that the pages of `tickets` give, as Notion then tells.
fn pull_requests(tickets: &[FetchedTicket]) -> PullRequests {
    let mut known = PullRequests::default();
    let pages = || tickets.iter().map(|ticket| &ticket.page);
    let asked = known.to_ask(pages(), false);
    let ids: HashSet<PageId> = pages()
        .filter_map(|page| page.pull_requests.clone())
        .flat_map(|it| it.ids)
        .collect();
    let pull = |id: PageId| {
        let n = u32::from_str_radix(&id.as_str()[24..], 16).unwrap();
        PullRequestPage {
            page_id: id,
            url: Some(pull_url(n)),
            tickets: Default::default(),
            created_at: "2026-12-15T09:00:00Z".parse().unwrap(),
        }
    };
    let mut answered: Vec<PullRequestPage> = ids.into_iter().map(pull).collect();
    for page in &mut answered {
        page.tickets.is_complete = true;
        let has = |ticket: &&crate::notion::tickets::TicketPage| {
            let mut pulls = ticket.pull_requests.iter().flat_map(|it| &it.ids);
            pulls.any(|id| *id == page.page_id)
        };
        page.tickets.ids = pages().filter(has).map(|it| it.page_id.clone()).collect();
    }
    let answered = PullRequestPages {
        pages: answered,
        is_complete: true,
    };
    known.add(pages(), &asked, Some(answered));
    known
}

pub(in crate::commands) fn chantier(id: &str) -> SyncScope {
    SyncScope::Chantier { id: id.into() }
}

pub(in crate::commands) fn stopped(deleted: u32, kept: u32, synced: u32) -> SyncStop {
    SyncStop {
        departures: Departures { deleted, kept },
        synced,
    }
}

/// The regular ticket `id`, to sync with the page of the ticket `n`.
pub(in crate::commands) fn picked(id: &str, n: u32) -> PickedTicket {
    PickedTicket {
        id: id.into(),
        page_id: ticket_id(n),
    }
}

/// All the tickets of `scope` are to be read.
pub(super) fn all_of(scope: SyncScope) -> ToRead {
    ToRead {
        scope,
        setup: setup(),
        teams: None,
        known: None,
    }
}

/// `tickets`, as read for the chantier `c<n>`.
fn read_for(n: u32, tickets: Vec<FetchedTicket>) -> ReadTickets {
    ReadTickets {
        workspace_id: "w".into(),
        scope: chantier(&format!("c{n}")),
        page_id: chantier_id(n),
        chantiers: ReadChantiers::new(),
        setup: setup(),
        teams: None,
        pull_requests: pull_requests(&tickets),
        tickets,
        others: Vec::new(),
        statuses: TicketStatusesInfo::default(),
        at: Timestamp::from_second(NOW - 60).unwrap(),
    }
}

pub(in crate::commands) fn start_with(db: &mut Connection, n: u32, tickets: Vec<FetchedTicket>) {
    start(db, &read_for(n, tickets), &[], NOW).unwrap();
}

/// The day of the tests about the sprints.
pub(in crate::commands) const TODAY: &str = "2026-12-22";

pub(in crate::commands) fn places(db: &Connection) -> Places {
    Places::load(db, TODAY.to_string().try_into().unwrap()).unwrap()
}

/// Applies what a check reads, at `now`.
pub(in crate::commands) fn apply_at(
    db: &Connection,
    tickets: &[FetchedTicket],
    now: i64,
) -> Departures {
    let mut sync = TicketSync {
        places: places(db),
        pull_requests: &pull_requests(tickets),
        now,
    };
    sync.apply(db, tickets).unwrap()
}

#[derive(Debug, Clone, PartialEq)]
pub(in crate::commands) struct Row {
    pub id: String,
    pub title: String,
    pub chantier_id: Option<String>,
    pub page: Option<String>,
    pub estimate: Option<(u32, String)>,
    pub started_at: Option<i64>,
    pub completed_at: Option<i64>,
    pub deleted: bool,
    pub updated_at: i64,
    pub links: Vec<String>,
}

/// All the tickets, in their order.
pub(in crate::commands) fn rows(db: &Connection) -> Vec<Row> {
    let mut statement = db
        .prepare("SELECT * FROM tickets ORDER BY position, id")
        .unwrap();
    let rows = statement.query_map([], |row| {
        let id: String = row.get("id")?;
        let mut links = db.prepare(
            "SELECT url FROM ticket_links WHERE ticket_id = ?1 ORDER BY kind = 'notion' DESC, url",
        )?;
        let links = links.query_map([&id], |row| row.get(0))?;
        let estimate: Option<u32> = row.get("estimate")?;
        Ok(Row {
            links: links.collect::<rusqlite::Result<_>>()?,
            id,
            title: row.get("title")?,
            chantier_id: row.get("chantier_id")?,
            page: row.get("notion_page_id")?,
            estimate: estimate.zip(row.get("estimate_unit")?),
            started_at: row.get("started_at")?,
            completed_at: row.get("completed_at")?,
            deleted: row.get::<_, Option<i64>>("deleted_at")?.is_some(),
            updated_at: row.get("updated_at")?,
        })
    });
    rows.unwrap().map(|row| row.unwrap()).collect()
}

pub(in crate::commands) fn page_url(n: u32) -> String {
    format!("https://www.notion.so/Ticket-{}", ticket_id(n).as_str())
}

/// A regular ticket with a link to the page of the ticket `n`.
pub(in crate::commands) fn insert_regular(db: &Connection, id: &str, n: u32) {
    db.execute(
        "INSERT INTO tickets (id, title, day, description, position, completed_at, created_at, updated_at)
         VALUES (?1, 'Mine', '2026-12-22', 'Notes', '80', 9, 5, 5)",
        [id],
    )
    .unwrap();
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, created_at)
         VALUES ('link-' || ?1, ?1, ?2, 'notion', ?3, 5)",
        [id, &page_url(n), ticket_id(n).as_str()],
    )
    .unwrap();
}

pub(in crate::commands) fn plan(db: &Connection, id: &str) {
    db.execute("UPDATE tickets SET day = '2026-12-22' WHERE id = ?1", [id])
        .unwrap();
}

#[test]
fn a_start_creates_all_the_tickets_with_what_their_page_tells() {
    let mut db = two_chantiers();
    let tickets = vec![
        fetched(ticket_json(1, &[7, 8])),
        with(2, |page| {
            page["Status"] = status("released");
            page["Points"]["number"] = Value::Null;
            page["Name"]["title"] = json!([]);
        }),
        with(3, |page| page["Status"] = status("todo")),
    ];
    start_with(&mut db, 1, tickets);
    let rows = rows(&db);
    let first = &rows[0];
    assert_eq!(first.title, "Ticket 1");
    assert_eq!(first.chantier_id.as_deref(), Some("c1"));
    assert_eq!(first.page.as_deref(), Some(ticket_id(1).as_str()));
    assert_eq!(first.estimate, Some((3, "points".into())));
    assert_eq!((first.started_at, first.completed_at), (Some(EDITED), None));
    assert_eq!(first.links, [page_url(1), pull_url(7), pull_url(8)]);
    let second = &rows[1];
    assert_eq!((&*second.title, &second.estimate), ("Untitled", &None));
    assert_eq!(
        (second.started_at, second.completed_at),
        (None, Some(EDITED))
    );
    assert_eq!((rows[2].started_at, rows[2].completed_at), (None, None));
    // The link shows what Notion told without asking again
    let fetched: Vec<Option<i64>> = db
        .prepare("SELECT fetched_at FROM ticket_links WHERE kind = 'notion'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(|it| it.unwrap())
        .collect();
    assert_eq!(fetched, [Some(NOW); 3]);
    assert_eq!(setup::load_tickets(&db).unwrap(), Some(setup()));
    let known: i64 = db
        .query_row("SELECT COUNT(url) FROM notion_pull_requests", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(known, 2);
}

#[test]
fn two_members_get_the_same_tickets_and_links() {
    let ids = |_| {
        let mut db = two_chantiers();
        start_with(&mut db, 1, vec![fetched(ticket_json(1, &[7]))]);
        let mut statement = db
            .prepare("SELECT id FROM tickets UNION ALL SELECT id FROM ticket_links ORDER BY id")
            .unwrap();
        let ids = statement.query_map([], |row| row.get::<_, String>(0));
        ids.unwrap().map(|id| id.unwrap()).collect::<Vec<_>>()
    };
    let [first, second] = [1, 2].map(ids);
    assert_eq!(first.len(), 3);
    assert_eq!(first, second);
}

#[test]
fn only_the_picked_regular_tickets_are_synced() {
    let mut db = two_chantiers();
    insert_regular(&db, "picked", 1);
    insert_regular(&db, "left", 2);
    let read = read_for(1, vec![ticket(1), ticket(2)]);
    let linked = ready(&db, &read, None).unwrap().linked;
    let shown: Vec<_> = linked
        .iter()
        .map(|it| (&*it.id, &*it.page_title, it.completed, it.is_page_finished))
        .collect();
    assert_eq!(
        shown,
        [
            ("picked", "Ticket 1", true, false),
            ("left", "Ticket 2", true, false)
        ]
    );
    let left = rows(&db).into_iter().find(|row| row.id == "left");
    start(&mut db, &read, &[picked("picked", 1)], NOW).unwrap();
    let rows = rows(&db);
    assert_eq!(rows.len(), 3);
    assert_eq!(rows.iter().find(|row| row.id == "left"), left.as_ref());
    let picked = rows.iter().find(|row| row.id == "picked").unwrap();
    assert_eq!(
        (&*picked.title, picked.completed_at, &picked.links),
        ("Ticket 1", None, &vec![page_url(1)])
    );
    let (day, description): (String, String) = db
        .query_row(
            "SELECT day, description FROM tickets WHERE id = 'picked'",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((&*day, &*description), ("2026-12-22", "Notes"));
}

#[test]
fn a_ticket_with_links_to_two_pages_becomes_the_one_picked() {
    for (n, other) in [(1, 2), (2, 1)] {
        let mut db = two_chantiers();
        insert_regular(&db, "mine", 1);
        db.execute(
            "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, created_at)
             VALUES ('second', 'mine', ?1, 'notion', ?2, 5)",
            (page_url(2), ticket_id(2).as_str()),
        )
        .unwrap();
        let read = read_for(1, vec![ticket(1), ticket(2)]);
        let linked = ready(&db, &read, None).unwrap().linked;
        let shown: Vec<_> = linked
            .into_iter()
            .map(|it| picked(&it.id, if it.page_id == ticket_id(1) { 1 } else { 2 }))
            .collect();
        assert_eq!(shown, [picked("mine", 1), picked("mine", 2)]);
        assert!(start(&mut db, &read, &shown, NOW).is_err());

        start(&mut db, &read, &[picked("mine", n)], NOW).unwrap();
        let rows = rows(&db);
        assert_eq!(rows.len(), 2);
        let title = |is_mine: bool| {
            let row = rows.iter().find(|row| (row.id == "mine") == is_mine);
            row.unwrap().title.clone()
        };
        assert_eq!(title(true), format!("Ticket {n}"));
        assert_eq!(title(false), format!("Ticket {other}"));
    }
}

#[test]
fn a_start_that_fails_changes_nothing() {
    let mut db = two_chantiers();
    insert_regular(&db, "a", 1);
    insert_regular(&db, "b", 1);
    let read = read_for(1, vec![ticket(1), ticket(2)]);
    let before = rows(&db);
    for other in [picked("b", 1), picked("unknown", 2), picked("b", 2)] {
        assert!(start(&mut db, &read, &[picked("a", 1), other], NOW).is_err());
        assert_eq!(rows(&db), before);
        assert!(synced_chantiers(&db).unwrap().is_empty());
    }
    let mut other = setup();
    other.weight_column = None;
    set_setup(&mut db, other, NOW).unwrap();
    assert!(start(&mut db, &read, &[], NOW).is_err());
    assert_eq!(rows(&db), before);
}

#[test]
fn a_stop_deletes_the_tickets_that_nobody_used_and_a_start_brings_them_back() {
    let mut db = two_chantiers();
    insert_regular(&db, "mine", 4);
    let tickets = || {
        vec![
            fetched(ticket_json(1, &[7])),
            ticket(2),
            ticket(3),
            ticket(4),
        ]
    };
    start(&mut db, &read_for(1, tickets()), &[picked("mine", 4)], NOW).unwrap();
    let ids: Vec<String> = rows(&db).into_iter().map(|row| row.id).collect();
    let of = |n: u32| {
        rows(&db)
            .into_iter()
            .find(|row| row.page.as_deref() == Some(ticket_id(n).as_str()))
            .unwrap()
            .id
    };
    let (planned, linked) = (of(2), of(3));
    plan(&db, &planned);
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, created_at) VALUES ('l', ?1, 'https://a.b', 'url', 1)",
        [&linked],
    )
    .unwrap();
    // The one of the user is theirs, even without anything else
    db.execute(
        "UPDATE tickets SET day = NULL, description = NULL WHERE id = 'mine'",
        [],
    )
    .unwrap();
    let expected = stopped(1, 3, 0);
    assert_eq!(count_stop(&db, &chantier("c1")).unwrap(), expected);
    assert_eq!(
        synced_tickets::stop(&db, &[chantier("c1")], NOW + 1).unwrap(),
        expected
    );
    assert!(synced_chantiers(&db).unwrap().is_empty());
    for row in rows(&db) {
        assert_eq!((row.page, row.chantier_id.as_deref()), (None, Some("c1")));
        assert_eq!(row.deleted, row.title == "Ticket 1");
    }

    let read = read_for(1, tickets());
    let linked: Vec<PickedTicket> = ready(&db, &read, None)
        .unwrap()
        .linked
        .into_iter()
        .map(|LinkedTicket { id, page_id, .. }| PickedTicket { id, page_id })
        .collect();
    assert_eq!(linked.len(), 3);
    start(&mut db, &read, &linked, NOW + 2).unwrap();
    let rows = rows(&db);
    assert_eq!(
        rows.iter().map(|row| row.id.clone()).collect::<Vec<_>>(),
        ids
    );
    assert!(rows.iter().all(|row| !row.deleted && row.page.is_some()));
}

#[test]
fn a_page_that_has_a_regular_ticket_from_an_earlier_start_gets_another_one() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![fetched(ticket_json(1, &[7]))]);
    plan(&db, &rows(&db)[0].id);
    synced_tickets::stop(&db, &[chantier("c1")], NOW).unwrap();
    start_with(&mut db, 1, vec![fetched(ticket_json(1, &[7]))]);
    let rows = rows(&db);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].links, rows[1].links);
    // Still recognized as the one of the page
    let expected = stopped(1, 0, 0);
    assert_eq!(count_stop(&db, &chantier("c1")).unwrap(), expected);
}

#[test]
fn an_unlinked_or_deleted_chantier_and_a_stopped_database_stop_the_synchronization() {
    let stops: [&dyn Fn(&mut Connection); 2] =
        [&|db| chantiers::unlink(db, "c1", NOW).unwrap(), &|db| {
            chantiers::stop_database(db, NOW).unwrap()
        }];
    for stop in stops {
        let mut db = two_chantiers();
        start_with(&mut db, 1, vec![ticket(1)]);
        stop(&mut db);
        assert!(rows(&db)[0].deleted);
        let synced: i64 = db
            .query_row("SELECT SUM(sync_tickets) FROM chantiers", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(synced, 0);
    }
}

#[test]
fn another_database_stops_the_synchronization_but_not_another_column() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1)]);
    let mut other = setup();
    other.weight_column = None;
    set_setup(&mut db, other.clone(), NOW).unwrap();
    assert_eq!(synced_chantiers(&db).unwrap().len(), 1);
    other.data_source_id = "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c99"
        .to_string()
        .try_into()
        .unwrap();
    set_setup(&mut db, other.clone(), NOW).unwrap();
    assert!(synced_chantiers(&db).unwrap().is_empty());
    assert_eq!(setup::load_tickets(&db).unwrap(), Some(other));
}

#[test]
fn a_check_gives_new_values_but_keeps_those_of_todai() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1), ticket(2)]);
    let id = rows(&db)[0].id.clone();
    db.execute(
        "UPDATE tickets SET day = '2026-12-22', assignee = 'mona', description = 'Notes', updated_by = 'mona'",
        [],
    )
    .unwrap();
    // Nothing to share
    apply_at(&db, &[ticket(1), ticket(2)], NOW + 1);
    assert!(rows(&db).iter().all(|row| row.updated_at == NOW));

    let changed = with(1, |page| {
        page["Name"]["title"] = json!([{ "plain_text": "Renamed" }]);
        page["Status"] = status("released");
        page["Points"]["number"] = Value::Null;
    });
    apply_at(&db, &[changed], NOW + 2);
    let after = rows(&db);
    assert_eq!(
        (&*after[0].title, after[0].updated_at),
        ("Renamed", NOW + 2)
    );
    assert_eq!(after[0].completed_at, Some(EDITED));
    // Back in Doing once open again
    assert_eq!(after[0].started_at, Some(EDITED));
    // It was the weight
    assert_eq!(after[0].estimate, None);
    assert_eq!(after[1].updated_at, NOW);
    let kept: (String, String, String) = db
        .query_row(
            "SELECT day, assignee, description FROM tickets WHERE id = ?1",
            [&id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(
        (&*kept.0, &*kept.1, &*kept.2),
        ("2026-12-22", "mona", "Notes")
    );

    // An estimate of the user, once there's no weight
    db.execute(
        "UPDATE tickets SET estimate = 90, estimate_unit = 'minutes' WHERE id = ?1",
        [&id],
    )
    .unwrap();
    let reopened = with(1, |page| {
        page["Status"] = status("todo");
        page["Points"]["number"] = Value::Null;
    });
    apply_at(&db, &[reopened], NOW + 3);
    let after = &rows(&db)[0];
    assert_eq!(after.estimate, Some((90, "minutes".into())));
    assert_eq!((after.started_at, after.completed_at), (None, None));
}

#[test]
fn a_ticket_follows_its_page_to_another_synced_chantier_or_leaves() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1), ticket(2), ticket(3)]);
    let ids: Vec<String> = rows(&db).into_iter().map(|row| row.id).collect();
    plan(&db, &ids[0]);
    plan(&db, &ids[1]);
    let moved = |n: u32, to: &[u32]| with(n, |page| page["Chantiers"] = in_chantiers(to));

    // Notion gives only the first 25: maybe still there
    let unknown = with(1, |page| {
        page["Chantiers"] = in_chantiers(&[3]);
        page["Chantiers"]["has_more"] = json!(true);
    });
    assert_eq!(apply_at(&db, &[unknown], NOW + 1), Departures::default());
    assert_eq!(rows(&db)[0].chantier_id.as_deref(), Some("c1"));

    start_with(&mut db, 2, vec![moved(1, &[2])]);
    let first = &rows(&db)[0];
    assert_eq!(
        (&first.id, first.chantier_id.as_deref()),
        (&ids[0], Some("c2"))
    );

    let left = apply_at(&db, &[moved(2, &[]), moved(3, &[3])], NOW + 2);
    assert_eq!(
        left,
        Departures {
            deleted: 1,
            kept: 1
        }
    );
    let after = rows(&db);
    assert_eq!((&after[1].page, &after[1].chantier_id), (&None, &None));
    assert!(!after[1].deleted && after[2].deleted);
    assert_eq!(after[1].links, [page_url(2)]);

    // It comes back
    apply_at(&db, &[ticket(3)], NOW + 3);
    let last = &rows(&db)[2];
    assert!(!last.deleted && last.id == ids[2] && last.page.is_some());
}

#[test]
fn a_page_in_the_trash_leaves() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1)]);
    let mut page = ticket_json(1, &[]);
    page["in_trash"] = json!(true);
    let left = apply_at(&db, &[fetched(page)], NOW);
    assert_eq!(left.deleted, 1);
}

#[test]
fn a_ticket_of_two_synced_chantiers_stays_in_the_first_one() {
    let mut db = two_chantiers();
    let both = || with(1, |page| page["Chantiers"] = in_chantiers(&[2, 1]));
    start_with(&mut db, 1, vec![both()]);
    let read = read_for(
        2,
        vec![
            both(),
            with(2, |page| page["Chantiers"] = in_chantiers(&[2])),
        ],
    );
    let ready = ready(&db, &read, None).unwrap();
    assert_eq!((ready.count, ready.elsewhere), (2, 1));
    start(&mut db, &read, &[], NOW).unwrap();
    let chantiers: Vec<Option<String>> = rows(&db).into_iter().map(|row| row.chantier_id).collect();
    assert_eq!(chantiers, [Some("c1".into()), Some("c2".into())]);
}

#[test]
fn a_ticket_that_the_user_deleted_stays_deleted_until_restored() {
    let mut db = two_chantiers();
    start_with(&mut db, 1, vec![ticket(1), ticket(2)]);
    let id = rows(&db)[0].id.clone();
    plan(&db, &id);
    db.execute("UPDATE tickets SET deleted_at = 1 WHERE id = ?1", [&id])
        .unwrap();
    apply_at(&db, &[ticket(1), ticket(2)], NOW);
    assert_eq!(rows(&db).len(), 2);
    assert!(rows(&db)[0].deleted);
    assert_eq!(
        ready(&db, &read_for(1, vec![ticket(1)]), None)
            .unwrap()
            .deleted,
        1
    );

    assert_eq!(restore(&mut db, &chantier("c1"), NOW).unwrap(), 1);
    let first = &rows(&db)[0];
    assert!(!first.deleted && first.page.is_some());
    let full: Option<i64> = db
        .query_row(
            "SELECT fully_checked_at FROM chantier_ticket_checks",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(full, None);
    assert_eq!(restore(&mut db, &chantier("c1"), NOW).unwrap(), 0);
}

#[test]
fn a_ticket_has_the_links_to_the_pull_requests_of_its_page() {
    let mut db = two_chantiers();
    insert_regular(&db, "mine", 1);
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, github_owner, github_repo, github_number, created_at)
         VALUES ('l', 'mine', ?1, 'github_pull', 'octocat', 'hello-world', 7, 1)",
        [pull_url(7)],
    )
    .unwrap();
    let read = read_for(1, vec![fetched(ticket_json(1, &[7, 8]))]);
    start(&mut db, &read, &[picked("mine", 1)], NOW).unwrap();
    // Once each
    let links = || rows(&db).remove(0).links;
    assert_eq!(links(), [page_url(1), pull_url(7), pull_url(8)]);

    apply_at(&db, &[fetched(ticket_json(1, &[9]))], NOW + 1);
    // The one of the user stays
    assert_eq!(links(), [page_url(1), pull_url(7), pull_url(9)]);
    assert_eq!(rows(&db)[0].updated_at, NOW + 1);

    // Unknown ones: maybe those of the links
    let mut sync = TicketSync {
        places: places(&db),
        pull_requests: &PullRequests::default(),
        now: NOW + 2,
    };
    sync.apply(&db, &[fetched(ticket_json(1, &[10]))]).unwrap();
    assert_eq!(links(), [page_url(1), pull_url(7), pull_url(9)]);
    assert_eq!(rows(&db)[0].updated_at, NOW + 1);
}

#[test]
fn asks_only_for_the_pull_requests_that_are_unknown() {
    let db = two_chantiers();
    let mut long = ticket_json(3, &[7]);
    long["properties"]["Pull Requests"]["has_more"] = json!(true);
    let tickets = [
        fetched(ticket_json(1, &[7])),
        fetched(ticket_json(2, &[8, 9])),
        fetched(long),
        ticket(4),
    ];
    let pages = || tickets.iter().map(|ticket| &ticket.page);
    let load = || PullRequests::load(&db, pages()).unwrap();
    let mut known = load();
    let asked = known.to_ask(pages(), false);
    assert_eq!(asked, [1, 2, 3].map(ticket_id));
    let page = |n: u32, of: &[u32]| {
        crate::notion::tickets::parse_pull_request("bA%3Ec", &pull_json(n, of)).unwrap()
    };
    let answered = PullRequestPages {
        pages: vec![page(7, &[1, 3]), page(8, &[2]), page(20, &[3])],
        is_complete: true,
    };
    known.add(pages(), &asked, Some(answered));
    known.save(&db).unwrap();
    let missing: Option<String> = db
        .query_row(
            "SELECT url FROM notion_pull_requests WHERE page_id = ?1",
            [pull_id(9).as_str()],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(missing, None);
    // Once the token can't read them: only the unknown ones have no address, and the others stay
    db.execute("UPDATE chantiers SET sync_tickets = 1 WHERE id = 'c1'", [])
        .unwrap();
    let mut unreadable = load();
    unreadable.add(pages(), &[ticket_id(3)], None);
    let mut sync = TicketSync {
        places: places(&db),
        pull_requests: &unreadable,
        now: NOW,
    };
    db.execute_batch("SAVEPOINT before").unwrap();
    sync.apply(&db, &tickets[2..3]).unwrap();
    assert_eq!(rows(&db)[0].links, [page_url(3), pull_url(7)]);
    db.execute_batch("ROLLBACK TO before").unwrap();
    // A ticket with more than its page gives is always asked for
    assert_eq!(load().to_ask(pages(), false), [ticket_id(3)]);
    assert_eq!(load().to_ask(pages(), true), [2, 3].map(ticket_id));

    let mut sync = TicketSync {
        places: places(&db),
        pull_requests: &known,
        now: NOW,
    };
    sync.apply(&db, &tickets).unwrap();
    assert_eq!(rows(&db)[2].links, [page_url(3), pull_url(20), pull_url(7)]);
}

/// The schema of the database of the chantiers, with a relation to the one of the tickets.
fn chantiers_schema() -> Value {
    let mut schema = chantiers_schema_json();
    schema["properties"]["Work"] = json!({ "id": "tI", "type": "relation", "relation": {
        "data_source_id": TICKETS, "type": "dual_property",
        "dual_property": { "synced_property_id": "rL%3Dt", "synced_property_name": "Chantiers" },
    }});
    schema
}

/// The schema of the database of the tickets, whose relation is to the one of the chantiers.
fn tickets_schema() -> Value {
    let text = schema_json().to_string().replace(CHANTIERS, SOURCE);
    serde_json::from_str(&text).unwrap()
}

#[tokio::test]
async fn the_database_of_the_tickets_is_suggested_with_its_columns() {
    let s = connected(two_chantiers());
    let server = FakeServer::serve(vec![
        ok(chantiers_schema().to_string()),
        ok(tickets_schema().to_string()),
        ok(chantiers_schema_json().to_string()),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let found = choices(&s.state, &notion, &s.secrets, None).await.unwrap();
    assert_eq!(found.databases.len(), 1);
    assert_eq!(found.data_source_id.unwrap().as_str(), TICKETS);
    let columns = found.columns.unwrap();
    assert_eq!(columns.suggested.chantier.as_deref(), Some("rL%3Dt"));
    assert_eq!(columns.suggested.pull_requests.as_deref(), Some("pR%40q"));
    // Without any relation
    let found = choices(&s.state, &notion, &s.secrets, None).await.unwrap();
    assert!(found.databases.is_empty() && found.columns.is_none());
}

#[tokio::test]
async fn the_tickets_are_read_then_written_once_confirmed() {
    let s = connected(two_chantiers());
    let server = FakeServer::serve(vec![
        ok(schema_json().to_string()),
        group(vec![ticket_json(1, &[7]), ticket_json(2, &[])]),
        group(vec![pull_json(7, &[1])]),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    let read = read(
        &s.state,
        &notion,
        &s.secrets,
        all_of(chantier("c1")),
        |_| {},
    );
    let read = read.await.unwrap();
    let mut db = s.state.db().unwrap();
    assert!(rows(&db).is_empty());
    let ready = ready(&db, &read, None).unwrap();
    assert_eq!((ready.count, ready.finished), (2, 0));
    start(&mut db, &read, &[], NOW).unwrap();
    assert_eq!(rows(&db)[0].links, [page_url(1), pull_url(7)]);
    assert_eq!(shown(&db), ["todo", "doing", "released", "dropped"]);
    // Todai only reads
    let paths: Vec<String> = server.requests().into_iter().map(|it| it.path).collect();
    assert!(paths[1..].iter().all(|path| path.contains("/query")));
}

#[tokio::test]
async fn nothing_starts_unless_all_the_tickets_are_read() {
    let s = connected(two_chantiers());
    let unreadable = json!({ "object": "page", "id": "x" });
    let mut without_status = schema_json();
    let columns = without_status["properties"].as_object_mut().unwrap();
    columns.remove("Status");
    let server = FakeServer::serve(vec![
        ok(schema_json().to_string()),
        group(vec![ticket_json(1, &[]), unreadable]),
        ok(without_status.to_string()),
    ]);
    let notion = Notion::with_endpoint(&server.url).unwrap();
    for reason in ["could not be read", "\"Status\" is no longer"] {
        let read = read(
            &s.state,
            &notion,
            &s.secrets,
            all_of(chantier("c1")),
            |_| {},
        );
        let error = read.await.err().unwrap().to_string();
        assert!(error.contains(reason), "{error}");
    }
}

#[test]
fn a_synced_ticket_tells_what_comes_from_notion() {
    let mut db = two_chantiers();
    let tickets = vec![
        fetched(ticket_json(1, &[7])),
        with(2, |page| page["Points"]["number"] = Value::Null),
    ];
    start_with(&mut db, 1, tickets);
    insert_regular(&db, "mine", 9);
    db.execute(
        "INSERT INTO ticket_links (id, ticket_id, url, kind, created_at)
         SELECT 'added', id, 'https://o.r', 'url', 9 FROM tickets WHERE title = 'Ticket 2'",
        [],
    )
    .unwrap();

    let all = TicketFilter::ids(&rows(&db).into_iter().map(|row| row.id).collect::<Vec<_>>());
    let tickets = query_tickets(&db, &all).unwrap();
    let ticket = |title: &str| tickets.iter().find(|it| it.title == title).unwrap();
    let decides = |title: &str| {
        let page = ticket(title).notion.as_ref();
        page.map(|page| (page.decides.progress, page.decides.estimate))
    };
    let from_notion = |title: &str| -> Vec<bool> {
        let links = ticket(title).links.iter();
        links.map(|link| link.from_notion).collect()
    };
    assert_eq!(decides("Ticket 1"), Some((true, true)));
    assert_eq!(from_notion("Ticket 1"), [true, true]);
    assert_eq!(decides("Ticket 2"), Some((true, false)));
    let mut links = from_notion("Ticket 2");
    links.sort();
    assert_eq!(links, [false, true]);
    // A regular one, even with a link to a page
    assert_eq!(decides("Mine"), None);
    assert_eq!(from_notion("Mine"), [false]);
}

/// Syncs the tickets of a real chantier, then those of the current sprint, and checks them again: only read, for a
/// workspace in memory. The chantier is the one that has the most tickets, or `TODAI_TEST_NOTION_CHANTIER` (the ID of its
/// page). Prints how many there are, and how long it took, but none of them. To run as
/// `real_notion_gives_the_pages_of_a_database`.
#[tokio::test]
#[ignore = "reads a database of notion.com with a token of the user's login keychain"]
async fn real_notion_syncs_the_tickets_of_a_chantier_and_of_a_sprint() {
    use std::time::Instant;

    use jiff::SignedDuration;

    use crate::{
        commands::{
            chantier_refresh::tests::TokenOf, sprints::tests::get_suggested,
            ticket_refresh::refresh,
        },
        notion::{client::tests::real_database, KEYCHAIN_SERVICE},
        secrets::Keychain,
    };

    let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
    let id = variable("TODAI_TEST_NOTION_WORKSPACE");
    let secrets = TokenOf {
        keychain: Keychain::new(KEYCHAIN_SERVICE),
        workspace_id: id.clone(),
    };
    let notion = Notion::new().unwrap();
    let title = variable("TODAI_TEST_NOTION_DATABASE");
    let database = real_database(&notion, &secrets, &id, &title).await;
    let page_id = match std::env::var("TODAI_TEST_NOTION_CHANTIER") {
        Ok(page_id) => PageId::try_from(page_id).unwrap(),
        Err(_) => {
            let all = notion.fetch_chantiers(&secrets, &id, &database, None, |_| {});
            let pages = all.await.unwrap().unwrap().pages;
            let biggest = pages.into_iter().max_by_key(|page| page.ticket_count);
            biggest.unwrap().page_id
        }
    };

    let db = workspace();
    setup::save(&db, Some(&database), NOW).unwrap();
    insert_chantier(&db, "c", "c");
    db.execute(
        "UPDATE chantiers SET notion_page_id = ?1",
        [page_id.as_str()],
    )
    .unwrap();
    let s = connected(db);
    let found = choices(&s.state, &notion, &secrets, None).await.unwrap();
    let source = found.data_source_id.unwrap();
    let tickets = found.columns.unwrap().confirmed(&source).unwrap();

    set_setup(&mut s.state.db().unwrap(), tickets.clone(), NOW).unwrap();
    get_suggested(&s.state, &notion, &secrets).await;

    let count = |sql: &str| -> i64 {
        let db = s.state.db().unwrap();
        db.query_row(sql, [], |row| row.get(0)).unwrap()
    };
    let today = Timestamp::now().to_string()[..10].to_string();
    let sprint: String = {
        let db = s.state.db().unwrap();
        let sql = "SELECT id FROM sprints WHERE notion_page_id IS NOT NULL AND ?1 BETWEEN start_day AND end_day";
        let current = db.query_row(sql, [&today], |row| row.get(0));
        current.expect("A sprint in progress")
    };
    let scopes = [
        (chantier("c"), TicketScope::Chantier { id: "c".into() }),
        (
            SyncScope::Sprint { id: sprint.clone() },
            TicketScope::Sprint { id: sprint },
        ),
    ];
    let mut now = Timestamp::now();
    for (synced, shown) in scopes {
        println!("{}", synced.table());
        let timer = Instant::now();
        let read = read(
            &s.state,
            &notion,
            &secrets,
            ToRead {
                setup: tickets.clone(),
                ..all_of(synced.clone())
            },
            |_| {},
        );
        let read = read.await.unwrap();
        println!(
            "{} tickets and {} more chantiers read in {:?}",
            read.tickets.len(),
            read.chantiers.len(),
            timer.elapsed()
        );
        let timer = Instant::now();
        start(&mut s.state.db().unwrap(), &read, &[], NOW).unwrap();
        println!("Started in {:?}", timer.elapsed());
        println!(
            "Now {} tickets, {} completed, {} pull requests",
            count("SELECT count(*) FROM tickets"),
            count("SELECT count(*) FROM tickets WHERE completed_at IS NOT NULL"),
            count("SELECT count(*) FROM ticket_links WHERE kind = 'github_pull'"),
        );
        let timer = Instant::now();
        let filter = TicketFilter::scope(&shown, &Default::default());
        let listed = query_tickets(&s.state.db().unwrap(), &filter).unwrap();
        println!("{} listed in {:?}", listed.len(), timer.elapsed());

        for (name, force) in [("Full", true), ("Quick", false)] {
            let timer = Instant::now();
            let outcome = refresh(&s.state, &notion, &secrets, &synced, force, now);
            let outcome = outcome.await.unwrap();
            println!("{name} check in {:?}", timer.elapsed());
            assert!(outcome.is_read && outcome.problem.is_none(), "{outcome:?}");
            assert_eq!(outcome.left, Departures::default());
            now = now.checked_add(SignedDuration::from_mins(6)).unwrap();
        }
    }
}
