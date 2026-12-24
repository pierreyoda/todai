//! The Notion database that the chantiers of a workspace come from, as picked by the user or a teammate, and what todai
//! suggests to pick.

use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;

use super::{
    chantiers::is_same_source,
    rules::{DoneOption, NotionDoneRule},
    snapshot::{
        ColumnKind, DataColumnKind, DataSourceInfo, NotionOptionValue, SchemaColumn, StatusGroup,
    },
};
use crate::{
    database::models::DbTimestamp,
    errors::Result,
    team::files::{DataSourceId, NotionDatabase, NotionName, NotionSprints, NotionTickets},
};

/// The Notion database of the workspace database `db`, if it has one.
pub fn load(db: &Connection) -> Result<Option<NotionDatabase>> {
    let setup: Option<Option<String>> = db
        .prepare_cached("SELECT setup FROM notion_database")?
        .query_row([], |row| row.get(0))
        .optional()?;
    let database = setup.flatten().map(|setup| serde_json::from_str(&setup));
    Ok(database.transpose()?)
}

/// The Notion database of the tickets of the chantiers of `db`, if it has one.
pub fn load_tickets(db: &Connection) -> Result<Option<NotionTickets>> {
    let setup: Option<Option<String>> = db
        .prepare_cached("SELECT tickets FROM notion_database WHERE setup IS NOT NULL")?
        .query_row([], |row| row.get(0))
        .optional()?;
    let tickets = setup.flatten().map(|setup| serde_json::from_str(&setup));
    Ok(tickets.transpose()?)
}

/// Sets the Notion database of the tickets of `db` at `now`, or none, if it has one for its chantiers: a change to share
/// with the team.
pub fn save_tickets(
    db: &Connection,
    tickets: Option<&NotionTickets>,
    now: DbTimestamp,
) -> Result<()> {
    let tickets = tickets.map(serde_json::to_string).transpose()?;
    db.prepare_cached(
        "UPDATE notion_database SET tickets = :tickets, updated_at = :now, updated_by = NULL
         WHERE tickets IS NOT :tickets",
    )?
    .execute(named_params! { ":tickets": tickets, ":now": now })?;
    Ok(())
}

/// The Notion database of the sprints of `db`, if it has one.
pub fn load_sprints(db: &Connection) -> Result<Option<NotionSprints>> {
    let setup: Option<Option<String>> = db
        .prepare_cached("SELECT sprints FROM notion_database WHERE setup IS NOT NULL")?
        .query_row([], |row| row.get(0))
        .optional()?;
    let sprints = setup.flatten().map(|setup| serde_json::from_str(&setup));
    Ok(sprints.transpose()?)
}

/// Sets the Notion database of the sprints of `db` at `now`, or none, as `save_tickets`.
pub fn save_sprints(
    db: &Connection,
    sprints: Option<&NotionSprints>,
    now: DbTimestamp,
) -> Result<()> {
    let sprints = sprints.map(serde_json::to_string).transpose()?;
    db.prepare_cached(
        "UPDATE notion_database SET sprints = :sprints, updated_at = :now, updated_by = NULL
         WHERE sprints IS NOT :sprints",
    )?
    .execute(named_params! { ":sprints": sprints, ":now": now })?;
    Ok(())
}

/// Sets the Notion database of `db` at `now`, or none: a change to share with the team.
pub fn save(db: &Connection, database: Option<&NotionDatabase>, now: DbTimestamp) -> Result<()> {
    let setup = database.map(serde_json::to_string).transpose()?;
    db.prepare_cached(
        "INSERT INTO notion_database (id, setup, created_at, updated_at)
         VALUES (1, :setup, :now, :now)
         ON CONFLICT (id) DO UPDATE
             SET setup = excluded.setup, updated_at = :now, updated_by = NULL",
    )?
    .execute(named_params! { ":setup": setup, ":now": now })?;
    Ok(())
}

/// When the pages of the databases of the chantiers and of their tickets are done, for the tickets linked to them: as
/// for those that come from there.
pub(super) fn done_rules(db: &Connection) -> Result<Vec<NotionDoneRule>> {
    let chantiers = load(db)?.map(|it| {
        done_rule(
            &it.data_source_id,
            it.title,
            it.status_column,
            it.finished_options,
        )
    });
    let tickets = load_tickets(db)?.map(|it| {
        done_rule(
            &it.data_source_id,
            it.title,
            it.status_column,
            it.finished_options,
        )
    });
    Ok(chantiers.into_iter().chain(tickets).collect())
}

