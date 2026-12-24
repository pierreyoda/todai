//! The bulk edit of the synced tickets: sets a column of their pages in Notion, or their sprint (see `sprint_change`), or
//! both. It's the only thing that todai changes there, one ticket at a time, and only if it's still as the user saw it.

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::{
        chantier_refresh::connection,
        chantiers::refused,
        sprint_change::{self, ResolvedSprint, SprintEdit},
        sprints::day_at,
        synced_tickets::{PullRequests, TicketSync},
        ticket_places::Places,
    },
    errors::Result,
    integrations::{IntegrationProblem, Provider},
    links::snapshot::FetchedItem,
    notion::{
        setup,
        snapshot::NotionOptionValue,
        tickets::{ChangeAnswer, FetchedTicket, OptionChange, TicketChange},
        Notion,
    },
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::{NotionName, NotionTickets, PageId},
};

/// What a bulk edit changes, as picked by the user. Only for this workspace: it isn't shared with the team.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BulkEdit {
    /// A status or a select column of the tickets.
    pub column: NotionName,
    /// Those that it can be set to, in Notion's order. None until the user picks them.
    pub options: Vec<NotionOptionValue>,
}

/// What became of the change of a ticket.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
pub enum ChangeOutcome {
    Updated,
    /// It was already as asked in Notion.
    Unchanged,
    /// Its value isn't the one that the user saw anymore, but this one: left as is.
    Changed {
        current: Option<NotionOptionValue>,
    },
    /// Its sprints aren't those that the user saw anymore: with the names of the ones that didn't end. Left as is.
    Moved {
        sprints: Vec<String>,
    },
    /// It's in more sprints than Notion gives: left as is.
    TooManySprints,
    /// Its page can't be read, or isn't a ticket anymore.
    Gone,
    /// The token can't change the page.
    NotAllowed,
    /// The database doesn't have the column or the option anymore, or the sprint.
    Missing,
    /// Notion couldn't be asked. The ticket may be changed if `is_unsure`: asking again tells it.
    Problem {
        problem: IntegrationProblem,
        is_unsure: bool,
    },
}

/// What a bulk edit changes in the active workspace. `None` without a database of tickets. Doesn't ask Notion.
#[tauri::command]
pub async fn get_bulk_edit(state: State<'_, AppState>) -> Result<Option<BulkEdit>> {
    load(&*state.db()?)
}

#[tauri::command]
pub async fn set_bulk_edit(state: State<'_, AppState>, edit: BulkEdit) -> Result<()> {
    save(&*state.db()?, &edit)
}

/// What to set a column of a ticket to, by their IDs.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct OptionEdit {
    pub column_id: String,
    /// What the user saw: `None` for an empty one.
    pub expected: Option<String>,
    pub option_id: String,
}

/// Changes the page of the ticket `ticket_id` in Notion as `option` and `sprint` tell, at once, if what they change is
/// still as expected there. Then gives the ticket what its page tells. Fails without asking Notion if the user didn't pick
/// this column and this option for the bulk edit, or if tickets can't be put in this sprint.
#[tauri::command]
pub async fn change_notion_ticket(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    ticket_id: String,
    option: Option<OptionEdit>,
    sprint: Option<SprintEdit>,
) -> Result<ChangeOutcome> {
    let edit = TicketEdit { option, sprint };
    let now = Timestamp::now();
    change(&state, &notion, &*keychain, &ticket_id, &edit, now).await
}

/// What to change on the page of a ticket.
#[derive(Debug, Clone, Default)]
struct TicketEdit {
    option: Option<OptionEdit>,
    sprint: Option<SprintEdit>,
}

fn load(db: &Connection) -> Result<Option<BulkEdit>> {
    let Some(tickets) = setup::load_tickets(db)? else {
        return Ok(None);
    };
    let saved: Option<String> = db
        .prepare_cached("SELECT setup FROM notion_bulk_edits WHERE data_source_id = ?1")?
        .query_row([tickets.data_source_id.as_str()], |row| row.get(0))
        .optional()?;
    Ok(Some(match saved {
        Some(saved) => serde_json::from_str(&saved)?,
        None => BulkEdit {
            column: tickets.status_column,
            options: Vec::new(),
        },
    }))
}

fn save(db: &Connection, edit: &BulkEdit) -> Result<()> {
    let tickets =
        setup::load_tickets(db)?.ok_or_else(|| refused("The tickets don't come from Notion"))?;
    db.prepare_cached(
        "INSERT INTO notion_bulk_edits (data_source_id, setup) VALUES (?1, ?2)
         ON CONFLICT (data_source_id) DO UPDATE SET setup = excluded.setup",
    )?
    .execute((
        tickets.data_source_id.as_str(),
        serde_json::to_string(edit)?,
    ))?;
    Ok(())
}

