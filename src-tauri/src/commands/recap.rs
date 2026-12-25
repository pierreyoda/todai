//! People in Team: who has the tickets of the sprints and of the chantiers, and the columns of Team Recap. The user picks
//! the people, among those that the tickets have in Notion. It only reads the tickets.
//!
//! These people were only those of Team Recap at first: `recap_people`, `recap_state` and `recap.json` keep its name, for
//! older versions of todai to find them.

use std::collections::HashSet;

use jiff::Timestamp;
use rusqlite::Connection;
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        chantiers::comparable,
        planning::{progress_state, state_of, WEIGHT},
        team::members,
        ticket_statuses,
        tickets::Me,
    },
    database::models::DbTimestamp,
    errors::{Result, TodaiError},
    models::core::ProgressState,
    notion::chantiers::NotionPerson,
    state::AppState,
    team::{
        files::{Login, Member, MAX_RECAP_PEOPLE},
        store::save_recap_people,
    },
};

/// Someone who has tickets in Notion, for the user to pick.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct TicketPerson {
    pub id: String,
    pub name: String,
    pub is_me: bool,
    /// How many tickets they have in the asked sprint.
    pub tickets: u32,
}

/// Someone that the user picked: a column of Team Recap.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapPerson {
    /// Notion's.
    pub id: String,
    /// As Notion last told.
    pub name: String,
    pub is_me: bool,
    /// The username of the team member who's the same person, if there's one: nobody else in the recap has it.
    pub github_login: Option<String>,
}

/// A team member who isn't in the recap, but who's someone that has tickets in Notion.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MissingMember {
    pub login: String,
    /// Who they are in Notion.
    pub person_id: String,
    pub name: String,
}

/// Someone of the recap who's certainly a team member, for the user to confirm: e.g. one who joined the team since.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MemberSuggestion {
    pub person_id: String,
    pub login: String,
}

#[derive(Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapPeople {
    /// In the order of the columns.
    pub people: Vec<RecapPerson>,
    pub suggestions: Vec<MemberSuggestion>,
    pub missing_members: Vec<MissingMember>,
}

/// How far a ticket is.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum RecapStatus {
    ToDo,
    InProgress,
    Done,
    /// Whether it's completed or not: its status in Notion tells so.
    Cancelled,
}

/// A ticket of a sprint, with only what Team Recap needs of it.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapTicket {
    pub id: String,
    pub title: String,
    /// Maybe a deleted one's, to ignore.
    pub chantier_id: Option<String>,
    pub status: RecapStatus,
    /// Whether its status in Notion is one of those that `ticket_statuses` tells: then it's in progress.
    pub is_almost_done: bool,
    /// Its points, if it has some.
    pub weight: Option<u32>,
    /// The GitHub username of who has it in todai.
    pub assignee: Option<String>,
    /// Set if it's synced with a page in Notion.
    pub page: Option<RecapPage>,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapPage {
    /// Unknown until its link comes, e.g. from a teammate.
    pub url: Option<String>,
    /// Who has it in Notion, by their ID. Unknown until this workspace reads the page, e.g. when a teammate added it.
    pub people: Option<Vec<String>>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RecapTickets {
    /// Those of the sprint, in the order of the workspace.
    pub tickets: Vec<RecapTicket>,
    /// Whether the workspace has any synced ticket, in this sprint or not: the people come from them.
    pub has_synced: bool,
}

/// How many tickets of the sprints and of the chantiers are the same for People in Team: in the same place, as far, and
/// had by the same people.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct PeopleTickets {
    /// Who has them in Notion, by their ID. Unknown as in `RecapPage`, and for those that aren't synced.
    pub people: Option<Vec<String>>,
    /// The GitHub username of who has them in todai.
    pub assignee: Option<String>,
    pub is_synced: bool,
    /// Maybe a deleted one's, to ignore.
    pub chantier_id: Option<String>,
    /// Whether they're in the asked sprint.
    pub is_in_sprint: bool,
    pub state: ProgressState,
    /// The points of each one, if they have some.
    pub weight: Option<u32>,
    pub count: u32,
}

/// The people that the user picked.
#[tauri::command]
pub async fn get_recap_people(state: State<'_, AppState>) -> Result<RecapPeople> {
    let team = Team::load(&state)?;
    recap_people(&*state.db()?, &team)
}

