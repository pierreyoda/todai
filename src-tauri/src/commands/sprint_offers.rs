//! The tickets to move to the sprint that they're in in Notion: only offered, as the user plans their tickets in todai.

use std::collections::HashMap;

use jiff::Timestamp;
use rusqlite::{named_params, Connection};
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        sprints::{today, IS_FROM_NOTION},
        tickets::{query_tickets, Me, TicketFilter},
    },
    errors::Result,
    models::core::{Day, Ticket},
    state::AppState,
};

/// The tickets to move to a sprint.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct SprintOffer {
    pub sprint_id: String,
    /// In the order of the workspace.
    pub tickets: Vec<Ticket>,
}

/// Lists the incomplete tickets that Notion tells are in another sprint than in todai, by the sprint to move them to:
/// the current one, else the next one that they're in. The soonest sprint first, without those that have none.
#[tauri::command]
pub async fn list_sprint_offers(state: State<'_, AppState>) -> Result<Vec<SprintOffer>> {
    let me = Me::load(&state.app_db())?;
    let db = state.db()?;
    offers(&db, &me, &today()?)
}

/// Doesn't offer the tickets `ids` for the sprint `sprint_id` anymore. Only told on this computer.
#[tauri::command]
pub async fn refuse_sprint_offer(
    state: State<'_, AppState>,
    ids: Vec<String>,
    sprint_id: String,
) -> Result<()> {
    let mut db = state.db()?;
    refuse(&mut db, &ids, &sprint_id, Timestamp::now().as_second())
}

pub(super) fn offers(db: &Connection, me: &Me, today: &Day) -> Result<Vec<SprintOffer>> {
    let [login, user_id] = TicketFilter::params_of(me);
    // A ticket can be in several sprints of Notion: being in one of those that aren't over is enough.
    let mut statement = db.prepare_cached(&format!(
        "WITH open AS (
             SELECT id, start_day, end_day FROM sprints
             WHERE end_day >= ?3 AND deleted_at IS NULL AND {IS_FROM_NOTION}
         ),
         ranked AS (
             SELECT ticket_id, sprint_id, page_id, start_day, end_day,
                 ROW_NUMBER() OVER (PARTITION BY ticket_id ORDER BY start_day, end_day, sprint_id) AS rank
             FROM ticket_sprint_pages
             JOIN open ON open.id = sprint_id
         )
         SELECT ranked.sprint_id, tickets.id
         FROM ranked
         JOIN tickets ON tickets.id = ticket_id
         WHERE rank = 1
             AND completed_at IS NULL
             AND NOT EXISTS (
                 SELECT 1 FROM ranked AS other
                 WHERE other.ticket_id = tickets.id AND other.sprint_id = tickets.sprint_id
             )
             AND NOT EXISTS (
                 SELECT 1 FROM sprint_refusals
                 WHERE sprint_refusals.page_id = ranked.page_id AND sprint_refusals.ticket_id = tickets.id
             )
             AND {}
         ORDER BY start_day, end_day, ranked.sprint_id",
        TicketFilter::MINE
    ))?;
    let rows = statement
        .query_map([&login, &user_id, &today.raw], |row| {
            Ok((row.get(0)?, row.get(1)?))
        })?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;

    let mut offers: Vec<SprintOffer> = Vec::new();
    let mut sprint_of = HashMap::new();
    for (sprint_id, ticket_id) in rows {
        if offers.last().map(|offer| &offer.sprint_id) != Some(&sprint_id) {
            offers.push(SprintOffer {
                sprint_id,
                tickets: Vec::new(),
            });
        }
        sprint_of.insert(ticket_id, offers.len() - 1);
    }
    let ids: Vec<String> = sprint_of.keys().cloned().collect();
    for ticket in query_tickets(db, &TicketFilter::ids(&ids))? {
        if let Some(index) = sprint_of.get(&ticket.id) {
            offers[*index].tickets.push(ticket);
        }
    }
    Ok(offers)
}