/// The database of the tickets, and the page of the ticket `ticket_id`, if the user allowed what `edit` sets.
fn allowed(db: &Connection, ticket_id: &str, edit: &TicketEdit) -> Result<(NotionTickets, PageId)> {
    if let Some(option) = &edit.option {
        let is_picked = load(db)?.is_some_and(|picked| {
            picked.column.id == option.column_id
                && picked.options.iter().any(|it| it.id == option.option_id)
        });
        if !is_picked {
            return Err(refused("This status isn't one of those of the bulk edit"));
        }
    }
    let tickets =
        setup::load_tickets(db)?.ok_or_else(|| refused("The tickets don't come from Notion"))?;
    let page_id: Option<Option<String>> = db
        .prepare_cached("SELECT notion_page_id FROM tickets WHERE id = ?1 AND deleted_at IS NULL")?
        .query_row([ticket_id], |row| row.get(0))
        .optional()?;
    let page_id = page_id
        .flatten()
        .ok_or_else(|| refused("This ticket doesn't come from Notion"))?;
    Ok((tickets, page_id.try_into()?))
}

async fn change(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    ticket_id: &str,
    edit: &TicketEdit,
    now: Timestamp,
) -> Result<ChangeOutcome> {
    // For this ticket only: the refreshes go on between two of them
    let _refreshing = state.refreshing().await;

    let Some(connected) = connection(state)? else {
        return Err(refused("This workspace isn't connected to Notion"));
    };
    let (tickets, page_id, sprint) = {
        let db = state.db()?;
        let (tickets, page_id) = allowed(&db, ticket_id, edit)?;
        let sprint = edit.sprint.as_ref();
        let sprint = sprint.map(|sprint| sprint.resolve(&db, &day_at(now)?));
        (tickets, page_id, sprint.transpose()?)
    };
    let option = edit.option.as_ref().map(|option| OptionChange {
        column_id: &option.column_id,
        expected: option.expected.as_deref(),
        option_id: &option.option_id,
    });
    let asked = TicketChange {
        option,
        sprint: sprint.as_ref().map(ResolvedSprint::change),
    };
    let answer = notion
        .change_ticket(secrets, &connected.0, &tickets, &page_id, asked)
        .await;
    let noted = match &answer {
        ChangeAnswer::Problem { problem, .. } => Err(problem.clone()),
        _ => Ok(()),
    };
    state.note(Provider::Notion, &connected.0, &noted);
    let (outcome, item) = match answer {
        ChangeAnswer::Updated(item) => (ChangeOutcome::Updated, item),
        ChangeAnswer::Unchanged(item) => (ChangeOutcome::Unchanged, Some(item)),
        ChangeAnswer::Changed { item, current } => (ChangeOutcome::Changed { current }, Some(item)),
        ChangeAnswer::Moved { item, sprints } => {
            let sprints = sprint_change::names(&*state.db()?, &sprints)?;
            (ChangeOutcome::Moved { sprints }, Some(item))
        }
        ChangeAnswer::TooManySprints => (ChangeOutcome::TooManySprints, None),
        ChangeAnswer::Gone => (ChangeOutcome::Gone, None),
        ChangeAnswer::NotAllowed => (ChangeOutcome::NotAllowed, None),
        ChangeAnswer::Missing => (ChangeOutcome::Missing, None),
        ChangeAnswer::Problem { problem, is_unsure } => {
            log::warn!("Could not change a ticket in Notion: {problem}");
            (ChangeOutcome::Problem { problem, is_unsure }, None)
        }
    };
    if connection(state)?.as_ref() == Some(&connected) {
        let mut db = state.db()?;
        if setup::load_tickets(&db)?.as_ref() == Some(&tickets) {
            let transaction = db.transaction()?;
            if let Some(item) = item {
                keep(&transaction, *item, now)?;
            }
            let is_done = matches!(outcome, ChangeOutcome::Updated | ChangeOutcome::Unchanged);
            if let Some(sprint) = edit.sprint.as_ref().filter(|_| is_done) {
                sprint.put(&transaction, ticket_id, now)?;
            }
            transaction.commit()?;
        }
    }
    Ok(outcome)
}

/// Gives to the ticket of the page `item` what it tells. Its unknown pull requests are left to the next refresh.
fn keep(db: &Connection, item: FetchedItem, now: Timestamp) -> Result<()> {
    let Some(ticket) = FetchedTicket::new(item) else {
        return Ok(());
    };
    let pull_requests = PullRequests::load(db, std::iter::once(&ticket.page))?;
    let mut sync = TicketSync {
        places: Places::load(db, day_at(now)?)?,
        pull_requests: &pull_requests,
        now: now.as_second(),
    };
    sync.apply_known(db, &[ticket])?;
    Ok(())
}

#[cfg(test)]
#[path = "bulk_edit_tests.rs"]
mod tests;