fn done_rule(
    data_source_id: &DataSourceId,
    title: String,
    status_column: NotionName,
    finished_options: Vec<NotionName>,
) -> NotionDoneRule {
    let option = |NotionName { id, name }| DoneOption { id, name };
    NotionDoneRule {
        data_source_id: data_source_id.as_str().into(),
        database_title: title,
        property_id: status_column.id,
        property_name: status_column.name,
        // Or a select: see `rules::apply`
        property_kind: ColumnKind::Status,
        done_options: finished_options.into_iter().map(option).collect(),
        updated_at: None,
        of_chantiers: true,
    }
}

/// The columns of a database that can tell what of a chantier, and those to suggest.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct DatabaseColumns {
    pub title: String,
    pub status: Vec<StatusColumn>,
    #[serde(rename = "type")]
    pub kind: Vec<NotionName>,
    pub lead: Vec<NotionName>,
    pub due: Vec<NotionName>,
    pub ticket_count: Vec<NotionName>,
    pub suggested: SuggestedColumns,
}

#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct StatusColumn {
    pub id: String,
    pub name: String,
    /// In the order of Notion.
    pub options: Vec<NotionOptionValue>,
    /// The IDs of those to suggest as finished.
    pub suggested_finished: Vec<String>,
}

/// The IDs of the columns to suggest, for those that have one.
#[derive(Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedColumns {
    pub status: Option<String>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub lead: Option<String>,
    pub due: Option<String>,
    pub ticket_count: Option<String>,
}

// The words that the names of columns have, the best first: in English and in French.
const STATUS_WORDS: &[&str] = &[
    "status", "statut", "state", "état", "etat", "stage", "étape", "etape",
];
const TYPE_WORDS: &[&str] = &["type", "kind", "category", "catégorie", "categorie"];
const LEAD_WORDS: &[&str] = &["lead", "owner", "responsable", "pilote", "assignee"];
const DUE_WORDS: &[&str] = &[
    "due",
    "deadline",
    "échéance",
    "echeance",
    "end",
    "fin",
    "livraison",
];
const TICKET_WORDS: &[&str] = &["tickets", "ticket"];
const PEOPLE_WORDS: &[&str] = &[
    "assignee",
    "assignees",
    "assigned",
    "assignation",
    "assigné",
    "assignés",
    "owner",
    "responsable",
];
const WEIGHT_WORDS: &[&str] = &[
    "points",
    "point",
    "weight",
    "poids",
    "estimate",
    "estimation",
    "effort",
];
const PULL_REQUEST_WORDS: &[&str] = &["pull", "pulls", "pr", "prs", "github"];
const SPRINT_WORDS: &[&str] = &["sprints", "sprint"];
const START_WORDS: &[&str] = &["start", "starts", "début", "debut", "begin", "from"];
const END_WORDS: &[&str] = &["end", "ends", "fin", "finish", "until"];
const COUNT_WORDS: &[&str] = &["number", "count", "nombre", "nb", "total"];

fn has_word(name: &str, word: &str) -> bool {
    let name = name.to_lowercase();
    name.split(|c: char| !c.is_alphanumeric())
        .any(|part| part == word)
}

pub(super) fn is_named(name: &str, words: &[&str]) -> bool {
    words.iter().any(|word| has_word(name, word))
}

/// The first of `columns` whose name has the best of `words`.
fn named<'a>(columns: &'a [NotionName], words: &[&str]) -> Option<&'a NotionName> {
    let mut words = words.iter();
    words.find_map(|word| columns.iter().find(|column| has_word(&column.name, word)))
}