/// The people of the synced tickets, and those that the user picked: first those with the most tickets in the sprint
/// `sprint_id`.
#[tauri::command]
pub async fn list_ticket_people(
    state: State<'_, AppState>,
    sprint_id: Option<String>,
) -> Result<Vec<TicketPerson>> {
    let me = Me::load(&state.app_db())?;
    ticket_people(&*state.db()?, sprint_id.as_deref(), &me)
}

/// The tickets of the sprint `sprint_id`, with who has them: none without a sprint.
#[tauri::command]
pub async fn list_recap_tickets(
    state: State<'_, AppState>,
    sprint_id: Option<String>,
) -> Result<RecapTickets> {
    recap_tickets(&*state.db()?, sprint_id.as_deref())
}

/// The tickets of the chantiers and those of the sprint `sprint_id`, with who has them: the same ones together.
#[tauri::command]
pub async fn list_people_tickets(
    state: State<'_, AppState>,
    sprint_id: Option<String>,
) -> Result<Vec<PeopleTickets>> {
    people_tickets(&*state.db()?, sprint_id.as_deref())
}

/// Adds the person `id` at the end of the recap.
#[tauri::command]
pub async fn add_recap_person(state: State<'_, AppState>, id: String) -> Result<()> {
    let team = Team::load(&state)?;
    change(&mut *state.db()?, &team, now(), |db, people| {
        add(db, &team, people, &id)
    })
}

#[tauri::command]
pub async fn remove_recap_person(state: State<'_, AppState>, id: String) -> Result<()> {
    let team = Team::load(&state)?;
    change(&mut *state.db()?, &team, now(), |_, people| {
        people.retain(|person| person.id != id);
        Ok(())
    })
}

/// Moves the person `id` just before the one `before`, or to the end if `None`.
#[tauri::command]
pub async fn move_recap_person(
    state: State<'_, AppState>,
    id: String,
    before: Option<String>,
) -> Result<()> {
    let team = Team::load(&state)?;
    change(&mut *state.db()?, &team, now(), |_, people| {
        move_before(people, &id, before.as_deref())
    })
}

/// Tells that the person `id` is the team member `login`, rather than any other one of the recap, or none of them.
#[tauri::command]
pub async fn set_recap_member(
    state: State<'_, AppState>,
    id: String,
    login: Option<Login>,
) -> Result<()> {
    let team = Team::load(&state)?;
    change(&mut *state.db()?, &team, now(), |_, people| {
        set_member(people, &id, login.map(String::from))
    })
}

fn now() -> DbTimestamp {
    Timestamp::now().as_second()
}

/// Who the user and their teammates are.
#[derive(Debug, Default)]
struct Team {
    me: Me,
    members: Vec<Member>,
}

impl Team {
    fn load(state: &AppState) -> Result<Self> {
        // On its own, to unlock the app database: `members` locks it too
        let me = Me::load(&state.app_db())?;
        let members = members(state)?;
        Ok(Self { me, members })
    }

    fn is_me(&self, person_id: &str) -> bool {
        self.me.notion_user_id.as_deref() == Some(person_id)
    }

    /// The person of `known` that the member `member` is: the user is themself, and others have the same name, if they're
    /// the only ones.
    fn person_of<'a>(
        &self,
        member: &Member,
        known: &'a [NotionPerson],
    ) -> Option<&'a NotionPerson> {
        if self.me.login.as_deref() == Some(member.login.as_str()) {
            if let Some(id) = &self.me.notion_user_id {
                return known.iter().find(|person| person.id == *id);
            }
        }
        let name = comparable(member.name.as_deref()?);
        let has_name = |other: Option<&str>| other.is_some_and(|other| comparable(other) == name);
        let is_shared = self
            .members
            .iter()
            .any(|other| other.login != member.login && has_name(other.name.as_deref()));
        let mut same = known
            .iter()
            .filter(|person| has_name(person.name.as_deref()));
        let person = same.next().filter(|_| same.next().is_none())?;
        // Certainly someone else: the user is known
        (!is_shared && !name.is_empty() && !self.is_me(&person.id)).then_some(person)
    }

    /// The username of the member that the person `id` of `known` is, if one is.
    fn member_of(&self, id: &str, known: &[NotionPerson]) -> Option<String> {
        if self.is_me(id) {
            return self.me.login.clone();
        }
        self.members
            .iter()
            .find(|member| {
                self.person_of(member, known)
                    .is_some_and(|person| person.id == id)
            })
            .map(|member| member.login.to_string())
    }
}

