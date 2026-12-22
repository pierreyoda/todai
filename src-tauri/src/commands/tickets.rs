use std::{borrow::Cow, collections::HashSet};

use fractional_index::FractionalIndex;
use jiff::Timestamp;
use rusqlite::{named_params, params_from_iter, Connection, OptionalExtension};
use serde::{Deserialize, Deserializer};
use tauri::State;
use uuid::Uuid;

use crate::{
    commands::{
        links::{insert_links_in, query_links},
        sprints::today,
        synced_tickets::{from_notion, is_sprint_locked, notion_values},
        tags::replace_ticket_tags,
        team::active_link,
        ticket_places::is_covered,
        ticket_places::PLACED_SPRINT,
    },
    database::models::DbTicket,
    errors::{Result, TodaiError},
    links::{self, snapshot::LinkSnapshot, ParsedLink},
    models::core::{
        Day, Estimate, NotionValues, Planning, SyncedPage, Ticket, TicketMonth, TicketScope,
    },
    state::AppState,
    workspaces,
};

/// Who the user is, in the active workspace: to tell their tickets from those of others.
#[derive(Debug, Default)]
pub(crate) struct Me {
    /// Their GitHub username in the team, in lowercase, if there's one.
    pub login: Option<String>,
    /// If the workspace is connected to Notion.
    pub notion_user_id: Option<String>,
}

impl Me {
    pub fn load(app_db: &Connection) -> Result<Self> {
        let Some(id) = workspaces::active_id(app_db)? else {
            return Ok(Self::default());
        };
        Ok(Self {
            login: active_link(app_db)?.map(|located| located.link.member.login.to_string()),
            notion_user_id: workspaces::get(app_db, &id)?.notion_user_id,
        })
    }
}

/// Which tickets a query is about: a condition on the `tickets` table, with its parameters (`?1`, `?2`).
pub(crate) struct TicketFilter {
    pub condition: Cow<'static, str>,
    pub params: Vec<String>,
    /// How they're listed: always by position, then by ID if two tickets have the same one.
    order: &'static str,
}

impl TicketFilter {
    const BY_POSITION: &str = "tickets.position, tickets.id";

    /// The regular tickets, and the synced ones of the user: `?1` and `?2` are the `params_of` them.
    pub const MINE: &str = "(
        tickets.notion_page_id IS NULL OR tickets.assignee = ?1 OR EXISTS (
            SELECT 1 FROM ticket_links AS page, json_each(page.snapshot, '$.data.synced.personIds') AS person
            WHERE page.ticket_id = tickets.id AND page.notion_id = tickets.notion_page_id AND person.value = ?2
        )
    )";

    /// The parameters of `MINE`. Nobody has an empty one.
    pub fn params_of(me: &Me) -> [String; 2] {
        [&me.login, &me.notion_user_id].map(|it| it.clone().unwrap_or_default())
    }

    pub fn scope(scope: &TicketScope, me: &Me) -> Self {
        let (condition, params): (Cow<str>, _) = match scope {
            TicketScope::Day { day } => ("tickets.day = ?1".into(), vec![day.raw.clone()]),
            // A sprint that's deleted or unknown is ignored: its tickets are back in the backlog. A chantier can have
            // hundreds of synced tickets: only the user's are there
            TicketScope::Backlog => (
                format!(
                    "tickets.day IS NULL AND tickets.completed_at IS NULL AND NOT EXISTS (
                         SELECT 1 FROM sprints WHERE sprints.id = tickets.sprint_id AND sprints.deleted_at IS NULL
                     ) AND {}",
                    Self::MINE
                )
                .into(),
                Self::params_of(me).to_vec(),
            ),
            TicketScope::Sprint { id } => ("tickets.sprint_id = ?1".into(), vec![id.clone()]),
            TicketScope::Chantier { id } => ("tickets.chantier_id = ?1".into(), vec![id.clone()]),
        };
        Self {
            condition,
            params,
            order: Self::BY_POSITION,
        }
    }

    /// Those planned from `start` to `end` (inclusive), by day.
    pub fn between(start: &Day, end: &Day) -> Self {
        Self {
            condition: "tickets.day BETWEEN ?1 AND ?2".into(),
            params: vec![start.raw.clone(), end.raw.clone()],
            order: "tickets.day, tickets.position, tickets.id",
        }
    }

    /// Those that Notion tells are of the chantier `id`, as one of their pages is, and that have none: but those the
    /// user refused for it.
    fn matching(id: &str) -> Self {
        Self {
            condition: "tickets.id IN (
                     SELECT ticket_id FROM matching_tickets
                     JOIN chantiers ON chantiers.notion_page_id = matching_tickets.page_id
                     WHERE chantiers.id = ?1 AND chantiers.deleted_at IS NULL
                 )"
            .into(),
            params: vec![id.to_string()],
            order: Self::BY_POSITION,
        }
    }

    pub fn ids(ids: &[String]) -> Self {
        Self {
            condition: "tickets.id IN (SELECT value FROM json_each(?1))".into(),
            params: vec![serde_json::json!(ids).to_string()],
            order: Self::BY_POSITION,
        }
    }
}

/// Lists the non-deleted tickets of `scope`, in the order of the workspace, with the IDs of their non-deleted tags and
/// their links.
#[tauri::command]
pub async fn list_tickets(state: State<'_, AppState>, scope: TicketScope) -> Result<Vec<Ticket>> {
    let me = Me::load(&state.app_db())?;
    let db = state.db()?;
    query_tickets(&db, &TicketFilter::scope(&scope, &me))
}

/// Lists the IDs of the tickets of the sprint `sprint_id` that are the user's: the regular ones, and the synced ones that
/// they have in Notion.
#[tauri::command]
pub async fn list_my_tickets(state: State<'_, AppState>, sprint_id: String) -> Result<Vec<String>> {
    let me = Me::load(&state.app_db())?;
    let db = state.db()?;
    query_my_tickets(&db, &sprint_id, &me)
}

