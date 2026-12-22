//! The statuses of the tickets in Notion, as the user arranged them to sort the tickets of the chantiers: they all share
//! the same database. Only for this workspace: they aren't shared with the team.

use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use tauri::State;

use crate::{
    commands::chantiers::refused,
    errors::Result,
    notion::{setup, snapshot::NotionOptionValue},
    state::AppState,
    team::files::NotionTickets,
};

/// The statuses of the tickets, in the order to sort them by.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketStatuses {
    /// Empty until Notion told them.
    pub statuses: Vec<TicketStatus>,
    /// Whether the user changed their order, or hid some: they follow Notion otherwise.
    pub is_arranged: bool,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketStatus {
    #[serde(flatten)]
    pub option: NotionOptionValue,
    /// Whether its tickets are left out when they're sorted by status.
    pub is_hidden: bool,
}

/// How the user arranged the statuses, by their ID.
#[derive(Serialize, Deserialize, Debug, Clone, Default, PartialEq)]
pub struct Arrangement {
    pub order: Vec<String>,
    pub hidden: Vec<String>,
}

/// The statuses of the tickets, as Notion last told and as the user arranged them. Doesn't ask Notion.
#[tauri::command]
pub async fn get_ticket_statuses(state: State<'_, AppState>) -> Result<TicketStatuses> {
    ticket_statuses(&*state.db()?)
}

/// Arranges the statuses of the tickets, for all the chantiers: as Notion does if `None`.
#[tauri::command]
pub async fn arrange_ticket_statuses(
    state: State<'_, AppState>,
    arrangement: Option<Arrangement>,
) -> Result<()> {
    arrange(&*state.db()?, arrangement)
}

/// What's kept about the statuses of `setup`, if Notion told them.
fn load(
    db: &Connection,
    setup: &NotionTickets,
) -> Result<Option<(Vec<NotionOptionValue>, Option<Arrangement>)>> {
    let row: Option<(String, Option<String>)> = db
        .prepare_cached(
            "SELECT statuses, arrangement FROM notion_ticket_statuses
             WHERE data_source_id = ?1 AND column_id = ?2",
        )?
        .query_row(
            [setup.data_source_id.as_str(), &setup.status_column.id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((statuses, arrangement)) = row else {
        return Ok(None);
    };
    let arrangement = arrangement
        .map(|it| serde_json::from_str(&it))
        .transpose()?;
    Ok(Some((serde_json::from_str(&statuses)?, arrangement)))
}

fn ticket_statuses(db: &Connection) -> Result<TicketStatuses> {
    let Some(setup) = setup::load_tickets(db)? else {
        return Ok(TicketStatuses::default());
    };
    let Some((statuses, arrangement)) = load(db, &setup)? else {
        return Ok(TicketStatuses::default());
    };
    let is_arranged = arrangement.is_some();
    let arrangement = arrangement.unwrap_or_default();
    let statuses = arranged(&statuses, &arrangement.order)
        .into_iter()
        .map(|option| TicketStatus {
            is_hidden: arrangement.hidden.contains(&option.id),
            option: option.clone(),
        })
        .collect();
    Ok(TicketStatuses {
        statuses,
        is_arranged,
    })
}

/// `statuses`, which are in Notion's order, in this `order` of their IDs. Those that it doesn't have, e.g. new ones, come
/// right after the one that they follow in Notion.
fn arranged<'a>(statuses: &'a [NotionOptionValue], order: &[String]) -> Vec<&'a NotionOptionValue> {
    let mut all: Vec<&NotionOptionValue> = Vec::with_capacity(statuses.len());
    for id in order {
        let known = statuses.iter().find(|status| status.id == *id);
        all.extend(known.filter(|status| !all.contains(status)));
    }
    let mut previous: Option<&NotionOptionValue> = None;
    for status in statuses {
        if !all.contains(&status) {
            let before = all.iter().position(|it| Some(*it) == previous);
            all.insert(before.map_or(0, |index| index + 1), status);
        }
        previous = Some(status);
    }
    all
}