/// Keeps the names of `people`, for their tickets only have their IDs. Those that Notion doesn't name stay as they were.
pub(super) fn save_names<'a>(
    db: &Connection,
    people: impl Iterator<Item = &'a NotionPerson>,
) -> Result<()> {
    let mut statement = db.prepare_cached(
        "INSERT INTO notion_people (id, name) VALUES (?1, ?2)
         ON CONFLICT (id) DO UPDATE SET name = excluded.name WHERE name <> excluded.name",
    )?;
    let mut saved = HashSet::new();
    for person in people {
        let name = person.name.as_deref().unwrap_or_default().trim();
        if !name.is_empty() && saved.insert(&person.id) {
            statement.execute([&*person.id, name])?;
        }
    }
    Ok(())
}

/// Everyone whose name is known.
fn known_people(db: &Connection) -> Result<Vec<NotionPerson>> {
    let mut statement = db.prepare_cached("SELECT id, name FROM notion_people ORDER BY id")?;
    let people = statement.query_map([], |row| {
        Ok(NotionPerson {
            id: row.get(0)?,
            name: row.get(1)?,
        })
    })?;
    Ok(people.collect::<rusqlite::Result<_>>()?)
}

/// The people of the recap, in their order.
fn load(db: &Connection, team: &Team) -> Result<Vec<RecapPerson>> {
    let mut statement = db.prepare_cached(
        "SELECT recap_people.id, COALESCE(notion_people.name, recap_people.name), github_login
         FROM recap_people
         LEFT JOIN notion_people USING (id)
         ORDER BY position, recap_people.id",
    )?;
    let people = statement.query_map([], |row| {
        let id: String = row.get(0)?;
        Ok(RecapPerson {
            is_me: team.is_me(&id),
            id,
            name: row.get(1)?,
            github_login: row.get(2)?,
        })
    })?;
    let mut people: Vec<RecapPerson> = people.collect::<rusqlite::Result<_>>()?;
    // Picked before the workspace had a team
    let login = &team.me.login;
    if login.is_some() && !people.iter().any(|person| person.github_login == *login) {
        let me = people
            .iter_mut()
            .find(|person| person.is_me && person.github_login.is_none());
        if let Some(me) = me {
            me.github_login.clone_from(login);
        }
    }
    Ok(people)
}

fn recap_people(db: &Connection, team: &Team) -> Result<RecapPeople> {
    let people = load(db, team)?;
    let known = known_people(db)?;
    let missing = team.members.iter().filter_map(|member| {
        let login = member.login.as_str();
        let person = team.person_of(member, &known)?;
        let is_there = people
            .iter()
            .any(|picked| picked.id == person.id || picked.github_login.as_deref() == Some(login));
        (!is_there).then(|| MissingMember {
            login: login.into(),
            person_id: person.id.clone(),
            name: person.name.clone().unwrap_or_default(),
        })
    });
    let is_picked = |login: &str| {
        let mut logins = people.iter().map(|it| it.github_login.as_deref());
        logins.any(|other| other == Some(login))
    };
    let alone = people.iter().filter(|it| it.github_login.is_none());
    let suggestions = alone.filter_map(|person| {
        let login = team.member_of(&person.id, &known)?;
        (!is_picked(&login)).then(|| MemberSuggestion {
            person_id: person.id.clone(),
            login,
        })
    });
    Ok(RecapPeople {
        suggestions: suggestions.collect(),
        missing_members: missing.collect(),
        people,
    })
}