fn query_my_tickets(db: &Connection, sprint_id: &str, me: &Me) -> Result<Vec<String>> {
    let [login, user_id] = TicketFilter::params_of(me);
    let ids = db
        .prepare_cached(&format!(
            "SELECT id FROM tickets WHERE sprint_id = ?3 AND deleted_at IS NULL AND {}",
            TicketFilter::MINE
        ))?
        .query_map([&*login, &user_id, sprint_id], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(ids)
}

/// Lists the non-deleted tickets among `ids`, as `list_tickets`: e.g. those a search found, wherever they're planned.
#[tauri::command]
pub async fn list_tickets_by_ids(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> Result<Vec<Ticket>> {
    let db = state.db()?;
    query_tickets(&db, &TicketFilter::ids(&ids))
}

/// Lists the non-deleted tickets from `start` to `end` (inclusive), by day then in display order, as `list_tickets`.
#[tauri::command]
pub async fn list_tickets_between(
    state: State<'_, AppState>,
    start: Day,
    end: Day,
) -> Result<Vec<Ticket>> {
    if start > end {
        return Err(TodaiError::CommandError(format!(
            "Start day {} is after end day {}",
            start.raw, end.raw
        )));
    }
    let db = state.db()?;
    query_tickets(&db, &TicketFilter::between(&start, &end))
}

/// Lists the months having non-deleted tickets, most recent first, with their statistics. Tickets without a day are in
/// none.
#[tauri::command]
pub async fn list_ticket_months(state: State<'_, AppState>) -> Result<Vec<TicketMonth>> {
    let db = state.db()?;
    query_ticket_months(&db)
}

fn query_ticket_months(db: &Connection) -> Result<Vec<TicketMonth>> {
    // `day` is YYYY-MM-DD: its first 7 characters are the month. Covered by `idx_tickets_day`.
    let mut statement = db.prepare_cached(
        "SELECT substr(day, 1, 7) AS month,
                COUNT(*) AS count,
                COUNT(completed_at) AS completed_count,
                COALESCE(SUM(estimate) FILTER (WHERE estimate_unit = 'minutes'), 0) AS estimated_minutes,
                COALESCE(SUM(estimate) FILTER (WHERE estimate_unit = 'points'), 0) AS estimated_points
         FROM tickets
         WHERE day IS NOT NULL AND deleted_at IS NULL
         GROUP BY month
         ORDER BY month DESC",
    )?;
    let months = statement
        .query_map([], |row| {
            Ok(TicketMonth {
                month: row.get("month")?,
                count: row.get("count")?,
                completed_count: row.get("completed_count")?,
                estimated_minutes: row.get("estimated_minutes")?,
                estimated_points: row.get("estimated_points")?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(months)
}

/// The non-deleted tickets of `filter`, with their tags and links.
pub(super) fn query_tickets(db: &Connection, filter: &TicketFilter) -> Result<Vec<Ticket>> {
    // One row per (ticket, tag) pair, or a single row with a NULL tag ID for an untagged ticket.
    // Tags are only joined to skip deleted ones. Sorting by `tickets.id` after `position` keeps each ticket's rows
    // contiguous.
    let mut statement = db.prepare_cached(&format!(
        "SELECT tickets.*, tags.id AS tag_id, EXISTS ({PLACED_SPRINT}) AS is_placed
         FROM tickets
         LEFT JOIN ticket_tags ON ticket_tags.ticket_id = tickets.id
         LEFT JOIN tags ON tags.id = ticket_tags.tag_id AND tags.deleted_at IS NULL
         WHERE {} AND tickets.deleted_at IS NULL
         ORDER BY {}",
        filter.condition, filter.order
    ))?;
    let rows = statement.query_map(params_from_iter(&filter.params), |row| {
        Ok((
            DbTicket::from_row(row)?,
            row.get::<_, Option<String>>("tag_id")?,
            row.get("is_placed")?,
        ))
    })?;

    let mut tickets: Vec<Ticket> = Vec::new();
    // The pages of the synced ones, by index
    let mut pages: Vec<(usize, String, bool)> = Vec::new();
    for row in rows {
        let (ticket, tag_id, is_placed) = row?;
        let ticket = match tickets.last_mut() {
            Some(last) if last.id == ticket.id => last,
            _ => {
                pages.extend(
                    ticket
                        .notion_page_id
                        .clone()
                        .map(|page_id| (tickets.len(), page_id, is_placed)),
                );
                tickets.push(ticket.try_into()?);
                tickets.last_mut().expect("just pushed")
            }
        };
        if let Some(tag_id) = tag_id {
            ticket.tag_ids.push(tag_id);
        }
    }

    // In a second query rather than joined: a ticket with several tags and links would otherwise get a row per pair.
    let mut links = query_links(db, filter)?;
    for ticket in &mut tickets {
        ticket.links = links.remove(&ticket.id).unwrap_or_default();
    }
    for (index, page_id, is_placed) in pages {
        let ticket = &mut tickets[index];
        ticket.notion = Some(synced_page(ticket, page_id, is_placed));
    }
    Ok(tickets)
}

/// The page `page_id` of the synced `ticket`, with what it decides.
fn synced_page(ticket: &Ticket, page_id: String, is_placed: bool) -> SyncedPage {
    let page = ticket
        .links
        .iter()
        .find(|link| link.notion.as_ref().is_some_and(|it| it.id == page_id));
    let synced = page.and_then(|link| match &link.snapshot {
        Some(LinkSnapshot::NotionPage(page)) => page.synced.as_ref(),
        _ => None,
    });
    let has_points = matches!(ticket.estimate, Some(Estimate::Points(_)));
    SyncedPage {
        page_id,
        decides: NotionValues::new(synced, has_points),
        is_placed,
    }
}

fn parse_position(position: &str) -> Result<FractionalIndex> {
    FractionalIndex::from_string(position)
        .map_err(|_| TodaiError::InvalidPosition(position.to_string()))
}

/// A position after every ticket of the workspace, whatever they're planned on, to add one at the end of any view.
pub(super) fn position_after_last(db: &Connection) -> Result<FractionalIndex> {
    // Includes deleted tickets, so that restoring one never collides with a newer position.
    let last_position: Option<String> = db
        .prepare_cached("SELECT MAX(position) FROM tickets")?
        .query_row([], |row| row.get(0))?;
    Ok(match last_position {
        Some(last) => position_after(&parse_position(&last)?),
        None => FractionalIndex::default(),
    })
}

/// The position of a ticket added right after the last one, at `position`.
pub(super) fn position_after(position: &FractionalIndex) -> FractionalIndex {
    FractionalIndex::new_after(position)
}

/// Checks that the sprint and the chantier a ticket is assigned to exist, and that its assignee is a member of the
/// team.
fn check_references(
    db: &Connection,
    sprint_id: Option<&str>,
    chantier_id: Option<&str>,
    assignee: Option<&str>,
) -> Result<()> {
    let checks = [
        (
            "Sprint",
            "SELECT EXISTS (SELECT 1 FROM sprints WHERE id = ?1 AND deleted_at IS NULL)",
            sprint_id,
        ),
        (
            "Chantier",
            "SELECT EXISTS (SELECT 1 FROM chantiers WHERE id = ?1 AND deleted_at IS NULL)",
            chantier_id,
        ),
        (
            "Member",
            "SELECT EXISTS (SELECT 1 FROM members WHERE login = ?1)",
            assignee,
        ),
    ];
    for (name, query, id) in checks {
        let Some(id) = id else { continue };
        let exists: bool = db
            .prepare_cached(query)?
            .query_row([id], |row| row.get(0))?;
        if !exists {
            return Err(TodaiError::CommandError(format!("{name} {id} not found")));
        }
    }
    Ok(())
}

/// Creates a ticket after all the others, planned as `planning` tells, assigned to the member `assignee`, with the tags
/// `tag_ids`: creates nothing if one of them isn't a non-deleted tag, if its sprint or chantier isn't a non-deleted
/// one, or if its assignee isn't a member of the team.
///
/// `title` and `description` are trimmed; an empty `description` is stored as `NULL`.
/// `estimate` is checked as in `set_ticket_estimate`.
#[tauri::command]
pub async fn create_ticket(
    state: State<'_, AppState>,
    planning: Planning,
    title: String,
    description: Option<String>,
    estimate: Option<Estimate>,
    tag_ids: Option<Vec<String>>,
    assignee: Option<String>,
) -> Result<Ticket> {
    let description = description
        .as_deref()
        .map(str::trim)
        .filter(|description| !description.is_empty());
    let estimate = estimate.map(Estimate::validate).transpose()?;
    let tag_ids = tag_ids.unwrap_or_default().into_iter().collect();
    let assignee = assignee.map(|login| login.to_lowercase());
    let mut db = state.db()?;
    create_ticket_row(
        &mut db,
        &planning,
        &title,
        description,
        estimate,
        assignee.as_deref(),
        tag_ids,
        Timestamp::now().as_second(),
    )
}

#[allow(clippy::too_many_arguments)]
fn create_ticket_row(
    db: &mut Connection,
    planning: &Planning,
    title: &str,
    description: Option<&str>,
    estimate: Option<Estimate>,
    assignee: Option<&str>,
    tag_ids: HashSet<String>,
    now: i64,
) -> Result<Ticket> {
    let tx = db.transaction()?;
    let mut ticket = insert_new_ticket(&tx, planning, title, description, estimate, assignee, now)?;
    replace_ticket_tags(&tx, &ticket.id, &tag_ids)?;
    tx.commit()?;
    ticket.tag_ids = tag_ids.into_iter().collect();
    Ok(ticket)
}

/// Creates a ticket as `create_ticket`, with the link `url`, at once: titled `title` (e.g. its pull request's, as
/// GitHub tells through `preview_link`), or else as the link is shown (e.g. `todai#58`).
#[tauri::command]
pub async fn create_ticket_from_link(
    state: State<'_, AppState>,
    planning: Planning,
    url: String,
    title: Option<String>,
) -> Result<Ticket> {
    let link = links::parse(&url)?;
    let title = title
        .filter(|title| !title.trim().is_empty())
        .unwrap_or_else(|| link.label.clone());
    let mut db = state.db()?;
    create_with_link(
        &mut db,
        &planning,
        &title,
        link,
        Timestamp::now().as_second(),
    )
}

fn create_with_link(
    db: &mut Connection,
    planning: &Planning,
    title: &str,
    link: ParsedLink,
    now: i64,
) -> Result<Ticket> {
    let tx = db.transaction()?;
    let mut ticket = insert_new_ticket(&tx, planning, title, None, None, None, now)?;
    ticket.links = insert_links_in(&tx, &ticket.id, vec![link], now)?;
    tx.commit()?;
    Ok(ticket)
}

/// Inserts a ticket after all the others, planned as `planning` tells, created at `now`. Its `title` is trimmed, and
/// must not be blank.
fn insert_new_ticket(
    db: &Connection,
    planning: &Planning,
    title: &str,
    description: Option<&str>,
    estimate: Option<Estimate>,
    assignee: Option<&str>,
    now: i64,
) -> Result<Ticket> {
    let title = title.trim();
    if title.is_empty() {
        return Err(TodaiError::CommandError(
            "Ticket title cannot be empty".into(),
        ));
    }
    let (estimate, estimate_unit) = estimate.map(Estimate::to_db).unzip();
    check_references(
        db,
        planning.sprint_id.as_deref(),
        planning.chantier_id.as_deref(),
        assignee,
    )?;
    let position = position_after_last(db)?;
    let ticket = db
        .prepare_cached(
            "INSERT INTO tickets
                 (id, day, sprint_id, chantier_id, assignee, title, description, position, estimate,
                  estimate_unit, created_at, updated_at)
             VALUES
                 (:id, :day, :sprint_id, :chantier_id, :assignee, :title, :description, :position, :estimate,
                  :estimate_unit, :now, :now)
             RETURNING *",
        )?
        .query_row(
            named_params! {
                ":id": Uuid::now_v7().to_string(),
                ":day": planning.day.as_ref().map(|day| &day.raw),
                ":sprint_id": planning.sprint_id,
                ":chantier_id": planning.chantier_id,
                ":assignee": assignee,
                ":title": title,
                ":description": description,
                ":position": position.to_string(),
                ":estimate": estimate,
                ":estimate_unit": estimate_unit,
                ":now": now,
            },
            DbTicket::from_row,
        )?;
    ticket.try_into()
}

/// A field that's present, even as `null`: with `serde(default)`, tells one to clear from one left out.
fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(
    deserializer: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(deserializer).map(Some)
}

/// The parameters of `update_ticket`: fields left to `None` are unchanged. `Some(None)` (`null`) clears the ones that
/// can be.
#[derive(Deserialize, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub struct UpdateTicketParams {
    pub id: String,
    /// Trimmed and not empty, as in `create_ticket`.
    pub title: Option<String>,
    /// Whatever it's planned on, a ticket keeps its place in the order of the workspace.
    #[serde(default, deserialize_with = "present")]
    pub day: Option<Option<Day>>,
    #[serde(default, deserialize_with = "present")]
    pub sprint_id: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub chantier_id: Option<Option<String>>,
    /// The GitHub username of a member of the team, in any case.
    #[serde(default, deserialize_with = "present")]
    pub assignee: Option<Option<String>>,
    /// Sets or clears `completed_at`, as in `toggle_ticket`, only if it changes.
    pub completed: Option<bool>,
    pub urgent: Option<bool>,
    /// Starts it (puts it in the board's "Doing" column), keeping when it was first started if it already is; or clears
    /// when it was started.
    pub started: Option<bool>,
    /// Replaces its tags, as `set_ticket_tags`.
    pub tag_ids: Option<HashSet<String>>,
}

/// Updates the given fields of a non-deleted ticket: changes nothing if one of its new tags, its new sprint or its new
/// chantier isn't a non-deleted one, if its new assignee isn't a member of the team, or if it's synced and one of its
/// values comes from Notion.
#[tauri::command]
pub async fn update_ticket(state: State<'_, AppState>, params: UpdateTicketParams) -> Result<()> {
    let mut db = state.db()?;
    let tx = db.transaction()?;
    update_ticket_row(&tx, params, Timestamp::now().as_second())?;
    tx.commit()?;
    Ok(())
}

/// To call within a transaction when replacing its tags: it fails after updating the rest if one of them isn't a
/// non-deleted tag.
fn update_ticket_row(db: &Connection, params: UpdateTicketParams, now: i64) -> Result<()> {
    let UpdateTicketParams {
        id,
        title,
        day,
        sprint_id,
        chantier_id,
        assignee,
        completed,
        urgent,
        started,
        tag_ids,
    } = params;
    let title = title.as_deref().map(str::trim);
    if title.is_some_and(str::is_empty) {
        return Err(TodaiError::CommandError(
            "Ticket title cannot be empty".into(),
        ));
    }
    if let Some(values) = notion_values(db, &id)? {
        let (current_title, current_chantier, current_sprint, is_completed, is_started): (
            String,
            Option<String>,
            Option<String>,
            bool,
            bool,
        ) = db
            .prepare_cached(
                "SELECT title, chantier_id, sprint_id, completed_at IS NOT NULL, started_at IS NOT NULL
                 FROM tickets WHERE id = ?1",
            )?
            .query_row([&id], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            })?;
        let moves = sprint_id.as_ref().is_some_and(|id| *id != current_sprint);
        // The same value isn't a change
        let changes = [
            ("title", title.is_some_and(|title| title != current_title)),
            (
                "chantier",
                chantier_id
                    .as_ref()
                    .is_some_and(|id| *id != current_chantier),
            ),
            ("sprint", moves && is_sprint_locked(db, &id, &today()?)?),
            (
                "status",
                completed.is_some_and(|completed| completed != is_completed)
                    || (values.progress && started.is_some_and(|started| started != is_started)),
            ),
        ];
        if let Some((name, _)) = changes.iter().find(|(_, is_changed)| *is_changed) {
            return Err(from_notion(name));
        }
    }
    let assignee = assignee.map(|login| login.map(|login| login.to_lowercase()));
    let set = |field: &Option<Option<String>>| field.clone().flatten();
    check_references(
        db,
        set(&sprint_id).as_deref(),
        set(&chantier_id).as_deref(),
        set(&assignee).as_deref(),
    )?;

    // Expressions in `SET` read the row's values from before the update.
    let updated = db
        .prepare_cached(
            "UPDATE tickets
                 SET title = COALESCE(:title, title),
                     day = CASE WHEN :set_day THEN :day ELSE day END,
                     sprint_id = CASE WHEN :set_sprint THEN :sprint_id ELSE sprint_id END,
                     chantier_id = CASE WHEN :set_chantier THEN :chantier_id ELSE chantier_id END,
                     assignee = CASE WHEN :set_assignee THEN :assignee ELSE assignee END,
                     completed_at = CASE
                         WHEN :completed IS NULL THEN completed_at
                         WHEN :completed THEN COALESCE(completed_at, :now)
                     END,
                     urgent = COALESCE(:urgent, urgent),
                     started_at = CASE
                         WHEN :started IS NULL THEN started_at
                         WHEN :started THEN COALESCE(started_at, :now)
                     END,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":title": title,
            ":set_day": day.is_some(),
            ":day": day.flatten().map(|day| day.raw),
            ":set_sprint": sprint_id.is_some(),
            ":sprint_id": sprint_id.flatten(),
            ":set_chantier": chantier_id.is_some(),
            ":chantier_id": chantier_id.flatten(),
            ":set_assignee": assignee.is_some(),
            ":assignee": assignee.flatten(),
            ":completed": completed,
            ":urgent": urgent,
            ":started": started,
            ":now": now,
        })?;
    if updated == 0 {
        return Err(TodaiError::CommandError(format!("Ticket {id} not found")));
    }
    if let Some(tag_ids) = tag_ids {
        replace_ticket_tags(db, &id, &tag_ids)?;
    }
    Ok(())
}

/// Moves the non-deleted tickets `ids` to `day`, as `update_ticket` would one by one: they keep their order.
///
/// Fails without moving any if one of them is deleted or unknown.
#[tauri::command]
pub async fn move_tickets(state: State<'_, AppState>, ids: Vec<String>, day: Day) -> Result<()> {
    let mut db = state.db()?;
    move_ticket_rows(&mut db, ids, &day, Timestamp::now().as_second())
}

fn move_ticket_rows(db: &mut Connection, ids: Vec<String>, day: &Day, now: i64) -> Result<()> {
    let to_day = |id| UpdateTicketParams {
        id,
        day: Some(Some(day.clone())),
        ..UpdateTicketParams::default()
    };
    update_ticket_rows(db, ids.into_iter().map(to_day), now)
}

/// Moves the non-deleted tickets `ids` to the sprint `sprint_id`, or out of theirs if `None`: e.g. those left
/// incomplete at its end. They keep their day, their chantier and their order.
///
/// Fails without moving any if one of them is deleted or unknown, or if the sprint is.
#[tauri::command]
pub async fn move_tickets_to_sprint(
    state: State<'_, AppState>,
    ids: Vec<String>,
    sprint_id: Option<String>,
) -> Result<()> {
    let mut db = state.db()?;
    let now = Timestamp::now().as_second();
    move_ticket_rows_to_sprint(&mut db, ids, sprint_id.as_deref(), now)
}

fn move_ticket_rows_to_sprint(
    db: &mut Connection,
    ids: Vec<String>,
    sprint_id: Option<&str>,
    now: i64,
) -> Result<()> {
    let to_sprint = |id| UpdateTicketParams {
        id,
        sprint_id: Some(sprint_id.map(str::to_string)),
        ..UpdateTicketParams::default()
    };
    update_ticket_rows(db, ids.into_iter().map(to_sprint), now)
}

/// Lists the tickets to offer for the chantier `chantier_id`, as Notion tells that they're of it.
#[tauri::command]
pub async fn list_matching_tickets(
    state: State<'_, AppState>,
    chantier_id: String,
) -> Result<Vec<Ticket>> {
    let db = state.db()?;
    query_tickets(&db, &TicketFilter::matching(&chantier_id))
}

/// Doesn't offer the tickets `ids` for the chantier `chantier_id` anymore. Only told on this computer.
#[tauri::command]
pub async fn refuse_matching_tickets(
    state: State<'_, AppState>,
    ids: Vec<String>,
    chantier_id: String,
) -> Result<()> {
    let mut db = state.db()?;
    let now = Timestamp::now().as_second();
    refuse_matching_ticket_rows(&mut db, &ids, &chantier_id, now)
}

fn refuse_matching_ticket_rows(
    db: &mut Connection,
    ids: &[String],
    chantier_id: &str,
    now: i64,
) -> Result<()> {
    let tx = db.transaction()?;
    for id in ids {
        tx.prepare_cached(
            "INSERT INTO chantier_refusals (page_id, ticket_id, refused_at)
             SELECT notion_page_id, ?2, ?3 FROM chantiers WHERE id = ?1 AND notion_page_id IS NOT NULL
             ON CONFLICT (page_id, ticket_id) DO NOTHING",
        )?
        .execute((chantier_id, id, now))?;
    }
    tx.commit()?;
    Ok(())
}

/// Adds the non-deleted tickets `ids` to the chantier `chantier_id`, or takes them out of theirs if `None`. They keep
/// their day, their sprint and their order.
///
/// Fails without changing any if one of them is deleted or unknown, or if the chantier is.
#[tauri::command]
pub async fn move_tickets_to_chantier(
    state: State<'_, AppState>,
    ids: Vec<String>,
    chantier_id: Option<String>,
) -> Result<()> {
    let mut db = state.db()?;
    let now = Timestamp::now().as_second();
    move_ticket_rows_to_chantier(&mut db, ids, chantier_id.as_deref(), now)
}

fn move_ticket_rows_to_chantier(
    db: &mut Connection,
    ids: Vec<String>,
    chantier_id: Option<&str>,
    now: i64,
) -> Result<()> {
    let to_chantier = |id| UpdateTicketParams {
        id,
        chantier_id: Some(chantier_id.map(str::to_string)),
        ..UpdateTicketParams::default()
    };
    update_ticket_rows(db, ids.into_iter().map(to_chantier), now)
}

/// Updates several tickets, or none if one of them can't be.
fn update_ticket_rows(
    db: &mut Connection,
    updates: impl Iterator<Item = UpdateTicketParams>,
    now: i64,
) -> Result<()> {
    let tx = db.transaction()?;
    for params in updates {
        update_ticket_row(&tx, params, now)?;
    }
    tx.commit()?;
    Ok(())
}

/// Gives different positions to the tickets having `position` (two can, once merged with a teammate's), in the order
/// they're shown: by ID. Leaves out the ticket `moved`, about to get another one. The first one keeps `position`.
///
/// Not a change made by the user: when they were last updated stays the same.
fn separate_equal_positions(db: &Connection, position: &str, moved: &str) -> Result<()> {
    let ids = db
        .prepare_cached("SELECT id FROM tickets WHERE position = ?1 AND id != ?2 ORDER BY id")?
        .query_map([position, moved], |row| row.get(0))?
        .collect::<rusqlite::Result<Vec<String>>>()?;
    if ids.len() < 2 {
        return Ok(());
    }
    let next: Option<String> = db
        .prepare_cached("SELECT MIN(position) FROM tickets WHERE position > ?1 AND id != ?2")?
        .query_row([position, moved], |row| row.get(0))?;
    let next = next.as_deref().map(parse_position).transpose()?;
    let mut previous = parse_position(position)?;
    for id in &ids[1..] {
        let separated = FractionalIndex::new(Some(&previous), next.as_ref())
            .ok_or_else(|| TodaiError::InvalidPosition(position.to_string()))?;
        db.prepare_cached("UPDATE tickets SET position = ?2 WHERE id = ?1")?
            .execute([id, &separated.to_string()])?;
        previous = separated;
    }
    Ok(())
}

/// Where `reorder_ticket` puts a ticket, next to its target.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Placement {
    Before,
    After,
}

/// Moves the non-deleted ticket `id` right before or after the non-deleted ticket `target_id`, among all the tickets of
/// the workspace: so in every view showing both. Moving it next to itself changes nothing.
#[tauri::command]
pub async fn reorder_ticket(
    state: State<'_, AppState>,
    id: String,
    target_id: String,
    placement: Placement,
) -> Result<()> {
    let mut db = state.db()?;
    reorder_ticket_row(
        &mut db,
        &id,
        &target_id,
        placement,
        Timestamp::now().as_second(),
    )
}

fn reorder_ticket_row(
    db: &mut Connection,
    id: &str,
    target_id: &str,
    placement: Placement,
    now: i64,
) -> Result<()> {
    if id == target_id {
        return Ok(());
    }
    let tx = db.transaction()?;
    let position_of = |id: &str| -> Result<String> {
        tx.prepare_cached("SELECT position FROM tickets WHERE id = ?1 AND deleted_at IS NULL")?
            .query_row([id], |row| row.get(0))
            .optional()?
            .ok_or_else(|| TodaiError::CommandError(format!("Ticket {id} not found")))
    };
    position_of(id)?;
    separate_equal_positions(&tx, &position_of(target_id)?, id)?;
    let target_position = position_of(target_id)?;

    // The closest position on the target's other side, the ticket's own left out. Deleted tickets are counted, so that
    // restoring one never collides with the new position (see `position_after_last`).
    let neighbor_query = match placement {
        Placement::Before => "SELECT MAX(position) FROM tickets WHERE position < ?1 AND id != ?2",
        Placement::After => "SELECT MIN(position) FROM tickets WHERE position > ?1 AND id != ?2",
    };
    let neighbor: Option<String> = tx
        .prepare_cached(neighbor_query)?
        .query_row([&target_position, id], |row| row.get(0))?;
    let target = parse_position(&target_position)?;
    let neighbor = neighbor.as_deref().map(parse_position).transpose()?;
    let (lower, upper) = match placement {
        Placement::Before => (neighbor.as_ref(), Some(&target)),
        Placement::After => (Some(&target), neighbor.as_ref()),
    };
    let position = FractionalIndex::new(lower, upper)
        .ok_or_else(|| TodaiError::InvalidPosition(target_position.clone()))?;

    tx.prepare_cached("UPDATE tickets SET position = :position, updated_at = :now, updated_by = NULL WHERE id = :id")?
        .execute(named_params! {
            ":id": id,
            ":position": position.to_string(),
            ":now": now,
        })?;
    tx.commit()?;
    Ok(())
}

/// Sets a non-deleted ticket's estimate, replacing any previous one (whatever its unit), or removes it if `None`.
///
/// The value must be positive and at most `Estimate::MAX_MINUTES` or `Estimate::MAX_POINTS`, depending on its unit. Fails
/// for a synced ticket that has a weight in Notion.
#[tauri::command]
pub async fn set_ticket_estimate(
    state: State<'_, AppState>,
    id: String,
    estimate: Option<Estimate>,
) -> Result<()> {
    let db = state.db()?;
    set_ticket_estimate_row(&db, &id, estimate, Timestamp::now().as_second())
}

fn set_ticket_estimate_row(
    db: &Connection,
    id: &str,
    estimate: Option<Estimate>,
    now: i64,
) -> Result<()> {
    let (estimate, estimate_unit) = estimate
        .map(Estimate::validate)
        .transpose()?
        .map(Estimate::to_db)
        .unzip();
    if notion_values(db, id)?.is_some_and(|values| values.estimate) {
        return Err(from_notion("weight"));
    }
    let updated = db
        .prepare_cached(
            "UPDATE tickets
                 SET estimate = :estimate,
                     estimate_unit = :estimate_unit,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":estimate": estimate,
            ":estimate_unit": estimate_unit,
            ":now": now,
        })?;
    if updated == 0 {
        return Err(TodaiError::CommandError(format!("Ticket {id} not found")));
    }
    Ok(())
}

/// Sets a non-deleted ticket's description, in Markdown, as typed (not trimmed: leading spaces matter in Markdown), or
/// removes it if blank. Returns it as stored: `None` once removed.
#[tauri::command]
pub async fn set_ticket_description(
    state: State<'_, AppState>,
    id: String,
    description: String,
) -> Result<Option<String>> {
    let db = state.db()?;
    set_ticket_description_row(&db, &id, &description, Timestamp::now().as_second())
}

fn set_ticket_description_row(
    db: &Connection,
    id: &str,
    description: &str,
    now: i64,
) -> Result<Option<String>> {
    let description = (!description.trim().is_empty()).then_some(description);
    let updated = db
        .prepare_cached(
            "UPDATE tickets
                 SET description = :description,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! {
            ":id": id,
            ":description": description,
            ":now": now,
        })?;
    if updated == 0 {
        return Err(TodaiError::CommandError(format!("Ticket {id} not found")));
    }
    Ok(description.map(str::to_string))
}

/// Update a ticket's completeness status. Fails for a synced ticket: only Notion completes it.
#[tauri::command]
pub async fn toggle_ticket(state: State<'_, AppState>, id: String, completed: bool) -> Result<()> {
    let db = state.db()?;
    toggle_ticket_row(&db, &id, completed, Timestamp::now().as_second())
}

fn toggle_ticket_row(db: &Connection, id: &str, completed: bool, now: i64) -> Result<()> {
    if notion_values(db, id)?.is_some() {
        return Err(from_notion("status"));
    }
    let updated = db
        .prepare_cached(
            "UPDATE tickets
                 SET completed_at = :completed_at,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id",
        )?
        .execute(named_params! {
            ":id": id,
            ":completed_at": if completed { Some(now) } else { None },
            ":now": now,
        })?;
    if updated == 0 {
        return Err(TodaiError::CommandError(format!("Ticket {id} not found")));
    }
    Ok(())
}

/// Deletes a ticket, keeping its row and links to tags so that it can be restored.
#[tauri::command]
pub async fn delete_ticket(state: State<'_, AppState>, id: String) -> Result<()> {
    let db = state.db()?;
    let now = Timestamp::now().as_second();
    let deleted = db
        .prepare_cached(
            "UPDATE tickets
                 SET deleted_at = :now,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NULL",
        )?
        .execute(named_params! { ":id": id, ":now": now })?;
    if deleted == 0 {
        return Err(TodaiError::CommandError(format!("Ticket {id} not found")));
    }
    Ok(())
}

/// Restores a deleted ticket where it was planned, at its former position, along with `tag_ids`: some of its deleted
/// tags, which then come back on their other tickets too.
///
/// Fails without restoring anything if the ticket is not deleted, or if any of `tag_ids` is not one of its deleted
/// tags.
#[tauri::command]
pub async fn restore_ticket(
    state: State<'_, AppState>,
    id: String,
    tag_ids: Vec<String>,
) -> Result<()> {
    let mut db = state.db()?;
    restore_ticket_row(&mut db, &id, &tag_ids, Timestamp::now().as_second())
}

fn restore_ticket_row(db: &mut Connection, id: &str, tag_ids: &[String], now: i64) -> Result<()> {
    let tag_ids: HashSet<&str> = tag_ids.iter().map(String::as_str).collect();

    let tx = db.transaction()?;
    // Synced from Notion, but not anymore: it comes back as a regular one, as do two tickets of the same page.
    tx.prepare_cached(&format!(
        "UPDATE tickets SET notion_page_id = NULL
         WHERE id = ?1 AND deleted_at IS NOT NULL AND (
             NOT {}
             OR EXISTS (
                 SELECT 1 FROM tickets AS other
                 WHERE other.notion_page_id = tickets.notion_page_id AND other.deleted_at IS NULL
             )
         )",
        is_covered()
    ))?
    .execute([id])?;
    // Its position was kept: `position_after_last` counts deleted tickets, so no other ticket took it since.
    let restored = tx
        .prepare_cached(
            "UPDATE tickets
                 SET deleted_at = NULL,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :id AND deleted_at IS NOT NULL",
        )?
        .execute(named_params! { ":id": id, ":now": now })?;
    if restored == 0 {
        return Err(TodaiError::CommandError(format!(
            "Deleted ticket {id} not found"
        )));
    }
    {
        let mut restore_tag = tx.prepare_cached(
            "UPDATE tags
                 SET deleted_at = NULL,
                     updated_at = :now,
                     updated_by = NULL
                 WHERE id = :tag_id
                   AND deleted_at IS NOT NULL
                   AND id IN (SELECT tag_id FROM ticket_tags WHERE ticket_id = :ticket_id)",
        )?;
        for tag_id in tag_ids {
            let restored = restore_tag.execute(named_params! {
                ":tag_id": tag_id,
                ":ticket_id": id,
                ":now": now,
            })?;
            if restored == 0 {
                return Err(TodaiError::CommandError(format!(
                    "Tag {tag_id} is not a deleted tag of ticket {id}"
                )));
            }
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{
        database::{open_test_database, WORKSPACE},
        models::core::Day,
    };

    const NOW: i64 = 1_791_000_000;

    fn day(raw: &str) -> Day {
        raw.to_string().try_into().unwrap()
    }

    pub(in crate::commands) fn move_to_sprint(
        db: &mut Connection,
        ids: &[&str],
        sprint_id: Option<&str>,
    ) -> Result<()> {
        let ids = ids.iter().map(ToString::to_string).collect();
        move_ticket_rows_to_sprint(db, ids, sprint_id, NOW)
    }

    pub(in crate::commands) fn restore(db: &mut Connection, id: &str) -> Result<()> {
        restore_ticket_row(db, id, &[], NOW)
    }

    /// Adds a ticket at the end of `day`, returning its ID.
    fn insert_ticket(db: &Connection, day_raw: &str, title: &str) -> String {
        let id = Uuid::now_v7().to_string();
        let position = position_after_last(db).unwrap().to_string();
        db.execute(
            "INSERT INTO tickets (id, day, title, position, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 0, 0)",
            (&id, day_raw, title, position),
        )
        .unwrap();
        id
    }

    fn ticket_row(db: &Connection, id: &str) -> DbTicket {
        db.query_row(
            "SELECT * FROM tickets WHERE id = ?1",
            [id],
            DbTicket::from_row,
        )
        .unwrap()
    }

    fn params(id: &str) -> UpdateTicketParams {
        UpdateTicketParams {
            id: id.to_string(),
            ..UpdateTicketParams::default()
        }
    }

    fn on(day_raw: &str) -> Planning {
        Planning {
            day: Some(day(day_raw)),
            ..Planning::default()
        }
    }

    /// Makes the ticket `id` the one of a page, which has this `synced` part in its snapshot, if Notion told about it.
    fn sync_ticket(db: &Connection, id: &str, synced: Option<serde_json::Value>) {
        let page = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e33";
        db.execute(
            "UPDATE tickets SET notion_page_id = ?2 WHERE id = ?1",
            [id, page],
        )
        .unwrap();
        let snapshot =
            synced.map(|synced| serde_json::json!({ "data": { "synced": synced } }).to_string());
        db.execute(
            "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, created_at)
             VALUES ('l-' || ?1, ?1, 'https://www.notion.so/x', 'notion', ?2, ?3, 0)",
            (id, page, snapshot),
        )
        .unwrap();
    }

    #[test]
    fn a_synced_ticket_refuses_to_change_what_comes_from_notion() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "From Notion");
        let synced = serde_json::json!({ "personIds": [], "weight": 3, "hasProgress": true });
        sync_ticket(&db, &id, Some(synced));
        let refused = [
            UpdateTicketParams {
                title: Some("Mine".into()),
                ..params(&id)
            },
            UpdateTicketParams {
                completed: Some(true),
                ..params(&id)
            },
            UpdateTicketParams {
                started: Some(true),
                ..params(&id)
            },
        ];
        for params in refused {
            assert!(update_ticket_row(&db, params, NOW).is_err());
        }
        assert!(toggle_ticket_row(&db, &id, true, NOW).is_err());
        let estimate = Some(Estimate::Points(5));
        assert!(set_ticket_estimate_row(&db, &id, estimate, NOW).is_err());
        let row = ticket_row(&db, &id);
        assert_eq!((row.updated_at, &*row.title), (0, "From Notion"));

        // The same values, and those of todai
        let update = UpdateTicketParams {
            title: Some("From Notion".into()),
            completed: Some(false),
            started: Some(false),
            chantier_id: Some(None),
            day: Some(Some(day("2026-10-11"))),
            urgent: Some(true),
            ..params(&id)
        };
        update_ticket_row(&db, update, NOW).unwrap();
        let row = ticket_row(&db, &id);
        assert_eq!(row.day.as_deref(), Some("2026-10-11"));
        assert_eq!(row.urgent, 1);
    }

    #[test]
    fn a_synced_ticket_without_a_weight_or_a_progress_in_notion_can_get_them() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "From Notion");
        let synced = serde_json::json!({ "personIds": [], "hasProgress": false });
        sync_ticket(&db, &id, Some(synced));
        let start = UpdateTicketParams {
            started: Some(true),
            ..params(&id)
        };
        update_ticket_row(&db, start, NOW).unwrap();
        set_ticket_estimate_row(&db, &id, Some(Estimate::Points(5)), NOW).unwrap();
        assert_eq!(ticket_row(&db, &id).estimate, Some(5));
    }

    #[test]
    fn the_backlog_only_has_the_synced_tickets_of_the_user() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "From Notion");
        db.execute("UPDATE tickets SET day = NULL", []).unwrap();
        let is_shown = |me: &Me| {
            let backlog = TicketFilter::scope(&TicketScope::Backlog, me);
            !query_tickets(&db, &backlog).unwrap().is_empty()
        };
        let me = |login: Option<&str>, notion_user_id: Option<&str>| Me {
            login: login.map(Into::into),
            notion_user_id: notion_user_id.map(Into::into),
        };
        assert!(is_shown(&Me::default()));

        let synced = serde_json::json!({ "personIds": ["u1", "u2"], "hasProgress": true });
        sync_ticket(&db, &id, Some(synced));
        assert!(!is_shown(&Me::default()));
        assert!(is_shown(&me(None, Some("u2"))));
        assert!(!is_shown(&me(Some("octocat"), Some("u3"))));

        // Assigned in todai, whoever has it in Notion
        db.execute("UPDATE tickets SET assignee = 'octocat'", [])
            .unwrap();
        assert!(is_shown(&me(Some("octocat"), Some("u3"))));
        assert!(!is_shown(&me(Some("hubot"), Some("u3"))));

        // All of them are in their chantier
        db.execute("UPDATE tickets SET chantier_id = 'c'", [])
            .unwrap();
        let chantier = TicketScope::Chantier { id: "c".into() };
        let chantier = TicketFilter::scope(&chantier, &Me::default());
        assert_eq!(query_tickets(&db, &chantier).unwrap().len(), 1);
    }

    #[test]
    fn the_tickets_of_the_user_in_a_sprint_are_the_regular_ones_and_theirs_in_notion() {
        let db = open_test_database(&WORKSPACE);
        let [regular, mine, others, elsewhere] = ["Regular", "Mine", "Others", "Elsewhere"]
            .map(|title| insert_ticket(&db, "2026-10-10", title));
        for (id, person) in [(&mine, "u1"), (&others, "u2")] {
            let synced = serde_json::json!({ "personIds": [person], "hasProgress": true });
            sync_ticket(&db, id, Some(synced));
        }
        db.execute(
            "UPDATE tickets SET sprint_id = 's' WHERE id != ?1",
            [&elsewhere],
        )
        .unwrap();
        let me = Me {
            login: None,
            notion_user_id: Some("u1".into()),
        };
        let mut found = query_my_tickets(&db, "s", &me).unwrap();
        found.sort();
        let mut expected = vec![regular, mine];
        expected.sort();
        assert_eq!(found, expected);
    }

    #[test]
    fn a_synced_ticket_of_a_teammate_keeps_its_points() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-10", "From Notion");
        sync_ticket(&db, &id, None);
        set_ticket_estimate_row(&db, &id, Some(Estimate::Points(5)), NOW).unwrap();
        // Maybe the weight that the teammate's Notion gave
        assert!(set_ticket_estimate_row(&db, &id, None, NOW).is_err());
    }

    #[test]
    fn update_ticket_params_deserialize_from_camel_case_with_optional_fields() {
        let params: UpdateTicketParams = serde_json::from_value(serde_json::json!({
            "id": "a",
            "day": "2026-10-04",
            "completed": true,
        }))
        .unwrap();
        assert_eq!(params.id, "a");
        assert_eq!(params.title, None);
        assert_eq!(params.day, Some(Some(day("2026-10-04"))));
        assert_eq!((&params.sprint_id, &params.assignee), (&None, &None));
        assert_eq!(params.completed, Some(true));
        assert_eq!((params.urgent, params.started), (None, None));
        assert_eq!(params.tag_ids, None);
        let flagged: UpdateTicketParams = serde_json::from_value(serde_json::json!({
            "id": "a",
            "urgent": true,
            "started": false,
            "tagIds": ["t"],
        }))
        .unwrap();
        assert_eq!((flagged.urgent, flagged.started), (Some(true), Some(false)));
        assert_eq!(flagged.tag_ids, Some(HashSet::from(["t".to_string()])));
        let cleared: UpdateTicketParams = serde_json::from_value(serde_json::json!({
            "id": "a",
            "day": null,
            "sprintId": null,
            "chantierId": "c",
            "assignee": null,
        }))
        .unwrap();
        assert_eq!((cleared.day, cleared.sprint_id), (Some(None), Some(None)));
        assert_eq!(cleared.chantier_id, Some(Some("c".to_string())));
        assert_eq!(cleared.assignee, Some(None));
        assert!(serde_json::from_value::<UpdateTicketParams>(
            serde_json::json!({ "id": "a", "day": "20261004" })
        )
        .is_err());
    }

    #[test]
    fn update_ticket_trims_the_title_and_leaves_other_fields() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Before");
        let before = ticket_row(&db, &id);
        update_ticket_row(
            &db,
            UpdateTicketParams {
                title: Some("  After ".into()),
                ..params(&id)
            },
            NOW,
        )
        .unwrap();
        let after = ticket_row(&db, &id);
        assert_eq!(after.title, "After");
        assert_eq!(after.day, before.day);
        assert_eq!(after.position, before.position);
        assert_eq!(after.completed_at, None);
        assert_eq!(after.updated_at, NOW);
    }

    #[test]
    fn update_ticket_rejects_an_empty_title() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        let result = update_ticket_row(
            &db,
            UpdateTicketParams {
                title: Some("   ".into()),
                ..params(&id)
            },
            NOW,
        );
        assert!(result.is_err());
        assert_eq!(ticket_row(&db, &id).title, "Title");
    }

    #[test]
    fn update_ticket_keeps_the_position_on_another_day_or_without_one() {
        let db = open_test_database(&WORKSPACE);
        let moved = insert_ticket(&db, "2026-10-04", "Moved");
        let there = insert_ticket(&db, "2026-10-05", "Already there");
        let position = ticket_row(&db, &moved).position;
        let set_day = |day| {
            let update = UpdateTicketParams {
                day: Some(day),
                ..params(&moved)
            };
            update_ticket_row(&db, update, NOW).unwrap();
        };
        set_day(Some(day("2026-10-05")));
        assert_eq!(
            ids(&day_tickets(&db, "2026-10-05")),
            [moved.as_str(), there.as_str()]
        );
        set_day(None);
        let ticket = ticket_row(&db, &moved);
        assert_eq!((ticket.day, ticket.position), (None, position));
    }

    /// Adds a sprint (`sprints`) or a chantier (`chantiers`).
    fn insert_group(db: &Connection, table: &str, id: &str) {
        let (columns, values) = match table {
            "sprints" => ("start_day, end_day", "'2026-10-01', '2026-10-14'"),
            _ => ("color", "0"),
        };
        db.execute(
            &format!(
                "INSERT INTO {table} (id, name, {columns}, created_at, updated_at) VALUES (?1, ?1, {values}, 0, 0)"
            ),
            [id],
        )
        .unwrap();
    }

    /// A ticket planned on everything it can be, along with what it's planned on.
    fn insert_planned(db: &Connection) -> String {
        insert_group(db, "sprints", "s");
        insert_group(db, "chantiers", "c");
        db.execute(
            "INSERT INTO members (login, github_id) VALUES ('octocat', 1)",
            [],
        )
        .unwrap();
        let id = insert_ticket(db, "2026-10-04", "Planned");
        let update = UpdateTicketParams {
            sprint_id: Some(Some("s".into())),
            chantier_id: Some(Some("c".into())),
            // Usernames are kept in lowercase
            assignee: Some(Some("OctoCat".into())),
            ..params(&id)
        };
        update_ticket_row(db, update, NOW).unwrap();
        id
    }

    /// The day, sprint, chantier and assignee of a ticket.
    fn planning(db: &Connection, id: &str) -> [Option<String>; 4] {
        let ticket = ticket_row(db, id);
        [
            ticket.day,
            ticket.sprint_id,
            ticket.chantier_id,
            ticket.assignee,
        ]
    }

    #[test]
    fn update_ticket_clears_only_the_given_part_of_the_planning() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_planned(&db);
        let set = ["2026-10-04", "s", "c", "octocat"].map(|value| Some(value.to_string()));
        assert_eq!(planning(&db, &id), set);
        let clears = [
            UpdateTicketParams {
                day: Some(None),
                ..params(&id)
            },
            UpdateTicketParams {
                sprint_id: Some(None),
                ..params(&id)
            },
            UpdateTicketParams {
                chantier_id: Some(None),
                ..params(&id)
            },
            UpdateTicketParams {
                assignee: Some(None),
                ..params(&id)
            },
        ];
        let mut expected = set;
        for (index, clear) in clears.into_iter().enumerate() {
            update_ticket_row(&db, clear, NOW).unwrap();
            expected[index] = None;
            assert_eq!(planning(&db, &id), expected);
        }
    }

    #[test]
    fn update_ticket_refuses_unknown_and_deleted_sprints_chantiers_and_members() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_planned(&db);
        let before = planning(&db, &id);
        for table in ["sprints", "chantiers"] {
            insert_group(&db, table, "deleted");
            delete_at(&db, table, "deleted", NOW);
        }
        for unknown in ["deleted", "unknown"] {
            let to = || Some(Some(unknown.to_string()));
            for update in [
                UpdateTicketParams {
                    sprint_id: to(),
                    ..params(&id)
                },
                UpdateTicketParams {
                    chantier_id: to(),
                    ..params(&id)
                },
                UpdateTicketParams {
                    assignee: to(),
                    ..params(&id)
                },
            ] {
                assert!(update_ticket_row(&db, update, NOW).is_err());
            }
        }
        assert_eq!(planning(&db, &id), before);
    }

    fn scope_tickets(db: &Connection, scope: &TicketScope) -> Vec<Ticket> {
        query_tickets(db, &TicketFilter::scope(scope, &Me::default())).unwrap()
    }

    #[test]
    fn scopes_deserialize_from_camel_case() {
        let scope = |json| serde_json::from_value::<TicketScope>(json);
        assert_eq!(
            scope(serde_json::json!({ "kind": "day", "day": "2026-10-04" })).unwrap(),
            TicketScope::Day {
                day: day("2026-10-04")
            }
        );
        assert_eq!(
            scope(serde_json::json!({ "kind": "backlog" })).unwrap(),
            TicketScope::Backlog
        );
        assert_eq!(
            scope(serde_json::json!({ "kind": "sprint", "id": "s" })).unwrap(),
            TicketScope::Sprint { id: "s".into() }
        );
        assert!(scope(serde_json::json!({ "kind": "day", "day": "20261004" })).is_err());
        assert!(scope(serde_json::json!({ "kind": "sprint" })).is_err());

        let planning = |json| serde_json::from_value::<Planning>(json).unwrap();
        assert_eq!(planning(serde_json::json!({})), Planning::default());
        let on_a_day_of_a_sprint = Planning {
            sprint_id: Some("s".into()),
            ..on("2026-10-04")
        };
        assert_eq!(
            planning(serde_json::json!({ "day": "2026-10-04", "sprintId": "s" })),
            on_a_day_of_a_sprint
        );
    }

    #[test]
    fn each_scope_lists_its_tickets_in_the_order_of_the_workspace() {
        let mut db = open_test_database(&WORKSPACE);
        insert_group(&db, "sprints", "s");
        insert_group(&db, "chantiers", "c");
        let mut create = |title: &str, day_raw: Option<&str>, sprint: Option<&str>| {
            let planning = Planning {
                day: day_raw.map(day),
                sprint_id: sprint.map(str::to_string),
                chantier_id: Some("c".into()),
            };
            create_ticket_row(
                &mut db,
                &planning,
                title,
                None,
                None,
                None,
                HashSet::new(),
                NOW,
            )
            .unwrap()
            .id
        };
        let later = create("Later", Some("2026-10-05"), Some("s"));
        let in_sprint = create("In the sprint", None, Some("s"));
        let sooner = create("Sooner", Some("2026-10-04"), Some("s"));
        let waiting = create("Waiting", None, None);
        let done = create("Done", None, None);
        let complete = UpdateTicketParams {
            completed: Some(true),
            ..params(&done)
        };
        update_ticket_row(&db, complete, NOW).unwrap();

        let listed = |db: &Connection, scope| -> Vec<String> {
            let tickets = scope_tickets(db, &scope);
            tickets.into_iter().map(|ticket| ticket.id).collect()
        };
        let sprint = TicketScope::Sprint { id: "s".into() };
        let chantier = TicketScope::Chantier { id: "c".into() };
        // Neither by day
        assert_eq!(
            listed(&db, sprint),
            [&later, &in_sprint, &sooner].map(String::clone)
        );
        assert_eq!(
            listed(&db, chantier.clone()),
            [&later, &in_sprint, &sooner, &waiting, &done].map(String::clone)
        );
        assert_eq!(
            listed(&db, TicketScope::Backlog),
            std::slice::from_ref(&waiting)
        );
        // The tickets of a deleted sprint are back in the backlog, unless they have a day
        delete_at(&db, "sprints", "s", NOW);
        assert_eq!(
            listed(&db, TicketScope::Backlog),
            [in_sprint.clone(), waiting.clone()]
        );
        // Those without a day are in no month, nor in the history
        let months: Vec<(String, u32)> = query_ticket_months(&db)
            .unwrap()
            .into_iter()
            .map(|stats| (stats.month, stats.count))
            .collect();
        assert_eq!(months, [("2026-10".to_string(), 2)]);
        let history = TicketFilter::between(&day("2000-01-01"), &day("2099-12-31"));
        assert_eq!(
            ids(&query_tickets(&db, &history).unwrap()),
            [sooner.as_str(), later.as_str()]
        );
        // One move for all the views
        reorder_ticket_row(&mut db, &waiting, &later, Placement::Before, NOW).unwrap();
        assert_eq!(
            listed(&db, chantier),
            [&waiting, &later, &in_sprint, &sooner, &done].map(String::clone)
        );
        assert_eq!(listed(&db, TicketScope::Backlog), [waiting, in_sprint]);
    }

    #[test]
    fn tickets_are_listed_by_ids_wherever_they_are_planned() {
        let db = open_test_database(&WORKSPACE);
        let planned = insert_ticket(&db, "2026-10-04", "Planned");
        let unplanned = insert_ticket(&db, "2026-10-04", "Unplanned");
        let deleted = insert_ticket(&db, "2026-10-04", "Deleted");
        insert_ticket(&db, "2026-10-04", "Not asked for");
        db.execute("UPDATE tickets SET day = NULL WHERE id = ?1", [&unplanned])
            .unwrap();
        delete_at(&db, "tickets", &deleted, NOW);
        let asked = [
            unplanned.clone(),
            deleted,
            "\"unknown\"".to_string(),
            planned.clone(),
        ];
        let tickets = query_tickets(&db, &TicketFilter::ids(&asked)).unwrap();
        assert_eq!(ids(&tickets), [planned.as_str(), unplanned.as_str()]);
        assert!(query_tickets(&db, &TicketFilter::ids(&[]))
            .unwrap()
            .is_empty());
    }

    #[test]
    fn create_ticket_refuses_a_deleted_or_unknown_sprint() {
        let mut db = open_test_database(&WORKSPACE);
        insert_group(&db, "sprints", "deleted");
        delete_at(&db, "sprints", "deleted", NOW);
        for sprint in ["deleted", "unknown"] {
            let planning = Planning {
                sprint_id: Some(sprint.into()),
                ..Planning::default()
            };
            let created = create_ticket_row(
                &mut db,
                &planning,
                "T",
                None,
                None,
                None,
                HashSet::new(),
                NOW,
            );
            assert!(created.is_err());
        }
        assert!(scope_tickets(&db, &TicketScope::Backlog).is_empty());
    }

    #[test]
    fn update_ticket_sets_completed_at_only_when_completed_changes() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        let complete = |completed, now| {
            update_ticket_row(
                &db,
                UpdateTicketParams {
                    completed: Some(completed),
                    ..params(&id)
                },
                now,
            )
            .unwrap();
            ticket_row(&db, &id).completed_at
        };
        assert_eq!(complete(true, NOW), Some(NOW));
        // Already completed: keeps the original completion time
        assert_eq!(complete(true, NOW + 60), Some(NOW));
        assert_eq!(complete(false, NOW + 120), None);
        assert_eq!(complete(false, NOW + 180), None);
    }

    #[test]
    fn update_ticket_without_completed_keeps_completed_at() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        update_ticket_row(
            &db,
            UpdateTicketParams {
                completed: Some(true),
                ..params(&id)
            },
            NOW,
        )
        .unwrap();
        update_ticket_row(
            &db,
            UpdateTicketParams {
                title: Some("Renamed".into()),
                ..params(&id)
            },
            NOW + 60,
        )
        .unwrap();
        assert_eq!(ticket_row(&db, &id).completed_at, Some(NOW));
    }

    #[test]
    fn update_ticket_sets_and_clears_urgent() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        assert_eq!(ticket_row(&db, &id).urgent, 0);
        let set_urgent = |urgent| {
            update_ticket_row(
                &db,
                UpdateTicketParams {
                    urgent: Some(urgent),
                    ..params(&id)
                },
                NOW,
            )
            .unwrap();
            ticket_row(&db, &id).urgent
        };
        assert_eq!(set_urgent(true), 1);
        assert_eq!(set_urgent(true), 1);
        assert_eq!(set_urgent(false), 0);
    }

    #[test]
    fn update_ticket_sets_started_at_only_when_started() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        let start = |started, now| {
            update_ticket_row(
                &db,
                UpdateTicketParams {
                    started: Some(started),
                    ..params(&id)
                },
                now,
            )
            .unwrap();
            ticket_row(&db, &id).started_at
        };
        assert_eq!(start(true, NOW), Some(NOW));
        // Already started: keeps the original start time
        assert_eq!(start(true, NOW + 60), Some(NOW));
        assert_eq!(start(false, NOW + 120), None);
        assert_eq!(start(false, NOW + 180), None);
        assert_eq!(start(true, NOW + 240), Some(NOW + 240));
    }

    #[test]
    fn update_ticket_keeps_urgent_and_started_at_when_completed_or_moved() {
        let mut db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        let flagged = UpdateTicketParams {
            urgent: Some(true),
            started: Some(true),
            ..params(&id)
        };
        update_ticket_row(&db, flagged, NOW).unwrap();
        // Completed then reopened: back where it was on the board
        for completed in [true, false] {
            let toggled = UpdateTicketParams {
                completed: Some(completed),
                ..params(&id)
            };
            update_ticket_row(&db, toggled, NOW + 60).unwrap();
        }
        // Carried over to the next day, as unfinished tickets are
        move_ticket_rows(&mut db, vec![id.clone()], &day("2026-10-05"), NOW + 120).unwrap();
        let ticket = ticket_row(&db, &id);
        assert_eq!((ticket.urgent, ticket.started_at), (1, Some(NOW)));
        let listed = &day_tickets(&db, "2026-10-05")[0];
        assert!(listed.urgent);
        assert_eq!(
            listed.started_at,
            Some(Timestamp::from_second(NOW).unwrap())
        );
    }

    #[test]
    fn update_ticket_ignores_deleted_and_unknown_tickets() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Deleted");
        db.execute("UPDATE tickets SET deleted_at = 1 WHERE id = ?1", [&id])
            .unwrap();
        let rename = UpdateTicketParams {
            title: Some("Renamed".into()),
            ..params(&id)
        };
        assert!(update_ticket_row(&db, rename, NOW).is_err());
        let moved = UpdateTicketParams {
            day: Some(Some(day("2026-10-05"))),
            ..params(&id)
        };
        assert!(update_ticket_row(&db, moved, NOW).is_err());
        assert_eq!(ticket_row(&db, &id).title, "Deleted");
        assert!(update_ticket_row(&db, params("unknown"), NOW).is_err());
    }

    #[test]
    fn set_ticket_description_stores_it_as_typed() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        let description = "    indented code\n\n- [ ] task\n";
        assert_eq!(
            set_ticket_description_row(&db, &id, description, NOW).unwrap(),
            Some(description.to_string())
        );
        let ticket = ticket_row(&db, &id);
        assert_eq!(ticket.description.as_deref(), Some(description));
        assert_eq!(ticket.title, "Title");
        assert_eq!(ticket.updated_at, NOW);
        assert_eq!(
            day_tickets(&db, "2026-10-04")[0].description.as_deref(),
            Some(description)
        );
    }

    #[test]
    fn set_ticket_description_removes_it_if_blank() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Title");
        set_ticket_description_row(&db, &id, "Some details", NOW).unwrap();
        assert_eq!(
            set_ticket_description_row(&db, &id, " \n\t\n", NOW + 60).unwrap(),
            None
        );
        let ticket = ticket_row(&db, &id);
        assert_eq!(ticket.description, None);
        assert_eq!(ticket.updated_at, NOW + 60);
    }

    #[test]
    fn set_ticket_description_fails_for_deleted_and_unknown_tickets() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Deleted");
        set_ticket_description_row(&db, &id, "Kept", NOW).unwrap();
        delete_at(&db, "tickets", &id, NOW);
        assert!(set_ticket_description_row(&db, &id, "Changed", NOW + 60).is_err());
        let ticket = ticket_row(&db, &id);
        assert_eq!(ticket.description.as_deref(), Some("Kept"));
        assert_eq!(ticket.updated_at, NOW);
        assert!(set_ticket_description_row(&db, "unknown", "Changed", NOW).is_err());
    }

    #[test]
    fn move_tickets_moves_them_to_the_day_in_the_order_of_the_workspace() {
        let mut db = open_test_database(&WORKSPACE);
        let older = insert_ticket(&db, "2026-10-04", "Older");
        let newer = insert_ticket(&db, "2026-10-06", "Newer");
        let today = insert_ticket(&db, "2026-10-07", "Today");
        move_ticket_rows(
            &mut db,
            vec![newer.clone(), older.clone(), today.clone()],
            &day("2026-10-07"),
            NOW,
        )
        .unwrap();
        assert_eq!(
            ids(&day_tickets(&db, "2026-10-07")),
            [older.as_str(), newer.as_str(), today.as_str()]
        );
    }

    /// Inserts tickets titled `titles` on 2026-10-04, in this order, returning their IDs.
    fn insert_day(db: &Connection, titles: &[&str]) -> Vec<String> {
        titles
            .iter()
            .map(|title| insert_ticket(db, "2026-10-04", title))
            .collect()
    }

    /// The titles of the non-deleted tickets of 2026-10-04, in display order.
    fn day_titles(db: &Connection) -> Vec<String> {
        day_tickets(db, "2026-10-04")
            .into_iter()
            .map(|ticket| ticket.title)
            .collect()
    }

    #[test]
    fn reorder_ticket_puts_it_before_or_after_its_target() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, b, c, d] = insert_day(&db, &["A", "B", "C", "D"]).try_into().unwrap();
        reorder_ticket_row(&mut db, &d, &b, Placement::Before, NOW).unwrap();
        assert_eq!(day_titles(&db), ["A", "D", "B", "C"]);
        reorder_ticket_row(&mut db, &a, &b, Placement::After, NOW).unwrap();
        assert_eq!(day_titles(&db), ["D", "B", "A", "C"]);
        assert_eq!(ticket_row(&db, &a).updated_at, NOW);
        // At either end
        reorder_ticket_row(&mut db, &c, &d, Placement::Before, NOW).unwrap();
        assert_eq!(day_titles(&db), ["C", "D", "B", "A"]);
        reorder_ticket_row(&mut db, &c, &a, Placement::After, NOW).unwrap();
        assert_eq!(day_titles(&db), ["D", "B", "A", "C"]);
    }

    #[test]
    fn reorder_ticket_moves_it_past_its_neighbor() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, b, c] = insert_day(&db, &["A", "B", "C"]).try_into().unwrap();
        // Its own position, right next to the target, is left out
        reorder_ticket_row(&mut db, &a, &b, Placement::After, NOW).unwrap();
        assert_eq!(day_titles(&db), ["B", "A", "C"]);
        reorder_ticket_row(&mut db, &c, &a, Placement::Before, NOW).unwrap();
        assert_eq!(day_titles(&db), ["B", "C", "A"]);
        // Already there
        reorder_ticket_row(&mut db, &b, &c, Placement::Before, NOW).unwrap();
        assert_eq!(day_titles(&db), ["B", "C", "A"]);
    }

    #[test]
    fn reorder_ticket_never_collides_with_a_deleted_ticket() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, deleted, _, moved] = insert_day(&db, &["A", "Deleted", "B", "Moved"])
            .try_into()
            .unwrap();
        delete_at(&db, "tickets", &deleted, NOW);
        // Between A and B as shown, so between A and the deleted ticket in fact
        reorder_ticket_row(&mut db, &moved, &a, Placement::After, NOW).unwrap();
        assert_eq!(day_titles(&db), ["A", "Moved", "B"]);
        restore_ticket_row(&mut db, &deleted, &[], NOW).unwrap();
        assert_eq!(day_titles(&db), ["A", "Moved", "Deleted", "B"]);
    }

    #[test]
    fn reorder_ticket_ignores_the_ticket_itself() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, _] = insert_day(&db, &["A", "B"]).try_into().unwrap();
        let before = ticket_row(&db, &a);
        reorder_ticket_row(&mut db, &a, &a, Placement::After, NOW).unwrap();
        let after = ticket_row(&db, &a);
        assert_eq!(
            (after.position, after.updated_at),
            (before.position, before.updated_at)
        );
    }

    #[test]
    fn reorder_ticket_separates_equal_positions_keeping_their_order() {
        for (placement, expected) in [
            (Placement::Before, ["A", "B", "Moved", "C", "D", "Last"]),
            (Placement::After, ["A", "B", "C", "Moved", "D", "Last"]),
        ] {
            let mut db = open_test_database(&WORKSPACE);
            // In the order of their IDs, which decides between equal positions
            let [a, b, c, d, last, moved] = insert_day(&db, &["A", "B", "C", "D", "Last", "Moved"])
                .try_into()
                .unwrap();
            // As after a pull; the moved one too, which is left out
            let position = ticket_row(&db, &a).position;
            for id in [&b, &c, &d, &moved] {
                db.execute(
                    "UPDATE tickets SET position = ?2 WHERE id = ?1",
                    [id, &position],
                )
                .unwrap();
            }
            assert_eq!(day_titles(&db), ["A", "B", "C", "D", "Moved", "Last"]);

            reorder_ticket_row(&mut db, &moved, &c, placement, NOW).unwrap();
            assert_eq!(day_titles(&db), expected);
            let positions: HashSet<String> = [&a, &b, &c, &d, &last, &moved]
                .map(|id| ticket_row(&db, id).position)
                .into();
            assert_eq!(positions.len(), 6);
            // Only one was moved by the user
            assert_eq!(ticket_row(&db, &moved).updated_at, NOW);
            assert_eq!(ticket_row(&db, &b).updated_at, 0);
        }
    }

    #[test]
    fn reorder_ticket_moves_it_among_the_tickets_of_the_other_days() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, b] = insert_day(&db, &["A", "B"]).try_into().unwrap();
        let other_day = insert_ticket(&db, "2026-10-05", "Other day");
        reorder_ticket_row(&mut db, &other_day, &b, Placement::Before, NOW).unwrap();
        let position = |id| ticket_row(&db, id).position;
        assert!(position(&a) < position(&other_day) && position(&other_day) < position(&b));
        assert_eq!(
            ticket_row(&db, &other_day).day.as_deref(),
            Some("2026-10-05")
        );
    }

    #[test]
    fn reorder_ticket_fails_for_deleted_or_unknown_tickets() {
        let mut db = open_test_database(&WORKSPACE);
        let [a, deleted] = insert_day(&db, &["A", "Deleted"]).try_into().unwrap();
        delete_at(&db, "tickets", &deleted, NOW);
        let unknown = "unknown".to_string();
        for (id, target) in [
            (&a, &deleted),
            (&deleted, &a),
            (&a, &unknown),
            (&unknown, &a),
        ] {
            assert!(
                reorder_ticket_row(&mut db, id, target, Placement::Before, NOW).is_err(),
                "{id} before {target}"
            );
        }
        assert_eq!(day_titles(&db), ["A"]);
        assert_eq!(ticket_row(&db, &a).updated_at, 0);
    }

    #[test]
    fn reorder_ticket_placement_deserializes_from_camel_case() {
        let placement: Placement = serde_json::from_value(serde_json::json!("before")).unwrap();
        assert_eq!(placement, Placement::Before);
        assert!(serde_json::from_value::<Placement>(serde_json::json!("Before")).is_err());
    }

    #[test]
    fn move_tickets_moves_none_if_one_is_deleted_or_unknown() {
        let mut db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Kept");
        let deleted = insert_ticket(&db, "2026-10-04", "Deleted");
        db.execute(
            "UPDATE tickets SET deleted_at = 1 WHERE id = ?1",
            [&deleted],
        )
        .unwrap();
        for other in [deleted, "unknown".to_string()] {
            let result =
                move_ticket_rows(&mut db, vec![id.clone(), other], &day("2026-10-07"), NOW);
            assert!(result.is_err());
            assert_eq!(ticket_row(&db, &id).day.as_deref(), Some("2026-10-04"));
        }
    }

    #[test]
    fn move_tickets_to_sprint_keeps_the_rest_of_their_planning() {
        let mut db = open_test_database(&WORKSPACE);
        let planned = insert_planned(&db);
        let other = insert_ticket(&db, "2026-10-05", "Other");
        insert_group(&db, "sprints", "next");
        let ids = || vec![planned.clone(), other.clone()];
        let sprint_of = |db: &Connection, id: &str| ticket_row(db, id).sprint_id;

        move_ticket_rows_to_sprint(&mut db, ids(), Some("next"), NOW).unwrap();
        let ticket = ticket_row(&db, &planned);
        assert_eq!(ticket.sprint_id.as_deref(), Some("next"));
        assert_eq!(ticket.day.as_deref(), Some("2026-10-04"));
        assert_eq!(ticket.chantier_id.as_deref(), Some("c"));
        assert_eq!(sprint_of(&db, &other).as_deref(), Some("next"));

        // All or none
        assert!(move_ticket_rows_to_sprint(&mut db, ids(), Some("unknown"), NOW).is_err());
        let with_unknown = vec![planned.clone(), "unknown".into()];
        assert!(move_ticket_rows_to_sprint(&mut db, with_unknown, None, NOW).is_err());
        assert_eq!(sprint_of(&db, &planned).as_deref(), Some("next"));

        move_ticket_rows_to_sprint(&mut db, ids(), None, NOW).unwrap();
        assert_eq!(
            (sprint_of(&db, &planned), sprint_of(&db, &other)),
            (None, None)
        );
    }

    #[test]
    fn offers_the_tickets_whose_page_is_of_the_chantier_in_notion() {
        use crate::{links::snapshot::LinkSnapshot, notion::snapshot::tests::parsed_ticket};

        const PAGE: &str = "0b7c1f7a2f0e4a579d6c3f1f00000001";
        let mut db = open_test_database(&WORKSPACE);
        for id in ["export", "other", "deleted"] {
            insert_group(&db, "chantiers", id);
        }
        db.execute(
            "UPDATE chantiers SET notion_page_id = ?1 WHERE id = 'export'",
            [PAGE],
        )
        .unwrap();
        db.execute(
            "UPDATE chantiers SET deleted_at = 1 WHERE id = 'deleted'",
            [],
        )
        .unwrap();
        // The page of the test ticket is related to this one
        let snapshot = LinkSnapshot::NotionPage(parsed_ticket()).to_db().unwrap();
        let link = |ticket_id: &str, n: u32, snapshot: Option<&str>| {
            db.execute(
                "INSERT INTO ticket_links (id, ticket_id, url, kind, notion_id, snapshot, fetched_at, created_at)
                 VALUES (?1 || ?2, ?1, 'https://www.notion.so/' || ?2, 'notion', printf('%032d', ?2), ?3, 0, 0)",
                (ticket_id, n, snapshot),
            )
            .unwrap();
        };
        let mut ids = Vec::new();
        for (title, chantier_id) in [
            ("Planned", None),
            ("Second", None),
            ("In another one", Some("other")),
            ("In a deleted one", Some("deleted")),
            ("Not read", None),
            ("Gone", None),
        ] {
            let id = insert_ticket(&db, "2026-10-04", title);
            db.execute(
                "UPDATE tickets SET chantier_id = ?2 WHERE id = ?1",
                (&id, chantier_id),
            )
            .unwrap();
            // Twice, as two of its pages can be
            link(&id, 0, (title != "Not read").then_some(&*snapshot));
            link(&id, 1, (title != "Not read").then_some(&*snapshot));
            ids.push(id);
        }
        delete_at(&db, "tickets", &ids[5], 1);
        let offered = |db: &Connection, chantier: &str| -> Vec<String> {
            let tickets = query_tickets(db, &TicketFilter::matching(chantier)).unwrap();
            tickets.into_iter().map(|ticket| ticket.title).collect()
        };
        assert_eq!(
            offered(&db, "export"),
            ["Planned", "Second", "In a deleted one"]
        );
        assert_eq!(offered(&db, "other"), [""; 0]);

        refuse_matching_ticket_rows(&mut db, &ids[1..2], "export", NOW).unwrap();
        refuse_matching_ticket_rows(&mut db, &ids[1..2], "export", NOW).unwrap();
        assert_eq!(offered(&db, "export"), ["Planned", "In a deleted one"]);

        move_ticket_rows_to_chantier(&mut db, ids[..1].to_vec(), Some("export"), NOW).unwrap();
        let ticket = ticket_row(&db, &ids[0]);
        assert_eq!(ticket.chantier_id.as_deref(), Some("export"));
        assert_eq!(ticket.day.as_deref(), Some("2026-10-04"));
        assert_eq!(offered(&db, "export"), ["In a deleted one"]);
        let unknown =
            move_ticket_rows_to_chantier(&mut db, ids[..1].to_vec(), Some("deleted"), NOW);
        assert!(unknown.is_err());
        // As it was, to undo
        move_ticket_rows_to_chantier(&mut db, ids[..1].to_vec(), None, NOW).unwrap();
        assert_eq!(offered(&db, "export"), ["Planned", "In a deleted one"]);
    }

    /// Adds a tag, returning its ID.
    fn insert_tag(db: &Connection, name: &str) -> String {
        let id = Uuid::now_v7().to_string();
        db.execute(
            "INSERT INTO tags (id, name, color, created_at, updated_at) VALUES (?1, ?2, 0, 0, 0)",
            (&id, name),
        )
        .unwrap();
        id
    }

    fn tag_ticket(db: &Connection, ticket_id: &str, tag_id: &str) {
        db.execute(
            "INSERT INTO ticket_tags (ticket_id, tag_id) VALUES (?1, ?2)",
            [ticket_id, tag_id],
        )
        .unwrap();
    }

    /// Deletes the row `id` of `table` (`tickets` or `tags`) at `at`, as `delete_ticket` and `delete_tag` do.
    fn delete_at(db: &Connection, table: &str, id: &str, at: i64) {
        db.execute(
            &format!("UPDATE {table} SET deleted_at = ?2 WHERE id = ?1"),
            (id, at),
        )
        .unwrap();
    }

    fn tag_deleted_at(db: &Connection, id: &str) -> Option<i64> {
        db.query_row("SELECT deleted_at FROM tags WHERE id = ?1", [id], |r| {
            r.get(0)
        })
        .unwrap()
    }

    fn ids(tickets: &[Ticket]) -> Vec<&str> {
        tickets.iter().map(|ticket| ticket.id.as_str()).collect()
    }

    fn day_tickets(db: &Connection, day_raw: &str) -> Vec<Ticket> {
        scope_tickets(db, &TicketScope::Day { day: day(day_raw) })
    }

    #[test]
    fn restore_ticket_puts_it_back_at_its_position() {
        let mut db = open_test_database(&WORKSPACE);
        let first = insert_ticket(&db, "2026-10-04", "First");
        let last = insert_ticket(&db, "2026-10-04", "Last");
        delete_at(&db, "tickets", &last, NOW);
        // Added once it was deleted: still after it.
        let added = insert_ticket(&db, "2026-10-04", "Added");

        restore_ticket_row(&mut db, &last, &[], NOW + 60).unwrap();
        assert_eq!(
            ids(&day_tickets(&db, "2026-10-04")),
            [first.as_str(), last.as_str(), added.as_str()]
        );
        let restored = ticket_row(&db, &last);
        assert_eq!(restored.deleted_at, None);
        assert_eq!(restored.updated_at, NOW + 60);
    }

    #[test]
    fn restore_ticket_restores_the_given_deleted_tags() {
        let mut db = open_test_database(&WORKSPACE);
        let urgent = insert_tag(&db, "urgent");
        let errands = insert_tag(&db, "errands");
        let id = insert_ticket(&db, "2026-10-04", "Restored");
        let other = insert_ticket(&db, "2026-10-05", "Other");
        tag_ticket(&db, &id, &urgent);
        tag_ticket(&db, &id, &errands);
        tag_ticket(&db, &other, &urgent);
        delete_at(&db, "tags", &urgent, NOW);
        delete_at(&db, "tags", &errands, NOW);
        delete_at(&db, "tickets", &id, NOW);

        restore_ticket_row(&mut db, &id, std::slice::from_ref(&urgent), NOW + 60).unwrap();
        assert_eq!(tag_deleted_at(&db, &urgent), None);
        assert_eq!(tag_deleted_at(&db, &errands), Some(NOW));
        // Back on its other ticket too, while the tag left deleted stays linked, hidden.
        assert_eq!(day_tickets(&db, "2026-10-04")[0].tag_ids, [urgent.as_str()]);
        assert_eq!(day_tickets(&db, "2026-10-05")[0].tag_ids, [urgent.as_str()]);
    }

    #[test]
    fn restore_ticket_fails_without_changes_for_other_tags() {
        let mut db = open_test_database(&WORKSPACE);
        let deleted_tag = insert_tag(&db, "deleted");
        let kept_tag = insert_tag(&db, "kept");
        let elsewhere = insert_tag(&db, "elsewhere");
        let id = insert_ticket(&db, "2026-10-04", "Deleted");
        let other = insert_ticket(&db, "2026-10-04", "Other");
        tag_ticket(&db, &id, &deleted_tag);
        tag_ticket(&db, &id, &kept_tag);
        tag_ticket(&db, &other, &elsewhere);
        delete_at(&db, "tags", &deleted_tag, NOW);
        delete_at(&db, "tags", &elsewhere, NOW);
        delete_at(&db, "tickets", &id, NOW);

        // Each along with its deleted tag: one of its non-deleted tags, a deleted tag of another ticket, an unknown
        // one.
        for invalid in [kept_tag, elsewhere.clone(), "unknown".into()] {
            let tag_ids = [deleted_tag.clone(), invalid.clone()];
            assert!(
                restore_ticket_row(&mut db, &id, &tag_ids, NOW + 60).is_err(),
                "{invalid}"
            );
            assert_eq!(ticket_row(&db, &id).deleted_at, Some(NOW));
            assert_eq!(tag_deleted_at(&db, &deleted_tag), Some(NOW));
        }
        assert_eq!(tag_deleted_at(&db, &elsewhere), Some(NOW));
    }

    #[test]
    fn restore_ticket_fails_for_non_deleted_and_unknown_tickets() {
        let mut db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Not deleted");
        assert!(restore_ticket_row(&mut db, &id, &[], NOW).is_err());
        assert_eq!(ticket_row(&db, &id).updated_at, 0);
        assert!(restore_ticket_row(&mut db, "unknown", &[], NOW).is_err());
    }

    #[test]
    fn query_tickets_includes_each_ticket_tags_and_links_once() {
        let db = open_test_database(&WORKSPACE);
        let linked = insert_ticket(&db, "2026-10-10", "Linked");
        let unlinked = insert_ticket(&db, "2026-10-10", "Unlinked");
        db.execute_batch(
            "INSERT INTO tags (id, name, color, created_at, updated_at) VALUES ('a', 'A', 0, 0, 0), ('b', 'B', 0, 0, 0);",
        )
        .unwrap();
        for tag_id in ["a", "b"] {
            db.execute(
                "INSERT INTO ticket_tags (ticket_id, tag_id) VALUES (?1, ?2)",
                (&linked, tag_id),
            )
            .unwrap();
        }
        for (id, number) in [("l1", 1), ("l2", 2)] {
            db.execute(
                "INSERT INTO ticket_links (id, ticket_id, kind, url, github_owner, github_repo, github_number, created_at)
                 VALUES (?1, ?2, 'github_issue', ?1, 'o', 'r', ?3, 0)",
                (id, &linked, number),
            )
            .unwrap();
        }

        let tickets = day_tickets(&db, "2026-10-10");
        assert_eq!(tickets.len(), 2);
        let ticket = |id: &str| tickets.iter().find(|ticket| ticket.id == id).unwrap();
        assert_eq!(ticket(&linked).tag_ids, ["a", "b"]);
        let labels: Vec<&str> = ticket(&linked)
            .links
            .iter()
            .map(|link| link.label.as_str())
            .collect();
        assert_eq!(labels, ["r#1", "r#2"]);
        assert!(ticket(&unlinked).links.is_empty());
    }

    #[test]
    fn create_ticket_from_link_creates_it_with_its_link_at_the_end() {
        let mut db = open_test_database(&WORKSPACE);
        let first = insert_ticket(&db, "2026-10-10", "First");
        let link = links::parse("https://github.com/pierreyoda/todai/pull/58/files").unwrap();

        let ticket = create_with_link(
            &mut db,
            &on("2026-10-10"),
            "  Add todo_links table and link chips ",
            link,
            NOW,
        )
        .unwrap();
        assert_eq!(ticket.title, "Add todo_links table and link chips");
        assert!(ticket.position > ticket_row(&db, &first).position);
        assert_eq!(ticket.links.len(), 1);
        assert_eq!(
            ticket.links[0].url,
            "https://github.com/pierreyoda/todai/pull/58"
        );
        let listed = day_tickets(&db, "2026-10-10");
        assert_eq!(listed[1].links[0].label, "todai#58");
    }

    #[test]
    fn create_ticket_from_link_creates_nothing_without_a_title() {
        let mut db = open_test_database(&WORKSPACE);
        let link = links::parse("https://example.org").unwrap();
        assert!(create_with_link(&mut db, &on("2026-10-10"), " ", link, NOW).is_err());
        let count: i64 = db
            .query_row("SELECT COUNT(*) FROM tickets", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    fn create_tagged(db: &mut Connection, tag_id: &str) -> Result<Ticket> {
        let tag_ids = HashSet::from([tag_id.to_string()]);
        create_ticket_row(
            db,
            &on("2026-10-10"),
            "Tagged",
            None,
            None,
            None,
            tag_ids,
            NOW,
        )
    }

    #[test]
    fn create_ticket_only_assigns_it_to_a_member() {
        let mut db = open_test_database(&WORKSPACE);
        db.execute(
            "INSERT INTO members (login, github_id) VALUES ('octocat', 1)",
            [],
        )
        .unwrap();
        let mut create = |assignee| {
            let day = on("2026-10-10");
            create_ticket_row(
                &mut db,
                &day,
                "T",
                None,
                None,
                Some(assignee),
                HashSet::new(),
                NOW,
            )
        };
        assert_eq!(
            create("octocat").unwrap().assignee.as_deref(),
            Some("octocat")
        );
        assert!(create("hubot").is_err());
        assert_eq!(day_tickets(&db, "2026-10-10").len(), 1);
    }

    #[test]
    fn create_ticket_creates_it_with_its_tags() {
        let mut db = open_test_database(&WORKSPACE);
        let work = insert_tag(&db, "Work");
        let ticket = create_tagged(&mut db, &work).unwrap();
        assert_eq!(ticket.tag_ids, [work.as_str()]);
        assert_eq!(day_tickets(&db, "2026-10-10")[0].tag_ids, [work.as_str()]);
    }

    #[test]
    fn create_ticket_creates_nothing_with_a_deleted_or_unknown_tag() {
        let mut db = open_test_database(&WORKSPACE);
        let deleted = insert_tag(&db, "Deleted");
        delete_at(&db, "tags", &deleted, NOW);
        assert!(create_tagged(&mut db, &deleted).is_err());
        assert!(create_tagged(&mut db, "unknown").is_err());
        assert!(day_tickets(&db, "2026-10-10").is_empty());
    }

    #[test]
    fn update_ticket_replaces_the_tags_only_when_given() {
        let db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Tagged");
        let (work, home) = (insert_tag(&db, "Work"), insert_tag(&db, "Home"));
        tag_ticket(&db, &id, &work);
        let rename = UpdateTicketParams {
            title: Some("Renamed".into()),
            ..params(&id)
        };
        update_ticket_row(&db, rename, NOW).unwrap();
        assert_eq!(day_tickets(&db, "2026-10-04")[0].tag_ids, [work.as_str()]);
        let retag = UpdateTicketParams {
            tag_ids: Some(HashSet::from([home.clone()])),
            ..params(&id)
        };
        update_ticket_row(&db, retag, NOW).unwrap();
        assert_eq!(day_tickets(&db, "2026-10-04")[0].tag_ids, [home.as_str()]);
    }

    #[test]
    fn update_ticket_changes_nothing_with_an_unknown_tag_within_a_transaction() {
        let mut db = open_test_database(&WORKSPACE);
        let id = insert_ticket(&db, "2026-10-04", "Tagged");
        let work = insert_tag(&db, "Work");
        tag_ticket(&db, &id, &work);
        let tx = db.transaction().unwrap();
        let update = UpdateTicketParams {
            title: Some("Renamed".into()),
            tag_ids: Some(HashSet::from(["unknown".to_string()])),
            ..params(&id)
        };
        assert!(update_ticket_row(&tx, update, NOW).is_err());
        // Rolled back, as by `update_ticket`
        drop(tx);
        let ticket = &day_tickets(&db, "2026-10-04")[0];
        assert_eq!(ticket.title, "Tagged");
        assert_eq!(ticket.tag_ids, [work.as_str()]);
    }
}