fn arrange(db: &Connection, arrangement: Option<Arrangement>) -> Result<()> {
    let not_read = || refused("The statuses of the tickets were not read in Notion yet");
    let setup = setup::load_tickets(db)?.ok_or_else(not_read)?;
    let (statuses, _) = load(db, &setup)?.ok_or_else(not_read)?;
    let arrangement = arrangement.and_then(|Arrangement { order, hidden }| {
        let order = arranged(&statuses, &order);
        let is_hidden = |status: &&NotionOptionValue| hidden.contains(&status.id);
        let ids = |statuses: Vec<&NotionOptionValue>| -> Vec<String> {
            statuses.into_iter().map(|it| it.id.clone()).collect()
        };
        let hidden: Vec<&NotionOptionValue> = statuses.iter().filter(is_hidden).collect();
        // The same as in Notion: a change of their order there is to be followed
        let is_same = hidden.is_empty() && order.iter().copied().eq(&statuses);
        (!is_same).then(|| Arrangement {
            order: ids(order),
            hidden: ids(hidden),
        })
    });
    db.prepare_cached(
        "UPDATE notion_ticket_statuses SET arrangement = :arrangement
         WHERE data_source_id = :data_source_id AND column_id = :column_id",
    )?
    .execute(named_params! {
        ":arrangement": arrangement.map(|it| serde_json::to_string(&it)).transpose()?,
        ":data_source_id": setup.data_source_id.as_str(),
        ":column_id": setup.status_column.id,
    })?;
    Ok(())
}