fn ticket_people(db: &Connection, sprint_id: Option<&str>, me: &Me) -> Result<Vec<TicketPerson>> {
    let mut statement = db.prepare_cached(
        "WITH counts AS (
             SELECT person.value AS id, SUM(sprint_id IS NOT NULL AND sprint_id IS ?1) AS tickets
             FROM tickets
             JOIN ticket_links AS page ON page.ticket_id = tickets.id AND page.notion_id = tickets.notion_page_id
             JOIN json_each(page.snapshot, '$.data.synced.personIds') AS person
             WHERE deleted_at IS NULL
             GROUP BY person.value
         ),
         people AS (
             SELECT id FROM counts
             UNION
             SELECT id FROM recap_people
         )
         SELECT id, COALESCE(notion_people.name, recap_people.name) AS name, COALESCE(tickets, 0) AS tickets
         FROM people
         LEFT JOIN counts USING (id)
         LEFT JOIN notion_people USING (id)
         LEFT JOIN recap_people USING (id)
         WHERE COALESCE(notion_people.name, recap_people.name) IS NOT NULL
         ORDER BY 3 DESC, 2 COLLATE NOCASE, 1",
    )?;
    let people = statement.query_map([sprint_id], |row| {
        let id: String = row.get("id")?;
        Ok(TicketPerson {
            is_me: me.notion_user_id.as_ref() == Some(&id),
            id,
            name: row.get("name")?,
            tickets: row.get("tickets")?,
        })
    })?;
    Ok(people.collect::<rusqlite::Result<_>>()?)
}

/// Whether the status of a ticket, whose link to its page is `page`, is one of `names`, as SQL.
fn page_has_status(names: &str) -> String {
    format!("json_extract(page.snapshot, '$.data.status.name') IN ({names})")
}

fn recap_tickets(db: &Connection, sprint_id: Option<&str>) -> Result<RecapTickets> {
    let mut statement = db.prepare_cached(&format!(
        "SELECT tickets.id, title, chantier_id, assignee, {WEIGHT} AS weight, {} AS state,
                tickets.notion_page_id IS NOT NULL AS is_synced, page.url,
                json_extract(page.snapshot, '$.data.synced.personIds') AS people
         FROM tickets
         LEFT JOIN ticket_links AS page ON page.ticket_id = tickets.id AND page.notion_id = tickets.notion_page_id
         WHERE sprint_id = ?1 AND deleted_at IS NULL
         GROUP BY tickets.id
         ORDER BY tickets.position, tickets.id",
        state_of("?2", page_has_status)
    ))?;
    let rows = statement.query_map((sprint_id, ticket_statuses::told_apart(db)?), |row| {
        let is_synced: bool = row.get("is_synced")?;
        let state = progress_state(row.get("state")?);
        let people: Option<String> = row.get("people")?;
        Ok(RecapTicket {
            id: row.get("id")?,
            title: row.get("title")?,
            chantier_id: row.get("chantier_id")?,
            status: match state {
                ProgressState::Completed => RecapStatus::Done,
                // Even when Notion has its status in the "To do" group
                ProgressState::AlmostDone | ProgressState::Started => RecapStatus::InProgress,
                ProgressState::Left => RecapStatus::ToDo,
                ProgressState::Cancelled => RecapStatus::Cancelled,
            },
            is_almost_done: state == ProgressState::AlmostDone,
            weight: row.get("weight")?,
            assignee: row.get("assignee")?,
            page: is_synced
                .then(|| {
                    Ok::<_, rusqlite::Error>(RecapPage {
                        url: row.get("url")?,
                        people: people.and_then(|ids| serde_json::from_str(&ids).ok()),
                    })
                })
                .transpose()?,
        })
    })?;
    Ok(RecapTickets {
        tickets: rows.collect::<rusqlite::Result<_>>()?,
        has_synced: db.query_row(
            "SELECT EXISTS (SELECT 1 FROM tickets WHERE notion_page_id IS NOT NULL AND deleted_at IS NULL)",
            [],
            |row| row.get(0),
        )?,
    })
}