/// What can be picked of the database that has `schema`. It suggests what `current` has, if it's the setup of this
/// database, else what the names of the columns tell, with the values of `rule` (when its pages are done), if any.
pub fn columns(
    schema: DataSourceInfo,
    current: Option<&NotionDatabase>,
    rule: Option<&NotionDoneRule>,
) -> DatabaseColumns {
    let of_kinds = |kinds: &[ColumnKind]| -> Vec<&SchemaColumn> {
        let columns = schema.columns.iter();
        columns
            .filter(|column| kinds.contains(&column.kind))
            .collect()
    };
    let of_kind = |kind: &DataColumnKind| -> Vec<NotionName> {
        let columns = schema.data_columns.iter();
        columns
            .filter(|column| column.kind == *kind)
            .map(|column| NotionName {
                id: column.property_id.clone(),
                name: column.name.clone(),
            })
            .collect()
    };
    let name = |column: &&SchemaColumn| NotionName {
        id: column.property_id.clone(),
        name: column.name.clone(),
    };

    let statuses = of_kinds(&[ColumnKind::Status, ColumnKind::Select]);
    let status_names: Vec<NotionName> = statuses.iter().map(name).collect();
    let kind: Vec<NotionName> = of_kinds(&[ColumnKind::Select, ColumnKind::MultiSelect])
        .iter()
        .map(name)
        .collect();
    let lead = of_kind(&DataColumnKind::People);
    let due = of_kind(&DataColumnKind::Date);
    let ticket_count = of_kind(&DataColumnKind::Number);

    let suggested = if let Some(current) = current {
        // Those that are still there
        let still = |column: Option<&NotionName>| {
            let id = &column?.id;
            schema.has_column(id).then(|| id.clone())
        };
        SuggestedColumns {
            status: still(Some(&current.status_column)),
            kind: still(current.type_column.as_ref()),
            lead: still(current.lead_column.as_ref()),
            due: still(current.due_column.as_ref()),
            ticket_count: still(current.ticket_count_column.as_ref()),
        }
    } else {
        let id = |column: Option<&NotionName>| column.map(|column| column.id.clone());
        let of_rule = rule
            .map(|rule| &rule.property_id)
            .filter(|id| status_names.iter().any(|column| column.id == **id));
        let of_status_kind = statuses
            .iter()
            .find(|column| column.kind == ColumnKind::Status)
            .map(|column| column.property_id.clone());
        let counts: Vec<NotionName> = ticket_count
            .iter()
            .filter(|column| is_named(&column.name, COUNT_WORDS))
            .cloned()
            .collect();
        SuggestedColumns {
            status: of_rule
                .cloned()
                .or_else(|| id(named(&status_names, STATUS_WORDS)))
                .or(of_status_kind),
            kind: id(named(&kind, TYPE_WORDS)),
            lead: id(named(&lead, LEAD_WORDS)),
            due: id(named(&due, DUE_WORDS)),
            ticket_count: id(
                named(&counts, TICKET_WORDS).or_else(|| named(&ticket_count, TICKET_WORDS))
            ),
        }
    };

    let current = current.map(|it| (&it.status_column, &*it.finished_options));
    DatabaseColumns {
        status: status_columns(&schema, &statuses, current, rule),
        kind,
        lead,
        due,
        ticket_count,
        suggested,
        title: schema.title,
    }
}

/// The columns `statuses` of `schema`, with the values to suggest as finished: those of the `current` column, or of
/// `rule`, else the Complete group.
fn status_columns(
    schema: &DataSourceInfo,
    statuses: &[&SchemaColumn],
    current: Option<(&NotionName, &[NotionName])>,
    rule: Option<&NotionDoneRule>,
) -> Vec<StatusColumn> {
    statuses
        .iter()
        .map(|column| {
            let finished: Vec<&String> = match (current, rule) {
                (Some((picked, finished)), _) if picked.id == column.property_id => {
                    finished.iter().map(|o| &o.id).collect()
                }
                (_, Some(rule)) if rule.property_id == column.property_id => {
                    rule.done_options.iter().map(|o| &o.id).collect()
                }
                _ if column.kind == ColumnKind::Status => {
                    let groups = schema.status_groups.iter();
                    groups
                        .filter(|(group, _)| *group == StatusGroup::Complete)
                        .flat_map(|(_, ids)| ids)
                        .collect()
                }
                _ => Vec::new(),
            };
            let is_finished = |option: &&NotionOptionValue| finished.contains(&&option.id);
            StatusColumn {
                id: column.property_id.clone(),
                name: column.name.clone(),
                suggested_finished: column
                    .options
                    .iter()
                    .filter(is_finished)
                    .map(|option| option.id.clone())
                    .collect(),
                options: column.options.clone(),
            }
        })
        .collect()
}

/// A database that a relation is to: that of the chantiers to their tickets, for example.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RelatedDatabase {
    pub data_source_id: DataSourceId,
    /// The name of the relation.
    pub name: String,
    /// The ID of the column of this database that is the other side of the relation, if it has one.
    #[serde(skip)]
    pub back: Option<String>,
}