/// Keeps the `statuses` that Notion gave with the tickets of `setup`, in its order. When one of them changed, e.g. was
/// renamed, all the tickets are to be read again: Notion doesn't tell that their pages changed. To be called before
/// noting the check.
pub(super) fn save(
    db: &Connection,
    setup: &NotionTickets,
    statuses: &[NotionOptionValue],
) -> Result<()> {
    if let Some((before, _)) = load(db, setup)? {
        if before == statuses {
            return Ok(());
        }
        let is_changed =
            |status: &NotionOptionValue| before.iter().any(|it| it.id == status.id && it != status);
        if statuses.iter().any(is_changed) {
            db.prepare_cached("UPDATE chantier_ticket_checks SET fully_checked_at = NULL")?
                .execute([])?;
        }
    }
    db.prepare_cached(
        "INSERT INTO notion_ticket_statuses (data_source_id, column_id, statuses)
         VALUES (:data_source_id, :column_id, :statuses)
         ON CONFLICT (data_source_id, column_id) DO UPDATE SET statuses = excluded.statuses",
    )?
    .execute(named_params! {
        ":data_source_id": setup.data_source_id.as_str(),
        ":column_id": setup.status_column.id,
        ":statuses": serde_json::to_string(statuses)?,
    })?;
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::{
        commands::ticket_sync::tests::two_chantiers, notion::setup::save_tickets,
        notion::tickets::tests::setup,
    };

    fn option(id: &str, name: &str) -> NotionOptionValue {
        NotionOptionValue {
            id: id.into(),
            name: name.into(),
            color: "default".into(),
        }
    }

    fn options(ids: &[&str]) -> Vec<NotionOptionValue> {
        ids.iter().map(|id| option(id, id)).collect()
    }

    fn ids(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    /// The IDs of the statuses in their order, with a `-` before the hidden ones.
    pub(in crate::commands) fn shown(db: &Connection) -> Vec<String> {
        let statuses = ticket_statuses(db).unwrap().statuses;
        let shown = statuses
            .into_iter()
            .map(|TicketStatus { option, is_hidden }| {
                format!("{}{}", if is_hidden { "-" } else { "" }, option.id)
            });
        shown.collect()
    }

    fn arrange_as(db: &Connection, order: &[&str], hidden: &[&str]) {
        let arrangement = Arrangement {
            order: ids(order),
            hidden: ids(hidden),
        };
        arrange(db, Some(arrangement)).unwrap();
    }

    fn is_arranged(db: &Connection) -> bool {
        ticket_statuses(db).unwrap().is_arranged
    }

    /// A workspace whose tickets have the statuses `a`, `b` and `c`.
    fn with_statuses() -> Connection {
        let db = two_chantiers();
        save_tickets(&db, Some(&setup()), 1).unwrap();
        save(&db, &setup(), &options(&["a", "b", "c"])).unwrap();
        db
    }

    #[test]
    fn there_are_none_until_notion_tells_them() {
        let db = two_chantiers();
        assert_eq!(ticket_statuses(&db).unwrap(), TicketStatuses::default());
        assert!(arrange(&db, None).is_err());
        save_tickets(&db, Some(&setup()), 1).unwrap();
        assert_eq!(ticket_statuses(&db).unwrap(), TicketStatuses::default());
        assert!(arrange(&db, None).is_err());
    }

    #[test]
    fn they_follow_notion_until_arranged() {
        let db = with_statuses();
        assert_eq!(shown(&db), ["a", "b", "c"]);
        save(&db, &setup(), &options(&["c", "a", "b"])).unwrap();
        assert_eq!(shown(&db), ["c", "a", "b"]);
        assert!(!is_arranged(&db));

        arrange_as(&db, &["b", "a", "c"], &["c"]);
        save(&db, &setup(), &options(&["a", "b", "c"])).unwrap();
        assert_eq!(shown(&db), ["b", "a", "-c"]);
        assert!(is_arranged(&db));

        arrange(&db, None).unwrap();
        assert_eq!(shown(&db), ["a", "b", "c"]);
        assert!(!is_arranged(&db));
    }

    #[test]
    fn the_same_order_as_notion_isn_t_an_arrangement() {
        let db = with_statuses();
        arrange_as(&db, &["a", "b", "c"], &["gone"]);
        assert!(!is_arranged(&db));
        arrange_as(&db, &["a", "b", "c"], &["b"]);
        assert_eq!(shown(&db), ["a", "-b", "c"]);
    }

    #[test]
    fn a_new_status_comes_after_the_one_it_follows_in_notion() {
        let db = with_statuses();
        arrange_as(&db, &["c", "b", "a"], &["b"]);
        save(&db, &setup(), &options(&["new", "a", "b", "other", "c"])).unwrap();
        assert_eq!(shown(&db), ["new", "c", "-b", "other", "a"]);
        // One that's gone isn't there anymore
        save(&db, &setup(), &options(&["a", "c"])).unwrap();
        assert_eq!(shown(&db), ["c", "a"]);
    }

    #[test]
    fn each_status_column_has_its_own() {
        let db = with_statuses();
        arrange_as(&db, &["c", "b", "a"], &[]);
        let mut other = setup();
        other.status_column.id = "other".into();
        save_tickets(&db, Some(&other), 2).unwrap();
        assert_eq!(shown(&db), [""; 0]);
        save_tickets(&db, Some(&setup()), 3).unwrap();
        assert_eq!(shown(&db), ["c", "b", "a"]);
    }

    #[test]
    fn a_renamed_status_reads_the_tickets_again() {
        let db = with_statuses();
        let page = "0".repeat(32);
        db.execute(
            "INSERT INTO chantier_ticket_checks (page_id, checked_at, fully_checked_at) VALUES (?1, 5, 5)",
            [&page],
        )
        .unwrap();
        let read_at = || -> Option<i64> {
            let sql = "SELECT fully_checked_at FROM chantier_ticket_checks";
            db.query_row(sql, [], |row| row.get(0)).unwrap()
        };
        save(&db, &setup(), &options(&["b", "a", "new"])).unwrap();
        assert_eq!(read_at(), Some(5));
        save(&db, &setup(), &[option("b", "Renamed"), option("a", "a")]).unwrap();
        assert_eq!(read_at(), None);
    }
}