fn refuse(db: &mut Connection, ids: &[String], sprint_id: &str, now: i64) -> Result<()> {
    let transaction = db.transaction()?;
    for id in ids {
        transaction
            .prepare_cached(
                "INSERT INTO sprint_refusals (page_id, ticket_id, refused_at)
                 SELECT notion_page_id, :ticket_id, :now FROM sprints
                 WHERE id = :sprint_id AND notion_page_id IS NOT NULL
                 ON CONFLICT (page_id, ticket_id) DO NOTHING",
            )?
            .execute(named_params! { ":ticket_id": id, ":sprint_id": sprint_id, ":now": now })?;
    }
    transaction.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{commands::sprints::tests::in_use, notion::sprints::tests::sprint_id};

    const NOTION_USER: &str = "u1";
    const TODAY: &str = "2026-12-22";

    fn day(day: &str) -> Day {
        day.to_string().try_into().unwrap()
    }

    fn me() -> Me {
        Me {
            login: Some("ada".into()),
            notion_user_id: Some(NOTION_USER.into()),
        }
    }

    /// The ID of the sprint of the `n`th page.
    fn id_of(db: &Connection, n: u32) -> String {
        db.query_row(
            "SELECT id FROM sprints WHERE notion_page_id = ?1",
            [sprint_id(n).as_str()],
            |row| row.get(0),
        )
        .unwrap()
    }

    /// A ticket whose page is in the sprints `sprints` in Notion, synced if `person` is set: assigned to them.
    fn insert(db: &Connection, id: &str, sprints: &[u32], person: Option<&str>) {
        let page = format!("{:0>32}", hex(id));
        db.execute(
            "INSERT INTO tickets (id, title, position, notion_page_id, created_at, updated_at)
             VALUES (?1, ?1, ?1, ?2, 0, 0)",
            (id, person.map(|_| &page)),
        )
        .unwrap();
        let related: Vec<_> = sprints.iter().map(|n| sprint_id(*n)).collect();
        let related: Vec<&str> = related.iter().map(|id| id.as_str()).collect();
        let people: Vec<&str> = person.into_iter().collect();
        let snapshot = json!({ "v": 1, "data": {
            "type": "notion_page", "title": id, "assignees": [], "tags": [],
            "lastEditedAt": "2026-12-20T10:12:00Z", "inTrash": false,
            "relatedPageIds": related, "synced": { "personIds": people, "hasProgress": false },
        }});
        db.execute(
            "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, fetched_at, created_at)
             VALUES ('link-' || ?1, ?1, 'https://notion.so/' || ?2, 'notion', ?2, ?3, 0, 0)",
            (id, &page, snapshot.to_string()),
        )
        .unwrap();
    }

    fn hex(id: &str) -> String {
        id.bytes().map(|byte| format!("{byte:02x}")).collect()
    }

    fn put(db: &Connection, id: &str, sprint: &str) {
        db.execute(
            "UPDATE tickets SET sprint_id = ?2 WHERE id = ?1",
            [id, sprint],
        )
        .unwrap();
    }

    /// The IDs of the tickets offered on the day `today`, by the name of their sprint.
    fn offered(db: &Connection, today: &str) -> Vec<(String, Vec<String>)> {
        let name_of = |id: &str| {
            let sql = "SELECT name FROM sprints WHERE id = ?1";
            db.query_row(sql, [id], |row| row.get(0)).unwrap()
        };
        let offers = offers(db, &me(), &day(today)).unwrap();
        let ids = |tickets: Vec<Ticket>| tickets.into_iter().map(|it| it.id).collect();
        offers
            .into_iter()
            .map(|offer| (name_of(&offer.sprint_id), ids(offer.tickets)))
            .collect()
    }

    fn of(name: &str, ids: &[&str]) -> (String, Vec<String>) {
        (name.into(), ids.iter().map(|id| id.to_string()).collect())
    }

    #[tokio::test]
    async fn a_ticket_is_offered_the_current_sprint_else_the_next_one() {
        let s = in_use().await;
        let db = s.state.db().unwrap();
        insert(&db, "a", &[45, 43, 44], None);
        insert(&db, "b", &[45, 44], None);
        insert(&db, "c", &[43], Some(NOTION_USER));
        insert(&db, "d", &[], None);
        // Not one that todai has
        insert(&db, "e", &[42, 47], None);
        assert_eq!(
            offered(&db, TODAY),
            [of("Sprint 43", &["a", "c"]), of("Sprint 44", &["b"])]
        );
        // The first sprint is over.
        assert_eq!(offered(&db, "2027-01-04"), [of("Sprint 44", &["a", "b"])]);
    }

    #[tokio::test]
    async fn a_ticket_already_in_one_of_its_sprints_stays_there() {
        let s = in_use().await;
        let db = s.state.db().unwrap();
        for id in ["next", "other", "over"] {
            insert(&db, id, &[43, 44], None);
        }
        put(&db, "next", &id_of(&db, 44));
        put(&db, "other", &id_of(&db, 46));
        put(&db, "over", "unknown");
        assert_eq!(offered(&db, TODAY), [of("Sprint 43", &["other", "over"])]);
        // In a sprint that is over now
        put(&db, "over", &id_of(&db, 43));
        assert_eq!(
            offered(&db, "2027-01-04"),
            [of("Sprint 44", &["other", "over"])]
        );
    }

    #[tokio::test]
    async fn only_the_incomplete_tickets_of_the_user_are_offered() {
        let s = in_use().await;
        let db = s.state.db().unwrap();
        for id in ["done", "deleted", "regular"] {
            insert(&db, id, &[43], None);
        }
        insert(&db, "theirs", &[43], Some("someone"));
        insert(&db, "assigned", &[43], Some("someone"));
        db.execute_batch(
            "UPDATE tickets SET completed_at = 1 WHERE id = 'done';
             UPDATE tickets SET deleted_at = 1 WHERE id = 'deleted';
             UPDATE tickets SET assignee = 'ada' WHERE id = 'assigned';",
        )
        .unwrap();
        assert_eq!(
            offered(&db, TODAY),
            [of("Sprint 43", &["assigned", "regular"])]
        );
    }

    #[tokio::test]
    async fn a_refused_ticket_is_offered_for_another_sprint_only() {
        let s = in_use().await;
        let mut db = s.state.db().unwrap();
        insert(&db, "a", &[43, 44], None);
        insert(&db, "b", &[43], None);
        let sprint = id_of(&db, 43);
        for _ in 0..2 {
            refuse(&mut db, &["a".into()], &sprint, 1).unwrap();
        }
        assert_eq!(offered(&db, TODAY), [of("Sprint 43", &["b"])]);
        assert_eq!(offered(&db, "2027-01-04"), [of("Sprint 44", &["a"])]);
    }

    #[tokio::test]
    async fn a_sprint_that_is_gone_from_notion_is_not_offered() {
        let s = in_use().await;
        let db = s.state.db().unwrap();
        insert(&db, "a", &[43, 44], None);
        db.execute(
            "INSERT INTO gone_sprint_pages (page_id) VALUES (?1)",
            [sprint_id(43).as_str()],
        )
        .unwrap();
        assert_eq!(offered(&db, TODAY), [of("Sprint 44", &["a"])]);
    }
}