/// The relations of `schema` to other databases than those of `known`, in its order.
fn related_databases(schema: &DataSourceInfo, known: &[&DataSourceId]) -> Vec<RelatedDatabase> {
    let relations = schema.data_columns.iter();
    relations
        .filter_map(|column| match &column.kind {
            DataColumnKind::Relation {
                data_source_id,
                back,
                ..
            } => Some(RelatedDatabase {
                data_source_id: data_source_id.clone().try_into().ok()?,
                name: column.name.clone(),
                back: back.clone(),
            }),
            _ => None,
        })
        .filter(|found| !known.contains(&&found.data_source_id))
        .collect()
}

/// Keeps the first relation to each database.
fn keep_first(databases: &mut Vec<RelatedDatabase>) {
    let mut seen = Vec::new();
    databases.retain(|it| {
        let is_new = !seen.contains(&it.data_source_id);
        seen.push(it.data_source_id.clone());
        is_new
    });
}

/// The databases that the chantiers of `database`, with this `schema`, have a relation to, the best one first: with
/// another side, then with the name of tickets.
pub fn ticket_databases(
    schema: &DataSourceInfo,
    database: &NotionDatabase,
) -> Vec<RelatedDatabase> {
    let mut found = related_databases(schema, &[&database.data_source_id]);
    found.sort_by_key(|it| (it.back.is_none(), !is_named(&it.name, TICKET_WORDS)));
    keep_first(&mut found);
    found
}

/// The databases that can be the one of the sprints: those that the chantiers or their tickets have a relation to, as
/// these `schemas` tell, except `known` ones. Those with the name of sprints come first.
pub fn sprint_databases(
    schemas: &[&DataSourceInfo],
    known: &[&DataSourceId],
) -> Vec<RelatedDatabase> {
    let schemas = schemas.iter();
    let mut found: Vec<RelatedDatabase> = schemas
        .flat_map(|schema| related_databases(schema, known))
        .collect();
    found.sort_by_key(|it| !is_of_sprints(&it.name));
    keep_first(&mut found);
    found
}

/// Whether a relation named `name` is to tickets.
pub fn is_of_tickets(name: &str) -> bool {
    is_named(name, TICKET_WORDS)
}

/// Whether a relation or a database named `name` is the one of sprints.
pub fn is_of_sprints(name: &str) -> bool {
    is_named(name, SPRINT_WORDS)
}

/// The columns of the database of the sprints that can tell when they are, and those to suggest.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SprintColumns {
    pub title: String,
    pub dates: Vec<NotionName>,
    /// `None` without any date.
    pub suggested: Option<SuggestedSprintColumns>,
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedSprintColumns {
    pub start: NotionName,
    /// `None` if the start column has both days.
    pub end: Option<NotionName>,
}

/// What can be picked of the database that has `schema`, for the sprints. As `columns`, it suggests what `current` has,
/// if it's the setup of this database.
pub fn sprint_columns(schema: DataSourceInfo, current: Option<&NotionSprints>) -> SprintColumns {
    let columns = schema.data_columns.iter();
    let dates: Vec<NotionName> = columns
        .filter(|column| column.kind == DataColumnKind::Date)
        .map(|column| NotionName {
            id: column.property_id.clone(),
            name: column.name.clone(),
        })
        .collect();
    let still = |column: &NotionName| dates.iter().find(|it| it.id == column.id);
    let of_current = current.and_then(|current| {
        Some(SuggestedSprintColumns {
            start: still(&current.start_column)?.clone(),
            end: match &current.end_column {
                Some(end) => Some(still(end)?.clone()),
                None => None,
            },
        })
    });
    let suggested = of_current.or_else(|| {
        let end = named(&dates, END_WORDS);
        let mut others = dates.iter().filter(|column| Some(*column) != end);
        let start = named(&dates, START_WORDS).filter(|column| Some(*column) != end);
        let start = start.or_else(|| others.next()).or(end)?;
        Some(SuggestedSprintColumns {
            start: start.clone(),
            end: end.filter(|end| *end != start).cloned(),
        })
    });
    SprintColumns {
        title: schema.title,
        dates,
        suggested,
    }
}

/// The columns of the database of the tickets that can tell what of a ticket, and those to suggest.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct TicketColumns {
    pub title: String,
    /// The relations to the chantiers.
    pub chantier: Vec<NotionName>,
    pub status: Vec<StatusColumn>,
    pub people: Vec<NotionName>,
    pub weight: Vec<NotionName>,
    /// The relations that can be read from their other side.
    pub pull_requests: Vec<NotionName>,
    pub suggested: SuggestedTicketColumns,
}

