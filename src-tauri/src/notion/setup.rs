//! The Notion database that the chantiers of a workspace come from, as picked by the user or a teammate, and what todai
//! suggests to pick.

use rusqlite::{named_params, Connection, OptionalExtension};
use serde::Serialize;

use super::{
    rules::{DoneOption, NotionDoneRule},
    snapshot::{
        ColumnKind, DataColumnKind, DataSourceInfo, NotionOptionValue, SchemaColumn, StatusGroup,
    },
};
use crate::{
    database::models::DbTimestamp,
    errors::Result,
    team::files::{NotionDatabase, NotionName},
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

/// When the pages of `database` are done, for the tickets linked to them: as for its chantiers.
pub(super) fn done_rule(database: NotionDatabase) -> NotionDoneRule {
    let option = |NotionName { id, name }| DoneOption { id, name };
    NotionDoneRule {
        data_source_id: database.data_source_id.as_str().into(),
        database_title: database.title,
        property_id: database.status_column.id,
        property_name: database.status_column.name,
        // Or a select: see `rules::apply`
        property_kind: ColumnKind::Status,
        done_options: database.finished_options.into_iter().map(option).collect(),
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
const COUNT_WORDS: &[&str] = &["number", "count", "nombre", "nb", "total"];

fn has_word(name: &str, word: &str) -> bool {
    let name = name.to_lowercase();
    name.split(|c: char| !c.is_alphanumeric())
        .any(|part| part == word)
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
            .filter(|column| COUNT_WORDS.iter().any(|word| has_word(&column.name, word)))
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

    let status = statuses
        .iter()
        .map(|column| {
            let finished: Vec<&String> = match (current, rule) {
                (Some(current), _) if current.status_column.id == column.property_id => {
                    current.finished_options.iter().map(|o| &o.id).collect()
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
        .collect();
    DatabaseColumns {
        status,
        kind,
        lead,
        due,
        ticket_count,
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
}
