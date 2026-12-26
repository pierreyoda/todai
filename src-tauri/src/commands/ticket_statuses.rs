//! The statuses of the tickets in Notion, as the user arranged them to sort the tickets of the chantiers, and those whose
//! tickets are almost done or cancelled, with the column of the date of each: they all share the same database. Only for
//! this workspace: they aren't shared with the team.

use std::collections::HashMap;

use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use tauri::State;

use crate::{
    commands::chantiers::refused,
    errors::Result,
    notion::{setup, snapshot::NotionOptionValue, status_dates, tickets::TicketStatusesInfo},
    state::AppState,
    team::files::{NotionName, NotionTickets},
};

/// What the user can tell of a status, for the progress of its tickets.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Meaning {
    /// Only what's left is to release its tickets.
    AlmostDone,
    /// Its tickets aren't to be done anymore.
    Cancelled,
}

impl Meaning {
    /// The names of the statuses that have it until the user picks them, in lowercase.
    fn names_at_first(self) -> &'static [&'static str] {
        match self {
            Self::AlmostDone => &["stable", "preprod", "preprod check"],
            Self::Cancelled => &["annulation", "annulé", "cancelled", "canceled"],
        }
    }

    /// Where the IDs of those that the user picked are, in `notion_ticket_statuses`.
    fn column(self) -> &'static str {
        match self {
            Self::AlmostDone => "almost_done",
            Self::Cancelled => "cancelled",
        }
    }

    /// Whether `status` has it, given those that the user `picked`, if they did.
    fn is_of(self, status: &NotionOptionValue, picked: Option<&[String]>) -> bool {
        match picked {
            Some(ids) => ids.contains(&status.id),
            None => {
                let name = status.name.trim().to_lowercase();
                self.names_at_first().contains(&&*name)
            }
        }
    }
}

/// The statuses of the tickets, in the order to sort them by.
#[derive(Serialize, Debug, Default, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketStatuses {
    /// Empty until Notion told them.
    pub statuses: Vec<TicketStatus>,
    /// Whether the user changed their order, or hid some: they follow Notion otherwise.
    pub is_arranged: bool,
    /// The date columns of the database, by name. Empty until Notion told them.
    pub date_columns: Vec<NotionName>,
}

#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketStatus {
    #[serde(flatten)]
    pub option: NotionOptionValue,
    /// Whether its tickets are left out when they're sorted by status.
    pub is_hidden: bool,
    /// Whether it completes its tickets, as picked with the database.
    pub is_finished: bool,
    /// Whether its tickets are told apart from those in progress. Never if it completes them, or if it's cancelled.
    pub is_almost_done: bool,
    /// Whether its tickets are left out of the progress, even if it completes them.
    pub is_cancelled: bool,
    /// The one of the date columns that tells when its tickets got it.
    pub date_column_id: Option<String>,
    /// Whether the user picked a column that the database doesn't have anymore.
    pub is_date_column_missing: bool,
}

/// The columns that the user picked for the dates of the statuses, by Notion's IDs: `None` for a status without one.
type PickedDates = HashMap<String, Option<String>>;