impl TicketColumns {
    /// The setup of the database `source` once the user confirms all the suggestions, if there are enough of them.
    #[cfg(test)]
    pub fn confirmed(&self, source: &DataSourceId) -> Option<NotionTickets> {
        let picked = |columns: &[NotionName], id: &Option<String>| {
            let columns = columns.iter();
            columns
                .clone()
                .find(|it| Some(&it.id) == id.as_ref())
                .cloned()
        };
        let suggested = &self.suggested;
        let mut statuses = self.status.iter();
        let status = statuses.find(|it| Some(&it.id) == suggested.status.as_ref())?;
        let finished = status.options.iter();
        let finished = finished.filter(|it| status.suggested_finished.contains(&it.id));
        Some(NotionTickets {
            data_source_id: source.clone(),
            title: self.title.clone(),
            chantier_column: picked(&self.chantier, &suggested.chantier)?,
            status_column: NotionName {
                id: status.id.clone(),
                name: status.name.clone(),
            },
            people_column: picked(&self.people, &suggested.people),
            weight_column: picked(&self.weight, &suggested.weight),
            pull_request_column: picked(&self.pull_requests, &suggested.pull_requests),
            finished_options: finished
                .map(|it| NotionName {
                    id: it.id.clone(),
                    name: it.name.clone(),
                })
                .collect(),
        })
    }
}

/// The IDs of the columns to suggest, for those that have one.
#[derive(Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SuggestedTicketColumns {
    pub chantier: Option<String>,
    pub status: Option<String>,
    pub people: Option<String>,
    pub weight: Option<String>,
    pub pull_requests: Option<String>,
}