fn people_tickets(db: &Connection, sprint_id: Option<&str>) -> Result<Vec<PeopleTickets>> {
    let mut statement = db.prepare_cached(&format!(
        "WITH each_ticket AS (
             SELECT json_extract(page.snapshot, '$.data.synced.personIds') AS people, assignee,
                    tickets.notion_page_id IS NOT NULL AS is_synced, chantier_id,
                    sprint_id IS NOT NULL AND sprint_id IS ?1 AS is_in_sprint, {WEIGHT} AS weight,
                    {} AS state
             FROM tickets
             LEFT JOIN ticket_links AS page ON page.ticket_id = tickets.id AND page.notion_id = tickets.notion_page_id
             WHERE deleted_at IS NULL AND (chantier_id IS NOT NULL OR sprint_id = ?1)
             GROUP BY tickets.id
         )
         SELECT *, COUNT(*) AS count
         FROM each_ticket
         GROUP BY people, assignee, is_synced, chantier_id, is_in_sprint, state, weight
         ORDER BY chantier_id, is_in_sprint DESC, people, assignee, is_synced, state, weight",
        state_of("?2", page_has_status)
    ))?;
    let rows = statement.query_map((sprint_id, ticket_statuses::told_apart(db)?), |row| {
        let people: Option<String> = row.get("people")?;
        Ok(PeopleTickets {
            people: people.and_then(|ids| serde_json::from_str(&ids).ok()),
            assignee: row.get("assignee")?,
            is_synced: row.get("is_synced")?,
            chantier_id: row.get("chantier_id")?,
            is_in_sprint: row.get("is_in_sprint")?,
            state: progress_state(row.get("state")?),
            weight: row.get("weight")?,
            count: row.get("count")?,
        })
    })?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// Changes the people of the recap, as `edit` does: to share with the team then, but only if something changes.
fn change(
    db: &mut Connection,
    team: &Team,
    now: DbTimestamp,
    edit: impl FnOnce(&Connection, &mut Vec<RecapPerson>) -> Result<()>,
) -> Result<()> {
    let transaction = db.transaction()?;
    let before = load(&transaction, team)?;
    let mut people = before.clone();
    edit(&transaction, &mut people)?;
    if people != before {
        save(&transaction, &people, now)?;
    }
    transaction.commit()?;
    Ok(())
}

fn save(db: &Connection, people: &[RecapPerson], now: DbTimestamp) -> Result<()> {
    save_recap_people(
        db,
        people
            .iter()
            .map(|person| (&*person.id, &*person.name, person.github_login.as_deref())),
    )?;
    db.prepare_cached(
        "INSERT INTO recap_state (id, created_at, updated_at, updated_by) VALUES (1, ?1, ?1, NULL)
         ON CONFLICT (id) DO UPDATE SET updated_at = excluded.updated_at, updated_by = NULL",
    )?
    .execute([now])?;
    Ok(())
}

fn add(db: &Connection, team: &Team, people: &mut Vec<RecapPerson>, id: &str) -> Result<()> {
    if people.iter().any(|person| person.id == id) {
        return Ok(());
    }
    if people.len() >= MAX_RECAP_PEOPLE {
        return Err(TodaiError::CommandError(format!(
            "People in Team can't have more than {MAX_RECAP_PEOPLE} people"
        )));
    }
    let known = known_people(db)?;
    let name = known.iter().find(|person| person.id == id);
    let name = name.and_then(|person| person.name.clone());
    let name = name.ok_or_else(unknown_person)?;
    let github_login = team.member_of(id, &known).filter(|login| {
        people
            .iter()
            .all(|person| person.github_login.as_ref() != Some(login))
    });
    people.push(RecapPerson {
        id: id.into(),
        name,
        is_me: team.is_me(id),
        github_login,
    });
    Ok(())
}

fn move_before(people: &mut Vec<RecapPerson>, id: &str, before: Option<&str>) -> Result<()> {
    if before == Some(id) {
        return Ok(());
    }
    let person = people.remove(index_of(people, id)?);
    let index = match before {
        Some(before) => index_of(people, before)?,
        None => people.len(),
    };
    people.insert(index, person);
    Ok(())
}

fn set_member(people: &mut [RecapPerson], id: &str, login: Option<String>) -> Result<()> {
    let index = index_of(people, id)?;
    if login.is_some() {
        for person in people.iter_mut() {
            if person.github_login == login {
                person.github_login = None;
            }
        }
    }
    people[index].github_login = login;
    Ok(())
}

fn index_of(people: &[RecapPerson], id: &str) -> Result<usize> {
    let index = people.iter().position(|person| person.id == id);
    index.ok_or_else(unknown_person)
}

fn unknown_person() -> TodaiError {
    TodaiError::CommandError("This person isn't there anymore".into())
}

#[cfg(test)]
#[path = "recap_tests.rs"]
mod tests;
