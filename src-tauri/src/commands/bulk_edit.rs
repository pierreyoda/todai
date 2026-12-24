//! The bulk edit of the synced tickets: sets a column of their pages in Notion. It's the only thing that todai changes
//! there, one ticket at a time, and only if its value is still the one that the user saw.

use jiff::Timestamp;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::{
        chantier_refresh::connection,
        chantiers::refused,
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
        tickets::{FetchedTicket, OptionAnswer, OptionChange},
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
pub enum OptionOutcome {
    Updated,
    /// It already had this option in Notion.
    Unchanged,
    /// Its value isn't the one that the user saw anymore, but this one: left as is.
    Changed {
        current: Option<NotionOptionValue>,
    },
    /// Its page can't be read, or isn't a ticket anymore.
    Gone,
    /// The token can't change the page.
    NotAllowed,
    /// The database doesn't have the column or the option anymore.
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

/// Sets the column `column_id` of the page of the ticket `ticket_id` to `option_id` in Notion, if it's still `expected`
/// there (their IDs, `None` for an empty one), then gives the ticket what its page tells. Fails without asking Notion if
/// the user didn't pick this column and this option for the bulk edit.
#[tauri::command]
pub async fn set_notion_option(
    state: State<'_, AppState>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    ticket_id: String,
    column_id: String,
    expected: Option<String>,
    option_id: String,
) -> Result<OptionOutcome> {
    let change = OptionChange {
        column_id: &column_id,
        expected: expected.as_deref(),
        option_id: &option_id,
    };
    set_option(
        &state,
        &notion,
        &*keychain,
        &ticket_id,
        change,
        Timestamp::now(),
    )
    .await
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

/// The database of the tickets, and the page of the ticket `ticket_id`, if the user allowed this `change`.
fn allowed(
    db: &Connection,
    ticket_id: &str,
    change: OptionChange<'_>,
) -> Result<(NotionTickets, PageId)> {
    let is_picked = load(db)?.is_some_and(|edit| {
        edit.column.id == change.column_id
            && edit.options.iter().any(|it| it.id == change.option_id)
    });
    let tickets = setup::load_tickets(db)?.filter(|_| is_picked);
    let tickets =
        tickets.ok_or_else(|| refused("This status isn't one of those of the bulk edit"))?;
    let page_id: Option<Option<String>> = db
        .prepare_cached("SELECT notion_page_id FROM tickets WHERE id = ?1 AND deleted_at IS NULL")?
        .query_row([ticket_id], |row| row.get(0))
        .optional()?;
    let page_id = page_id
        .flatten()
        .ok_or_else(|| refused("This ticket doesn't come from Notion"))?;
    Ok((tickets, page_id.try_into()?))
}

async fn set_option(
    state: &AppState,
    notion: &Notion,
    secrets: &impl SecretStore,
    ticket_id: &str,
    change: OptionChange<'_>,
    now: Timestamp,
) -> Result<OptionOutcome> {
    // For this ticket only: the refreshes go on between two of them
    let _refreshing = state.refreshing().await;

    let Some(connected) = connection(state)? else {
        return Err(refused("This workspace isn't connected to Notion"));
    };
    let (tickets, page_id) = allowed(&*state.db()?, ticket_id, change)?;
    let answer = notion
        .set_option(secrets, &connected.0, &tickets, &page_id, change)
        .await;
    let noted = match &answer {
        OptionAnswer::Problem { problem, .. } => Err(problem.clone()),
        _ => Ok(()),
    };
    state.note(Provider::Notion, &connected.0, &noted);
    let (outcome, item) = match answer {
        OptionAnswer::Updated(item) => (OptionOutcome::Updated, item),
        OptionAnswer::Unchanged(item) => (OptionOutcome::Unchanged, Some(item)),
        OptionAnswer::Changed { item, current } => (OptionOutcome::Changed { current }, Some(item)),
        OptionAnswer::Gone => (OptionOutcome::Gone, None),
        OptionAnswer::NotAllowed => (OptionOutcome::NotAllowed, None),
        OptionAnswer::Missing => (OptionOutcome::Missing, None),
        OptionAnswer::Problem { problem, is_unsure } => {
            log::warn!("Could not change a ticket in Notion: {problem}");
            (OptionOutcome::Problem { problem, is_unsure }, None)
        }
    };
    let is_in_use = connection(state)?.as_ref() == Some(&connected);
    if let Some(item) = item.filter(|_| is_in_use) {
        let mut db = state.db()?;
        if setup::load_tickets(&db)?.as_ref() == Some(&tickets) {
            keep(&mut db, *item, now)?;
        }
    }
    Ok(outcome)
}

/// Gives to the ticket of the page `item` what it tells. Its unknown pull requests are left to the next refresh.
fn keep(db: &mut Connection, item: FetchedItem, now: Timestamp) -> Result<()> {
    let Some(ticket) = FetchedTicket::new(item) else {
        return Ok(());
    };
    let transaction = db.transaction()?;
    let pull_requests = PullRequests::load(&transaction, std::iter::once(&ticket.page))?;
    let mut sync = TicketSync {
        places: Places::load(&transaction, day_at(now)?)?,
        pull_requests: &pull_requests,
        now: now.as_second(),
    };
    sync.apply_known(&transaction, &[ticket])?;
    Ok(transaction.commit()?)
}

#[cfg(test)]
#[path = "bulk_edit_tests.rs"]
mod tests;