/// What's kept about the statuses of a column.
struct SavedStatuses {
    /// As Notion last told.
    statuses: Vec<NotionOptionValue>,
    arrangement: Option<Arrangement>,
    /// The IDs of those that the user picked as almost done.
    almost_done: Option<Vec<String>>,
    /// The same for the cancelled ones.
    cancelled: Option<Vec<String>>,
    /// The date columns, as Notion last told.
    date_columns: Vec<NotionName>,
    dates: Option<PickedDates>,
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

/// Arranges the statuses of the tickets, for all the chantiers and sprints: as Notion does if `None`. Those that are
/// almost done become `almost_done`, by their ID, unless it's `None`. The same for the `cancelled` ones, and for the
/// columns of their `dates`.
#[tauri::command]
pub async fn arrange_ticket_statuses(
    state: State<'_, AppState>,
    arrangement: Option<Arrangement>,
    almost_done: Option<Vec<String>>,
    cancelled: Option<Vec<String>>,
    dates: Option<HashMap<String, Option<String>>>,
) -> Result<()> {
    let mut db = state.db()?;
    let transaction = db.transaction()?;
    arrange(&transaction, arrangement)?;
    for (meaning, ids) in [
        (Meaning::AlmostDone, almost_done),
        (Meaning::Cancelled, cancelled),
    ] {
        if let Some(ids) = ids {
            pick(&transaction, meaning, &ids)?;
        }
    }
    if let Some(dates) = dates {
        pick_dates(&transaction, &dates)?;
    }
    Ok(transaction.commit()?)
}

/// What's kept about the statuses of `setup`, if Notion told them.
fn load(db: &Connection, setup: &NotionTickets) -> Result<Option<SavedStatuses>> {
    let row: Option<[Option<String>; 6]> = db
        .prepare_cached(
            "SELECT statuses, arrangement, almost_done, cancelled, date_columns, dates FROM notion_ticket_statuses
             WHERE data_source_id = ?1 AND column_id = ?2",
        )?
        .query_row(
            [setup.data_source_id.as_str(), &setup.status_column.id],
            |row| {
                Ok([
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ])
            },
        )
        .optional()?;
    let Some([statuses, arrangement, almost_done, cancelled, date_columns, dates]) = row else {
        return Ok(None);
    };
    Ok(Some(SavedStatuses {
        statuses: read(statuses)?.unwrap_or_default(),
        arrangement: read(arrangement)?,
        almost_done: read(almost_done)?,
        cancelled: read(cancelled)?,
        date_columns: read(date_columns)?.unwrap_or_default(),
        dates: read(dates)?,
    }))
}

fn read<T: DeserializeOwned>(json: Option<String>) -> Result<Option<T>> {
    Ok(json.map(|it| serde_json::from_str(&it)).transpose()?)
}

/// The names of the statuses that each `Meaning` has, as JSON: for the SQL of `names`.
pub(super) fn told_apart(db: &Connection) -> Result<String> {
    let statuses = ticket_statuses(db)?.statuses;
    let names = |has: fn(&TicketStatus) -> bool| -> Vec<&str> {
        let some = statuses.iter().filter(|status| has(status));
        some.map(|status| &*status.option.name).collect()
    };
    let told = json!({
        Meaning::AlmostDone.column(): names(|it| it.is_almost_done),
        Meaning::Cancelled.column(): names(|it| it.is_cancelled),
    });
    Ok(told.to_string())
}

/// Lists the names of the statuses that have this `meaning`, as SQL, `told_apart` being the parameter `param`.
pub(super) fn names(param: &str, meaning: Meaning) -> String {
    format!(
        "SELECT value FROM json_each({param}, '$.{}')",
        meaning.column()
    )
}

/// Whether `status` completes the tickets of `setup`.
fn is_finished(setup: &NotionTickets, status: &NotionOptionValue) -> bool {
    let mut finished = setup.finished_options.iter();
    finished.any(|option| option.id == status.id)
}

pub(super) fn ticket_statuses(db: &Connection) -> Result<TicketStatuses> {
    let Some(setup) = setup::load_tickets(db)? else {
        return Ok(TicketStatuses::default());
    };
    let Some(saved) = load(db, &setup)? else {
        return Ok(TicketStatuses::default());
    };
    let SavedStatuses {
        statuses,
        arrangement,
        almost_done,
        cancelled,
        date_columns,
        dates,
    } = saved;
    let is_arranged = arrangement.is_some();
    let arrangement = arrangement.unwrap_or_default();
    let mut statuses: Vec<TicketStatus> = arranged(&statuses, &arrangement.order)
        .into_iter()
        .map(|option| {
            let is_finished = is_finished(&setup, option);
            let is_cancelled = Meaning::Cancelled.is_of(option, cancelled.as_deref());
            TicketStatus {
                is_hidden: arrangement.hidden.contains(&option.id),
                is_finished,
                is_almost_done: !is_finished
                    && !is_cancelled
                    && Meaning::AlmostDone.is_of(option, almost_done.as_deref()),
                is_cancelled,
                date_column_id: None,
                is_date_column_missing: false,
                option: option.clone(),
            }
        })
        .collect();
    let by_name = dates_at_first(&statuses, &date_columns);
    for status in &mut statuses {
        let id = &status.option.id;
        let picked = dates.as_ref().and_then(|dates| dates.get(id)).cloned();
        let column = picked.unwrap_or_else(|| by_name.get(id).cloned());
        let is_there = |id: &String| date_columns.iter().any(|column| column.id == *id);
        status.is_date_column_missing = column.as_ref().is_some_and(|id| !is_there(id));
        status.date_column_id = column.filter(is_there);
    }
    Ok(TicketStatuses {
        statuses,
        is_arranged,
        date_columns,
    })
}

/// The date columns of `statuses` until the user picks them, by the ID of the status.
fn dates_at_first(statuses: &[TicketStatus], columns: &[NotionName]) -> HashMap<String, String> {
    let options: Vec<_> = statuses
        .iter()
        .map(|status| (&status.option, status.is_almost_done))
        .collect();
    status_dates::by_name(&options, columns)
        .into_iter()
        .map(|(status, column)| (status.into(), column.into()))
        .collect()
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

/// The database of the tickets, and its statuses as Notion last told: refused until then.
fn known(db: &Connection) -> Result<(NotionTickets, Vec<NotionOptionValue>)> {
    let not_read = || refused("The statuses of the tickets were not read in Notion yet");
    let setup = setup::load_tickets(db)?.ok_or_else(not_read)?;
    let saved = load(db, &setup)?.ok_or_else(not_read)?;
    Ok((setup, saved.statuses))
}

/// Makes the statuses `ids` the ones that have this `meaning`, and no other.
fn pick(db: &Connection, meaning: Meaning, ids: &[String]) -> Result<()> {
    let (setup, statuses) = known(db)?;
    let can_have_it =
        |it: &&NotionOptionValue| meaning == Meaning::Cancelled || !is_finished(&setup, it);
    let is_picked = |it: &NotionOptionValue| ids.contains(&it.id);
    let mut possible = statuses.iter().filter(can_have_it);
    // The same as at first: one that Notion adds is then still found by its name
    let is_same = possible.all(|it| is_picked(it) == meaning.is_of(it, None));
    let picked: Vec<&String> = statuses
        .iter()
        .filter(|it| can_have_it(it) && is_picked(it))
        .map(|it| &it.id)
        .collect();
    db.prepare_cached(&format!(
        "UPDATE notion_ticket_statuses SET {} = :picked
         WHERE data_source_id = :data_source_id AND column_id = :column_id",
        meaning.column()
    ))?
    .execute(named_params! {
        ":picked": (!is_same).then(|| serde_json::to_string(&picked)).transpose()?,
        ":data_source_id": setup.data_source_id.as_str(),
        ":column_id": setup.status_column.id,
    })?;
    Ok(())
}

/// Makes the columns `dates` the ones of the dates of the statuses, once those that are almost done are picked. A status
/// that it doesn't tell keeps its own.
fn pick_dates(db: &Connection, dates: &PickedDates) -> Result<()> {
    let (setup, _) = known(db)?;
    let TicketStatuses {
        statuses,
        date_columns,
        ..
    } = ticket_statuses(db)?;
    let by_name = dates_at_first(&statuses, &date_columns);
    let picked: PickedDates = statuses
        .into_iter()
        .map(|status| {
            let id = status.option.id;
            let is_there = |id: &String| date_columns.iter().any(|column| column.id == *id);
            let column = match dates.get(&id) {
                Some(column) => column.clone().filter(is_there),
                None => status.date_column_id,
            };
            (id, column)
        })
        .collect();
    // The same as at first: a column that Notion adds is then still found by its name
    let is_same = picked
        .iter()
        .all(|(id, column)| column.as_ref() == by_name.get(id));
    db.prepare_cached(
        "UPDATE notion_ticket_statuses SET dates = :dates
         WHERE data_source_id = :data_source_id AND column_id = :column_id",
    )?
    .execute(named_params! {
        ":dates": (!is_same).then(|| serde_json::to_string(&picked)).transpose()?,
        ":data_source_id": setup.data_source_id.as_str(),
        ":column_id": setup.status_column.id,
    })?;
    Ok(())
}

fn arrange(db: &Connection, arrangement: Option<Arrangement>) -> Result<()> {
    let (setup, statuses) = known(db)?;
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

/// Keeps the statuses that Notion gave with the tickets of `setup`, in its order, and the date columns. When a status
/// changed, e.g. was renamed, or when a date column is new, all the tickets are to be read again: Notion doesn't tell that
/// their pages changed. To be called before noting the check.
pub(super) fn save(
    db: &Connection,
    setup: &NotionTickets,
    info: &TicketStatusesInfo,
) -> Result<()> {
    let TicketStatusesInfo {
        options: statuses,
        date_columns,
    } = info;
    if let Some(SavedStatuses {
        statuses: before,
        date_columns: dates_before,
        ..
    }) = load(db, setup)?
    {
        if before == *statuses && dates_before == *date_columns {
            return Ok(());
        }
        let is_changed =
            |status: &NotionOptionValue| before.iter().any(|it| it.id == status.id && it != status);
        let is_new = |column: &NotionName| dates_before.iter().all(|it| it.id != column.id);
        if statuses.iter().any(is_changed) || date_columns.iter().any(is_new) {
            for checks in ["chantier_ticket_checks", "sprint_ticket_checks"] {
                db.prepare_cached(&format!("UPDATE {checks} SET fully_checked_at = NULL"))?
                    .execute([])?;
            }
        }
    }
    db.prepare_cached(
        "INSERT INTO notion_ticket_statuses (data_source_id, column_id, statuses, date_columns)
         VALUES (:data_source_id, :column_id, :statuses, :date_columns)
         ON CONFLICT (data_source_id, column_id) DO UPDATE
             SET statuses = excluded.statuses, date_columns = excluded.date_columns",
    )?
    .execute(named_params! {
        ":data_source_id": setup.data_source_id.as_str(),
        ":column_id": setup.status_column.id,
        ":statuses": serde_json::to_string(statuses)?,
        ":date_columns": serde_json::to_string(date_columns)?,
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

    /// Without date columns.
    fn save(db: &Connection, setup: &NotionTickets, statuses: &[NotionOptionValue]) -> Result<()> {
        save_with_dates(db, setup, statuses, &[])
    }

    /// The date columns have their names as IDs.
    pub(in crate::commands) fn save_with_dates(
        db: &Connection,
        setup: &NotionTickets,
        statuses: &[NotionOptionValue],
        dates: &[&str],
    ) -> Result<()> {
        let column = |name: &&str| NotionName {
            id: name.to_string(),
            name: name.to_string(),
        };
        let info = TicketStatusesInfo {
            options: statuses.to_vec(),
            date_columns: dates.iter().map(column).collect(),
        };
        super::save(db, setup, &info)
    }

    pub(in crate::commands) fn option(id: &str, name: &str) -> NotionOptionValue {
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
            .map(|it| format!("{}{}", if it.is_hidden { "-" } else { "" }, it.option.id));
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
        let tables = ["chantier_ticket_checks", "sprint_ticket_checks"];
        for table in tables {
            db.execute(
                &format!(
                    "INSERT INTO {table} (page_id, checked_at, fully_checked_at) VALUES (?1, 5, 5)"
                ),
                [&page],
            )
            .unwrap();
        }
        let read_at = || {
            tables.map(|table| -> Option<i64> {
                let sql = format!("SELECT fully_checked_at FROM {table}");
                db.query_row(&sql, [], |row| row.get(0)).unwrap()
            })
        };
        save(&db, &setup(), &options(&["b", "a", "new"])).unwrap();
        assert_eq!(read_at(), [Some(5); 2]);
        save(&db, &setup(), &[option("b", "Renamed"), option("a", "a")]).unwrap();
        assert_eq!(read_at(), [None; 2]);
    }

    #[test]
    fn a_new_date_column_reads_the_tickets_again() {
        let db = with_statuses();
        db.execute(
            "INSERT INTO sprint_ticket_checks (page_id, checked_at, fully_checked_at) VALUES (?1, 5, 5)",
            ["0".repeat(32)],
        )
        .unwrap();
        let read_at = || -> Option<i64> {
            let sql = "SELECT fully_checked_at FROM sprint_ticket_checks";
            db.query_row(sql, [], |row| row.get(0)).unwrap()
        };
        let statuses = options(&["a", "b", "c"]);
        save_with_dates(&db, &setup(), &statuses, &["Date a", "Date b"]).unwrap();
        assert_eq!(read_at(), None);
        db.execute("UPDATE sprint_ticket_checks SET fully_checked_at = 6", [])
            .unwrap();
        // One that's gone changes nothing to the others
        save_with_dates(&db, &setup(), &statuses, &["Date b"]).unwrap();
        assert_eq!(read_at(), Some(6));
        assert_eq!(ticket_statuses(&db).unwrap().date_columns.len(), 1);
    }

    /// The column of the date of each status that has one, by their IDs, with a `!` for one that's missing.
    fn dates(db: &Connection) -> Vec<(String, String)> {
        let statuses = ticket_statuses(db).unwrap().statuses.into_iter();
        statuses
            .filter_map(|it| {
                let missing = it.is_date_column_missing.then(|| "!".to_string());
                Some((it.option.id, it.date_column_id.or(missing)?))
            })
            .collect()
    }

    fn pick_date(db: &Connection, status: &str, column: Option<&str>) {
        let picked = [(status.to_string(), column.map(String::from))].into();
        pick_dates(db, &picked).unwrap();
    }

    fn are_dates_picked(db: &Connection) -> bool {
        let sql = "SELECT dates IS NOT NULL FROM notion_ticket_statuses";
        db.query_row(sql, [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn the_dates_are_found_by_name_until_the_user_picks_them() {
        let (db, setup) = with_release();
        let statuses = [
            option("doing", "Doing"),
            option("dev", "DEV CHECK"),
            option("check", "PREPROD CHECK"),
            option("prod", "PROD"),
        ];
        let columns = ["Date CHECK", "Date PROD", "Due"];
        save_with_dates(&db, &setup, &statuses, &columns).unwrap();
        let pairs = |pairs: &[(&str, &str)]| -> Vec<(String, String)> {
            let pairs = pairs.iter();
            pairs.map(|(a, b)| (a.to_string(), b.to_string())).collect()
        };
        let at_first = pairs(&[("check", "Date CHECK"), ("prod", "Date PROD")]);
        assert_eq!(dates(&db), at_first);

        pick_date(&db, "prod", Some("Due"));
        assert_eq!(
            dates(&db),
            pairs(&[("check", "Date CHECK"), ("prod", "Due")])
        );
        // It isn't there anymore
        save_with_dates(&db, &setup, &statuses, &columns[..2]).unwrap();
        assert_eq!(dates(&db), pairs(&[("check", "Date CHECK"), ("prod", "!")]));
        pick_date(&db, "prod", None);
        assert_eq!(dates(&db), pairs(&[("check", "Date CHECK")]));
        assert!(are_dates_picked(&db));
        // The same as at first: found by their names again
        pick_date(&db, "prod", Some("Date PROD"));
        assert_eq!(dates(&db), at_first);
        assert!(!are_dates_picked(&db));
    }

    fn names_of(db: &Connection, meaning: Meaning) -> Vec<String> {
        let told: serde_json::Value = serde_json::from_str(&told_apart(db).unwrap()).unwrap();
        serde_json::from_value(told[meaning.column()].clone()).unwrap()
    }

    fn almost_done(db: &Connection) -> Vec<String> {
        names_of(db, Meaning::AlmostDone)
    }

    fn cancelled(db: &Connection) -> Vec<String> {
        names_of(db, Meaning::Cancelled)
    }

    fn pick_almost_done(db: &Connection, ids: &[String]) -> Result<()> {
        super::pick(db, Meaning::AlmostDone, ids)
    }

    fn pick_cancelled(db: &Connection, ids: &[String]) -> Result<()> {
        super::pick(db, Meaning::Cancelled, ids)
    }

    /// A workspace whose tickets have the statuses of a release, the last one being finished.
    pub(in crate::commands) fn with_release() -> (Connection, NotionTickets) {
        let db = two_chantiers();
        let mut setup = setup();
        setup.finished_options[0].id = "prod".into();
        save_tickets(&db, Some(&setup), 1).unwrap();
        let statuses = [
            option("doing", "Doing"),
            option("stable", "STABLE"),
            option("preprod", "Preprod "),
            option("check", "PREPROD CHECK"),
            option("ko", "PREPROD KO"),
            option("prod", "PROD"),
        ];
        save(&db, &setup, &statuses).unwrap();
        (db, setup)
    }

    #[test]
    fn some_are_almost_done_by_their_names_at_first() {
        let (db, _) = with_release();
        assert_eq!(almost_done(&db), ["STABLE", "Preprod ", "PREPROD CHECK"]);
        let finished = ticket_statuses(&db).unwrap().statuses;
        let finished: Vec<bool> = finished.iter().map(|it| it.is_finished).collect();
        assert_eq!(finished, [false, false, false, false, false, true]);
    }

    #[test]
    fn the_user_picks_those_that_are_almost_done() {
        let (db, _) = with_release();
        // Neither the finished one nor one that Notion doesn't have
        pick_almost_done(&db, &ids(&["ko", "stable", "prod", "gone"])).unwrap();
        assert_eq!(almost_done(&db), ["STABLE", "PREPROD KO"]);
        // Whatever their order
        arrange_as(&db, &["ko", "stable"], &[]);
        arrange(&db, None).unwrap();
        assert_eq!(almost_done(&db), ["STABLE", "PREPROD KO"]);
        pick_almost_done(&db, &[]).unwrap();
        assert_eq!(almost_done(&db), [""; 0]);
    }

    #[test]
    fn the_same_as_at_first_are_still_found_by_their_names() {
        let (db, setup) = with_release();
        pick_almost_done(&db, &ids(&["doing"])).unwrap();
        pick_almost_done(&db, &ids(&["check", "preprod", "stable"])).unwrap();
        let renamed = [option("doing", "Stable"), option("stable", "Doing")];
        save(&db, &setup, &renamed).unwrap();
        assert_eq!(almost_done(&db), ["Stable"]);
        // Those picked are kept when renamed
        pick_almost_done(&db, &ids(&["stable"])).unwrap();
        save(&db, &setup, &[option("stable", "Waiting")]).unwrap();
        assert_eq!(almost_done(&db), ["Waiting"]);
    }

    /// Makes the statuses `ids` of `with_release` the ones that are almost done.
    pub(in crate::commands) fn pick(db: &Connection, almost_done: &[&str]) {
        pick_almost_done(db, &ids(almost_done)).unwrap();
    }

    #[test]
    fn a_finished_status_is_not_almost_done() {
        let (db, mut setup) = with_release();
        pick_almost_done(&db, &ids(&["ko", "check"])).unwrap();
        setup.finished_options[0].id = "check".into();
        save_tickets(&db, Some(&setup), 2).unwrap();
        assert_eq!(almost_done(&db), ["PREPROD KO"]);
    }

    /// Makes the statuses `ids` of `with_release` the cancelled ones.
    pub(in crate::commands) fn cancel(db: &Connection, cancelled: &[&str]) {
        pick_cancelled(db, &ids(cancelled)).unwrap();
    }

    #[test]
    fn some_are_cancelled_by_their_names_until_the_user_picks_them() {
        let (db, setup) = with_release();
        assert_eq!(cancelled(&db), [""; 0]);
        let statuses = [
            option("doing", "Doing"),
            option("prod", "PROD"),
            option("dropped", "ANNULATION "),
        ];
        save(&db, &setup, &statuses).unwrap();
        assert_eq!(cancelled(&db), ["ANNULATION "]);
        pick_cancelled(&db, &ids(&["doing"])).unwrap();
        assert_eq!(cancelled(&db), ["Doing"]);
        pick_cancelled(&db, &[]).unwrap();
        assert_eq!(cancelled(&db), [""; 0]);
        // The same as at first: found by its name again
        pick_cancelled(&db, &ids(&["dropped"])).unwrap();
        let renamed = [option("doing", "Annulé"), option("dropped", "Dropped")];
        save(&db, &setup, &renamed).unwrap();
        assert_eq!(cancelled(&db), ["Annulé"]);
    }

    #[test]
    fn a_cancelled_status_can_be_finished_and_is_never_almost_done() {
        let (db, _) = with_release();
        pick_cancelled(&db, &ids(&["prod", "stable"])).unwrap();
        assert_eq!(cancelled(&db), ["STABLE", "PROD"]);
        assert_eq!(almost_done(&db), ["Preprod ", "PREPROD CHECK"]);
    }
}