/// What can be picked of the database `found` that has `schema`, for the tickets of the chantiers of `chantiers`. As
/// `columns`, it suggests what `current` has, if it's the setup of this database.
pub fn ticket_columns(
    schema: DataSourceInfo,
    found: &RelatedDatabase,
    chantiers: &NotionDatabase,
    current: Option<&NotionTickets>,
    rule: Option<&NotionDoneRule>,
) -> TicketColumns {
    let data_columns = |is_kept: &dyn Fn(&DataColumnKind) -> bool| -> Vec<NotionName> {
        let columns = schema.data_columns.iter();
        columns
            .filter(|column| is_kept(&column.kind))
            .map(|column| NotionName {
                id: column.property_id.clone(),
                name: column.name.clone(),
            })
            .collect()
    };
    let is_to_chantiers = |source: &str| is_same_source(source, chantiers.data_source_id.as_str());
    let chantier = data_columns(&|kind| {
        matches!(kind, DataColumnKind::Relation { data_source_id, .. }
            if is_to_chantiers(data_source_id))
    });
    let pull_requests = data_columns(&|kind| {
        matches!(kind, DataColumnKind::Relation { data_source_id, back: Some(_), .. }
            if !is_to_chantiers(data_source_id)
                && !is_same_source(data_source_id, found.data_source_id.as_str()))
    });
    let people = data_columns(&|kind| *kind == DataColumnKind::People);
    let mut weight = data_columns(&|kind| *kind == DataColumnKind::Number);
    let of_kinds = |kinds: &[ColumnKind]| -> Vec<&SchemaColumn> {
        let columns = schema.columns.iter();
        columns
            .filter(|column| kinds.contains(&column.kind))
            .collect()
    };
    weight.extend(of_kinds(&[ColumnKind::Select]).iter().map(|it| NotionName {
        id: it.property_id.clone(),
        name: it.name.clone(),
    }));
    let statuses = of_kinds(&[ColumnKind::Status, ColumnKind::Select]);

    let suggested = if let Some(current) = current {
        let still = |column: Option<&NotionName>| {
            let id = &column?.id;
            schema.has_column(id).then(|| id.clone())
        };
        SuggestedTicketColumns {
            chantier: still(Some(&current.chantier_column)),
            status: still(Some(&current.status_column)),
            people: still(current.people_column.as_ref()),
            weight: still(current.weight_column.as_ref()),
            pull_requests: still(current.pull_request_column.as_ref()),
        }
    } else {
        let id = |column: Option<&NotionName>| column.map(|column| column.id.clone());
        let of_rule = rule
            .map(|rule| &rule.property_id)
            .filter(|id| statuses.iter().any(|column| column.property_id == **id));
        let first_status = statuses
            .iter()
            .find(|column| column.kind == ColumnKind::Status)
            .map(|column| column.property_id.clone());
        let back = found.back.as_ref();
        SuggestedTicketColumns {
            // Without another side, only if there's no other choice
            chantier: back
                .filter(|id| chantier.iter().any(|column| column.id == **id))
                .cloned()
                .or_else(|| id(chantier.first().filter(|_| chantier.len() == 1))),
            status: of_rule.cloned().or(first_status),
            people: id(named(&people, PEOPLE_WORDS).or(people.first())),
            weight: id(named(&weight, WEIGHT_WORDS)),
            pull_requests: id(named(&pull_requests, PULL_REQUEST_WORDS)),
        }
    };
    let current = current.map(|it| (&it.status_column, &*it.finished_options));
    TicketColumns {
        status: status_columns(&schema, &statuses, current, rule),
        chantier,
        people,
        weight,
        pull_requests,
        suggested,
        title: schema.title,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};

    use super::*;
    use crate::{
        database::{open_test_database, WORKSPACE},
        notion::{
            chantiers::tests::{database, schema_json},
            snapshot::{parse_data_source, tests::tickets_schema_json},
        },
    };

    fn info(schema: Value) -> DataSourceInfo {
        parse_data_source(schema).unwrap()
    }

    fn rule(property_id: &str, option: &str) -> NotionDoneRule {
        serde_json::from_value(json!({
            "dataSourceId": "ds", "databaseTitle": "", "propertyId": property_id, "propertyName": "",
            "propertyKind": "select", "doneOptions": [{ "id": option, "name": "" }],
        }))
        .unwrap()
    }

    #[test]
    fn a_workspace_has_one_database_at_most() {
        let db = open_test_database(&WORKSPACE);
        assert_eq!(load(&db).unwrap(), None);
        save(&db, Some(&database()), 1).unwrap();
        let mut renamed = database();
        renamed.title = "Projects".into();
        save(&db, Some(&renamed), 2).unwrap();
        assert_eq!(load(&db).unwrap(), Some(renamed));
        // Kept, for teammates to know
        save(&db, None, 3).unwrap();
        assert_eq!(load(&db).unwrap(), None);
        let times: (i64, i64) = db
            .query_row(
                "SELECT created_at, updated_at FROM notion_database",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert_eq!(times, (1, 3));
    }

    #[test]
    fn columns_are_suggested_by_their_kind_and_name() {
        let found = columns(info(schema_json()), None, None);
        let id = |id: &str| Some(id.to_string());
        assert_eq!(
            found.suggested,
            SuggestedColumns {
                status: id("aB%3Fz"),
                kind: id("ty"),
                lead: id("le"),
                due: id("du"),
                ticket_count: id("co"),
            }
        );
        // A select doesn't tell which ones are finished
        assert_eq!(found.status.len(), 1);
        assert!(found.status[0].suggested_finished.is_empty());
        let names: Vec<&str> = found.status[0].options.iter().map(|o| &*o.name).collect();
        assert_eq!(names, ["Planned", "Doing", "Delivered"]);
    }

    #[test]
    fn the_database_of_the_tickets_is_found_from_the_relations_of_the_chantiers() {
        use crate::notion::tickets::tests::{PULLS, TICKETS};
        let relation = |to: &str, back: Option<&str>| {
            json!({ "id": to, "type": "relation", "relation": {
                "data_source_id": to,
                "dual_property": back.map(|back| json!({ "synced_property_id": back })),
            }})
        };
        let schema = info(json!({ "properties": {
            "Clients": relation(PULLS, Some("c")),
            "Follow-up tickets": relation(TICKETS, None),
            "Parent": relation(database().data_source_id.as_str(), Some("p")),
            "Tickets": relation(TICKETS, Some("t")),
        }}));
        let found = ticket_databases(&schema, &database());
        let found: Vec<_> = found
            .iter()
            .map(|it| (it.data_source_id.as_str(), &*it.name, it.back.as_deref()))
            .collect();
        assert_eq!(
            found,
            [
                (TICKETS, "Tickets", Some("t")),
                (PULLS, "Clients", Some("c"))
            ]
        );
    }

    #[test]
    fn the_columns_of_the_tickets_are_suggested() {
        use crate::notion::tickets::tests as tickets;
        let mut chantiers = database();
        chantiers.data_source_id = tickets::CHANTIERS.to_string().try_into().unwrap();
        let found = |back: Option<&str>| RelatedDatabase {
            data_source_id: tickets::TICKETS.to_string().try_into().unwrap(),
            name: "Tickets".into(),
            back: back.map(String::from),
        };
        let of = |back, current: Option<&NotionTickets>, rule: Option<&NotionDoneRule>| {
            ticket_columns(tickets::schema(), &found(back), &chantiers, current, rule)
        };
        let id = |id: &str| Some(id.to_string());
        let columns = of(Some("rL%3Dt"), None, None);
        assert_eq!(
            columns.suggested,
            SuggestedTicketColumns {
                chantier: id("rL%3Dt"),
                status: id("sT"),
                people: id("pE"),
                weight: id("wG"),
                pull_requests: id("pR%40q"),
            }
        );
        assert_eq!(
            columns.status[0].suggested_finished,
            ["released", "dropped"]
        );
        let names = |columns: &[NotionName]| -> Vec<String> {
            columns.iter().map(|column| column.name.clone()).collect()
        };
        assert_eq!(names(&columns.chantier), ["Chantiers", "Partners"]);
        assert_eq!(names(&columns.pull_requests), ["Pull Requests"]);
        // Two relations to the chantiers, and nothing to tell which one
        assert_eq!(of(None, None, None).suggested.chantier, None);

        let done = rule("sT", "released");
        let columns = of(Some("rL%3Dt"), None, Some(&done));
        assert_eq!(columns.status[0].suggested_finished, ["released"]);
        let mut current = tickets::setup();
        current.weight_column = None;
        let columns = of(Some("rL%3Dt"), Some(&current), None);
        assert_eq!(columns.suggested.weight, None);
        assert_eq!(columns.status[0].suggested_finished, ["released"]);
    }

    #[test]
    fn columns_are_found_in_french_and_the_count_among_other_numbers() {
        let found = columns(
            info(json!({ "properties": {
                "Avancement": { "id": "a", "type": "select", "select": { "options": [] } },
                "Statut du chantier": { "id": "b", "type": "select", "select": { "options": [] } },
                "Statuette": { "id": "c", "type": "select", "select": { "options": [] } },
                "Date de fin": { "id": "d", "type": "date", "date": {} },
                "Définition": { "id": "e", "type": "date", "date": {} },
                "Responsable Tech": { "id": "f", "type": "people", "people": {} },
                "Demandeur": { "id": "g", "type": "people", "people": {} },
                "Avance des tickets": { "id": "h", "type": "rollup", "rollup": { "function": "sum" } },
                "Nb tickets": { "id": "i", "type": "rollup", "rollup": { "function": "count" } },
            }})),
            None,
            None,
        )
        .suggested;
        assert_eq!(found.status.as_deref(), Some("b"));
        assert_eq!(found.kind, None);
        assert_eq!(found.due.as_deref(), Some("d"));
        assert_eq!(found.lead.as_deref(), Some("f"));
        assert_eq!(found.ticket_count.as_deref(), Some("i"));
    }

    #[test]
    fn a_status_column_suggests_its_complete_group() {
        let found = columns(info(tickets_schema_json()), None, None);
        let status = found.status.iter().find(|c| c.name == "Status").unwrap();
        assert_eq!(found.suggested.status.as_ref(), Some(&status.id));
        let finished = |id: &String| status.options.iter().find(|o| o.id == *id).unwrap();
        let names: Vec<&str> = status
            .suggested_finished
            .iter()
            .map(|id| &*finished(id).name)
            .collect();
        assert_eq!(names, ["Done"]);
    }

    #[test]
    fn the_rule_of_the_database_gives_the_finished_statuses() {
        let found = columns(
            info(tickets_schema_json()),
            None,
            Some(&rule("st", "opt-qa")),
        );
        assert_eq!(found.suggested.status.as_deref(), Some("st"));
        let stage = found.status.iter().find(|c| c.id == "st").unwrap();
        assert_eq!(stage.suggested_finished, ["opt-qa"]);
    }

    #[test]
    fn the_current_setup_is_suggested_without_what_is_gone() {
        let mut schema = schema_json();
        schema["properties"].as_object_mut().unwrap().remove("Lead");
        let mut current = database();
        current.type_column = None;
        let found = columns(info(schema), Some(&current), Some(&rule("aB%3Fz", "w1")));
        assert_eq!(found.suggested.status.as_deref(), Some("aB%3Fz"));
        // Though its name tells: the user picked none
        assert_eq!((found.suggested.kind, found.suggested.lead), (None, None));
        assert_eq!(found.status[0].suggested_finished, ["f0c1"]);
    }

    #[test]
    fn the_database_of_the_sprints_is_found_through_relations() {
        use crate::notion::{sprints::tests::SPRINTS, tickets::tests as tickets};
        let relation = |id: &str, to: &str| json!({ "id": id, "type": "relation", "relation": { "data_source_id": to } });
        let chantiers_id: DataSourceId = tickets::CHANTIERS.to_string().try_into().unwrap();
        let tickets_id: DataSourceId = tickets::TICKETS.to_string().try_into().unwrap();
        let known = [&chantiers_id, &tickets_id];
        let mut json = schema_json();
        json["properties"]["Customers"] = relation("cU", tickets::PULLS);
        json["properties"]["Work"] = relation("wO", tickets::TICKETS);
        let names = |schemas: &[&DataSourceInfo]| -> Vec<String> {
            let found = sprint_databases(schemas, &known).into_iter();
            found.map(|it| it.name).collect()
        };
        assert_eq!(names(&[&info(json.clone())]), ["Customers"]);

        // Only the tickets have a relation to them.
        let mut of_tickets = tickets::schema_json();
        of_tickets["properties"]["Sprint(s)"] = relation("sP", SPRINTS);
        let of_tickets = info(of_tickets);
        assert_eq!(
            names(&[&info(json.clone()), &of_tickets]),
            ["Sprint(s)", "Customers"]
        );
        // Both do: once
        json["properties"]["Sprints"] = relation("sQ", SPRINTS);
        assert_eq!(names(&[&info(json), &of_tickets]), ["Sprints", "Customers"]);
        assert!(is_of_sprints("🏃 Sprints 2026") && !is_of_sprints("Sprinters"));
    }

    #[test]
    fn suggests_the_date_columns_of_sprints_by_their_names() {
        let of = |names: &[&str], current: Option<&NotionSprints>| {
            let columns = names.iter().map(|name| {
                let id = name.to_lowercase();
                (
                    name.to_string(),
                    json!({ "id": id, "type": "date", "date": {} }),
                )
            });
            let mut json = json!({ "title": [{ "plain_text": "Sprints" }] });
            json["properties"] = columns.collect::<serde_json::Map<_, _>>().into();
            json["properties"]["Name"] = json!({ "id": "title", "type": "title", "title": {} });
            let suggested = sprint_columns(info(json), current).suggested?;
            Some((suggested.start.name, suggested.end.map(|end| end.name)))
        };
        let pair = |start: &str, end: Option<&str>| Some((start.into(), end.map(String::from)));
        assert_eq!(of(&["End", "Start"], None), pair("Start", Some("End")));
        assert_eq!(
            of(&["Date de fin", "Date début", "Review"], None),
            pair("Date début", Some("Date de fin"))
        );
        assert_eq!(of(&["Dates"], None), pair("Dates", None));
        assert_eq!(of(&["End", "Kickoff"], None), pair("Kickoff", Some("End")));
        assert_eq!(of(&["End"], None), pair("End", None));
        assert_eq!(of(&["Dates", "Review"], None), pair("Dates", None));
        assert_eq!(of(&[], None), None);

        // What is in use, unless a column is gone
        let name = |name: &str| NotionName {
            id: name.to_lowercase(),
            name: name.into(),
        };
        let mut current = crate::notion::sprints::tests::setup();
        current.start_column = name("Review");
        current.end_column = None;
        let all = ["End", "Review", "Start"];
        assert_eq!(of(&all, Some(&current)), pair("Review", None));
        current.end_column = Some(name("Demo"));
        assert_eq!(of(&all, Some(&current)), pair("Start", Some("End")));
    }

    #[test]
    fn the_database_of_the_sprints_needs_the_one_of_the_chantiers() {
        let db = open_test_database(&WORKSPACE);
        let sprints = crate::notion::sprints::tests::setup();
        save_sprints(&db, Some(&sprints), 1).unwrap();
        assert_eq!(load_sprints(&db).unwrap(), None);
        save(&db, Some(&database()), 1).unwrap();
        save_sprints(&db, Some(&sprints), 2).unwrap();
        assert_eq!(load_sprints(&db).unwrap(), Some(sprints));
        save_sprints(&db, None, 3).unwrap();
        assert_eq!(load_sprints(&db).unwrap(), None);
    }
}
