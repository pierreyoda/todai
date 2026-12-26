//! What a chantier's page tells in Notion: read from the columns that the user picked (see `NotionDatabase`), by their
//! ID, so that renaming one changes nothing. No network, no database.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use super::snapshot::{plain_text, DataSourceInfo, NotionOptionValue, RawRichText};
use crate::{
    errors::Result,
    models::core::Day,
    team::files::{DataSourceId, NotionDatabase, NotionName, PageId},
};

/// How many results Notion gives at once, at most.
pub(super) const GROUP_SIZE: usize = 100;

/// The title column of every database has this ID.
pub(super) const TITLE: &str = "title";

/// The page of a chantier, as Notion last told about it.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChantierPage {
    pub page_id: PageId,
    /// Empty for an untitled page.
    pub title: String,
    pub status: Option<NotionOptionValue>,
    /// Several if it's a multi-select: the first one gives its color to the chantier.
    pub types: Vec<NotionOptionValue>,
    pub leads: Vec<NotionPerson>,
    /// The end of its dates, if it has both.
    pub due_day: Option<Day>,
    /// How many tickets it has in Notion.
    pub ticket_count: Option<u32>,
    pub created_at: Timestamp,
    /// To the minute, as Notion rounds it.
    pub last_edited_at: Timestamp,
}

/// Someone, or a group of people.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct NotionPerson {
    pub id: String,
    /// `None` if the token can't read who they are.
    #[serde(default)]
    pub name: Option<String>,
}

/// The pages of a database.
#[derive(Debug, Clone, PartialEq)]
pub struct ChantierPages {
    /// As it is now: which of the picked columns it still has, and the order of its statuses.
    pub schema: DataSourceInfo,
    /// By creation date.
    pub pages: Vec<ChantierPage>,
    /// Whether all of them are there: Notion gives at most 10,000.
    pub is_complete: bool,
}

/// What Notion answered about the page of a chantier alone.
#[derive(Debug, Clone, PartialEq)]
pub enum ChantierAnswer {
    Found(Box<ChantierPage>),
    /// It's in another database, or in none.
    OtherDatabase,
    InTrash,
    /// Missing, deleted, or out of the token's reach.
    NoAccess,
    /// Not as expected.
    Unreadable,
}

/// A database that the token can read.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FoundDatabase {
    pub data_source_id: DataSourceId,
    /// Empty for an untitled one.
    pub title: String,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct FoundDatabases {
    /// The last edited first.
    pub databases: Vec<FoundDatabase>,
    /// Whether Notion gave all those it found, rather than the first 100. Even then, its search can miss some.
    pub is_complete: bool,
}

/// The columns of `database` to ask for: those that `schema` still has, as Notion refuses to answer about others.
pub(super) fn columns<'a>(database: &'a NotionDatabase, schema: &DataSourceInfo) -> Vec<&'a str> {
    let picked = [
        Some(&database.status_column),
        database.type_column.as_ref(),
        database.lead_column.as_ref(),
        database.due_column.as_ref(),
        database.ticket_count_column.as_ref(),
    ];
    let picked = picked.into_iter().flatten().map(|column| &*column.id);
    [TITLE]
        .into_iter()
        .chain(picked.filter(|id| schema.has_column(id)))
        .collect()
}

/// What to ask for a group of pages: all of them, or those edited since `edited_since`, after the group that ended at
/// `cursor`.
pub(super) fn pages_query(edited_since: Option<Timestamp>, cursor: Option<&str>) -> Value {
    let mut query = json!({
        "page_size": GROUP_SIZE,
        // Editing a page while the groups are read doesn't move it to another one.
        "sorts": [{ "timestamp": "created_time", "direction": "ascending" }],
    });
    if let Some(since) = edited_since {
        query["filter"] = json!({
            "timestamp": "last_edited_time",
            "last_edited_time": { "on_or_after": since.to_string() },
        });
    }
    if let Some(cursor) = cursor {
        query["start_cursor"] = json!(cursor);
    }
    query
}

/// What to ask for the databases whose title has `text`, or for any if it's empty.
pub(super) fn databases_query(text: &str) -> Value {
    let mut query = json!({
        "page_size": GROUP_SIZE,
        "filter": { "property": "object", "value": "data_source" },
        "sort": { "timestamp": "last_edited_time", "direction": "descending" },
    });
    let text = text.trim();
    if !text.is_empty() {
        query["query"] = json!(text);
    }
    query
}

/// A group of what was asked.
#[derive(Deserialize)]
pub(super) struct RawGroup {
    pub results: Vec<Value>,
    #[serde(default)]
    has_more: bool,
    #[serde(default)]
    next_cursor: Option<String>,
    #[serde(default)]
    request_status: Option<RawRequestStatus>,
}

#[derive(Deserialize)]
struct RawRequestStatus {
    #[serde(rename = "type")]
    kind: String,
}

impl RawGroup {
    /// Where the next group starts, if there's one.
    pub fn next(&self) -> Option<&str> {
        self.next_cursor.as_deref().filter(|_| self.has_more)
    }

    /// Whether Notion has more than what it gives, e.g. beyond 10,000 pages.
    pub fn is_cut(&self) -> bool {
        let status = self.request_status.as_ref();
        status.is_some_and(|status| status.kind == "incomplete")
            || (self.has_more && self.next_cursor.is_none())
    }
}

/// A page, with its columns by their ID.
#[derive(Deserialize)]
pub(super) struct RawPage {
    id: String,
    pub created_time: Timestamp,
    pub last_edited_time: Timestamp,
    #[serde(default)]
    properties: BTreeMap<String, RawColumn>,
}

impl RawPage {
    pub fn read(page: &Value) -> Result<Self> {
        Ok(Self::deserialize(page)?)
    }

    pub fn page_id(&self) -> Result<PageId> {
        self.id.replace('-', "").try_into()
    }

    /// The value of the column `id`, if it has it.
    pub fn value(&self, id: &str) -> Option<&RawValue> {
        let mut columns = self.properties.values();
        let column = columns.find(|column| column.id == id)?;
        Some(&column.value)
    }

    pub fn values(&self) -> impl Iterator<Item = &RawValue> {
        self.properties.values().map(|column| &column.value)
    }

    /// Its columns, by ID.
    pub fn columns(&self) -> impl Iterator<Item = (&str, &RawValue)> {
        let columns = self.properties.values();
        columns.map(|column| (&*column.id, &column.value))
    }

    /// Empty for an untitled page.
    pub fn title(&self) -> String {
        match self.value(TITLE) {
            Some(RawValue::Title { title }) => plain_text(title),
            _ => String::new(),
        }
    }
}

#[derive(Deserialize)]
struct RawColumn {
    id: String,
    #[serde(flatten)]
    value: RawValue,
}

/// The value of a column, under a key named after its type.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub(super) enum RawValue {
    Title {
        title: Vec<RawRichText>,
    },
    Status {
        status: Option<NotionOptionValue>,
    },
    Select {
        select: Option<NotionOptionValue>,
    },
    MultiSelect {
        multi_select: Vec<NotionOptionValue>,
    },
    People {
        people: Vec<NotionPerson>,
    },
    Date {
        date: Option<RawDates>,
    },
    Number {
        number: Option<f64>,
    },
    Rollup {
        rollup: RawResult,
    },
    Formula {
        formula: RawResult,
    },
    /// Its first 25 pages.
    Relation {
        relation: Vec<RawRelated>,
        #[serde(default)]
        has_more: bool,
    },
    Url {
        url: Option<String>,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize)]
pub(super) struct RawRelated {
    pub id: String,
}

#[derive(Deserialize)]
pub(super) struct RawDates {
    /// A day, or an RFC 3339 date-time.
    pub start: String,
    end: Option<String>,
}

/// What a rollup or a formula gives: only numbers are read.
#[derive(Deserialize)]
pub(super) struct RawResult {
    #[serde(default)]
    pub number: Option<f64>,
}

/// Reads the page of a chantier of `database`, as Notion answered it. A column that it doesn't have is as an empty one:
/// the schema tells them apart.
pub fn parse_chantier(database: &NotionDatabase, page: &Value) -> Result<ChantierPage> {
    let page = RawPage::read(page)?;
    let picked = |column: &Option<NotionName>| page.value(&column.as_ref()?.id);

    let status = match page.value(&database.status_column.id) {
        Some(RawValue::Status { status: option } | RawValue::Select { select: option }) => {
            option.clone()
        }
        _ => None,
    };
    let types = match picked(&database.type_column) {
        Some(RawValue::MultiSelect { multi_select }) => multi_select.clone(),
        Some(RawValue::Select { select: option } | RawValue::Status { status: option }) => {
            option.iter().cloned().collect()
        }
        _ => Vec::new(),
    };
    let leads = match picked(&database.lead_column) {
        Some(RawValue::People { people }) => people.clone(),
        _ => Vec::new(),
    };
    let due_day = match picked(&database.due_column) {
        Some(RawValue::Date { date: Some(dates) }) => dates.last_day(),
        _ => None,
    };
    let ticket_count = match picked(&database.ticket_count_column) {
        Some(
            RawValue::Number { number }
            | RawValue::Rollup {
                rollup: RawResult { number },
            }
            | RawValue::Formula {
                formula: RawResult { number },
            },
        ) => number.and_then(count),
        _ => None,
    };
    Ok(ChantierPage {
        page_id: page.page_id()?,
        title: page.title(),
        status,
        types,
        leads,
        due_day,
        ticket_count,
        created_at: page.created_time,
        last_edited_at: page.last_edited_time,
    })
}

/// Reads the page of a chantier of `database` asked for alone, which can be anywhere.
pub(super) fn parse_alone(database: &NotionDatabase, page: &Value) -> Result<ChantierAnswer> {
    if is_in_trash(page) {
        return Ok(ChantierAnswer::InTrash);
    }
    if !is_in(page, &database.data_source_id) {
        return Ok(ChantierAnswer::OtherDatabase);
    }
    let page = parse_chantier(database, page)?;
    Ok(ChantierAnswer::Found(Box::new(page)))
}

pub(super) fn is_in_trash(page: &Value) -> bool {
    page["in_trash"].as_bool().unwrap_or_default()
}

/// Whether `page` is in the database `source`.
pub(super) fn is_in(page: &Value, source: &DataSourceId) -> bool {
    let parent = page["parent"]["data_source_id"].as_str();
    parent.is_some_and(|parent| is_same_source(parent, source.as_str()))
}

/// Whether both IDs are of the same database, however they're written.
pub(crate) fn is_same_source(a: &str, b: &str) -> bool {
    let bare = |id: &str| id.replace('-', "").to_lowercase();
    bare(a) == bare(b)
}

/// The days, as written in Notion: with a time, they're in the time zone of whoever wrote it.
impl RawDates {
    pub fn first_day(&self) -> Option<Day> {
        day(&self.start)
    }

    /// `None` if there's only a start.
    pub fn end_day(&self) -> Option<Day> {
        day(self.end.as_ref()?)
    }

    /// The end, or the start if there's only this one.
    pub fn last_day(&self) -> Option<Day> {
        day(self.end.as_ref().unwrap_or(&self.start))
    }
}

fn day(date: &str) -> Option<Day> {
    date.get(..10)?.to_string().try_into().ok()
}

/// `number` as a count, if it can be one.
pub(super) fn count(number: f64) -> Option<u32> {
    let is_count = number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&number);
    // Checked just above
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    is_count.then_some(number as u32)
}

#[derive(Deserialize)]
struct RawFound {
    id: String,
    #[serde(default)]
    title: Vec<RawRichText>,
    #[serde(default)]
    in_trash: bool,
}

/// Reads a database that a search found: `None` if it's in the trash.
pub(super) fn parse_found(found: Value) -> Result<Option<FoundDatabase>> {
    let found: RawFound = serde_json::from_value(found)?;
    if found.in_trash {
        return Ok(None);
    }
    Ok(Some(FoundDatabase {
        data_source_id: found.id.try_into()?,
        title: plain_text(&found.title),
    }))
}

/// Reads the databases (data sources) at the address of a database, as Notion answered about it: one, as a rule.
pub(super) fn parse_at_address(database: Value) -> Result<Vec<FoundDatabase>> {
    #[derive(Deserialize)]
    struct RawDatabase {
        data_sources: Vec<RawSource>,
    }
    #[derive(Deserialize)]
    struct RawSource {
        id: String,
        #[serde(default)]
        name: String,
    }
    let database: RawDatabase = serde_json::from_value(database)?;
    let sources = database.data_sources.into_iter().map(|source| {
        Ok(FoundDatabase {
            data_source_id: source.id.try_into()?,
            title: source.name,
        })
    });
    sources.collect()
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::notion::snapshot::parse_data_source;

    pub(crate) const SOURCE: &str = "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e11";
    const PAGE: &str = "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e22";

    /// A database whose five columns are picked.
    pub(crate) fn database() -> NotionDatabase {
        let column = |id: &str, name: &str| json!({ "id": id, "name": name });
        serde_json::from_value(json!({
            "dataSourceId": SOURCE, "title": "Chantiers",
            "statusColumn": column("aB%3Fz", "Status"), "typeColumn": column("ty", "Type"),
            "leadColumn": column("le", "Lead"), "dueColumn": column("du", "Due"),
            "ticketCountColumn": column("co", "Tickets"),
            "finishedOptions": [{ "id": "f0c1", "name": "Delivered" }],
        }))
        .unwrap()
    }

    pub(crate) fn schema_json() -> Value {
        let option = |id: &str, name: &str| json!({ "id": id, "name": name, "color": "blue" });
        json!({
            "object": "data_source", "id": SOURCE, "title": [{ "plain_text": "Chantiers" }],
            "properties": {
                "Name": { "id": "title", "type": "title", "title": {} },
                "Status": { "id": "aB%3Fz", "type": "select", "select": {
                    "options": [option("w1", "Planned"), option("w2", "Doing"), option("f0c1", "Delivered")]
                }},
                "Type": { "id": "ty", "type": "multi_select", "multi_select": { "options": [option("t1", "Product")] } },
                "Lead": { "id": "le", "type": "people", "people": {} },
                "Due": { "id": "du", "type": "date", "date": {} },
                "Tickets": { "id": "co", "type": "rollup", "rollup": { "function": "count" } }
            }
        })
    }

    pub(crate) fn page_json(id: &str) -> Value {
        json!({
            "object": "page", "id": id, "in_trash": false,
            "created_time": "2026-12-01T09:30:00.000Z", "last_edited_time": "2026-12-20T10:12:00.000Z",
            "parent": { "type": "data_source_id", "data_source_id": SOURCE },
            "properties": {
                "Name": { "id": "title", "type": "title", "title": [{ "plain_text": "New " }, { "plain_text": "export" }] },
                "Status": { "id": "aB%3Fz", "type": "select", "select": { "id": "w2", "name": "Doing", "color": "blue" } },
                "Type": { "id": "ty", "type": "multi_select", "multi_select": [
                    { "id": "t1", "name": "Product", "color": "orange" }, { "id": "t2", "name": "Data", "color": "pink" }
                ]},
                "Lead": { "id": "le", "type": "people", "people": [
                    { "object": "user", "id": "u1", "name": "Mona", "type": "person" }, { "object": "user", "id": "u2" }
                ]},
                "Due": { "id": "du", "type": "date", "date": { "start": "2027-01-04", "end": "2027-01-15", "time_zone": null } },
                "Tickets": { "id": "co", "type": "rollup", "rollup": { "type": "number", "number": 12, "function": "count" } },
                "Budget": { "id": "bu", "type": "number", "number": 3.5 }
            }
        })
    }

    /// The page once the column `name` has `value`.
    fn page_with(name: &str, value: Value) -> ChantierPage {
        let mut page = page_json(PAGE);
        let id = page["properties"][name]["id"].clone();
        page["properties"][name] = value;
        page["properties"][name]["id"] = id;
        parse_chantier(&database(), &page).unwrap()
    }

    #[test]
    fn reads_the_picked_columns_of_a_page() {
        let page = parse_chantier(&database(), &page_json(PAGE)).unwrap();
        assert_eq!(page.page_id.as_str(), PAGE.replace('-', ""));
        assert_eq!(page.title, "New export");
        assert_eq!(page.status.as_ref().unwrap().name, "Doing");
        let types: Vec<&str> = page.types.iter().map(|option| &*option.name).collect();
        assert_eq!(types, ["Product", "Data"]);
        let leads: Vec<_> = page.leads.iter().map(|lead| lead.name.as_deref()).collect();
        assert_eq!(leads, [Some("Mona"), None]);
        assert_eq!(page.due_day.as_ref().unwrap().raw, "2027-01-15");
        assert_eq!(page.ticket_count, Some(12));
        assert_eq!(page.created_at.to_string(), "2026-12-01T09:30:00Z");

        // Stored then read again
        let stored = serde_json::to_string(&page).unwrap();
        assert_eq!(serde_json::from_str::<ChantierPage>(&stored).unwrap(), page);
    }

    #[test]
    fn a_renamed_column_is_still_read() {
        let mut page = page_json(PAGE);
        let status = page["properties"].as_object_mut().unwrap().remove("Status");
        page["properties"]["Stage"] = status.unwrap();
        let page = parse_chantier(&database(), &page).unwrap();
        assert_eq!(page.status.unwrap().id, "w2");
    }

    #[test]
    fn empty_missing_and_unexpected_values_are_none() {
        let mut empty = page_json(PAGE);
        empty["properties"] = json!({});
        let mut nulls = page_json(PAGE);
        nulls["properties"] = json!({
            "Name": { "id": "title", "type": "title", "title": [] },
            "Status": { "id": "aB%3Fz", "type": "status", "status": null },
            "Type": { "id": "ty", "type": "select", "select": null },
            "Lead": { "id": "le", "type": "people", "people": [] },
            "Due": { "id": "du", "type": "date", "date": null },
            "Tickets": { "id": "co", "type": "formula", "formula": { "type": "number", "number": null } },
        });
        // E.g. columns that became of another type
        let mut others = page_json(PAGE);
        for (name, id) in [
            ("Status", "aB%3Fz"),
            ("Type", "ty"),
            ("Lead", "le"),
            ("Due", "du"),
        ] {
            others["properties"][name] =
                json!({ "id": id, "type": "url", "url": "https://example.org" });
        }
        others["properties"]["Tickets"]["rollup"] =
            json!({ "type": "array", "array": [], "function": "show_original" });
        others["properties"]["Name"]["title"] = json!([]);
        for page in [empty, nulls, others] {
            let page = parse_chantier(&database(), &page).unwrap();
            assert_eq!((page.title.as_str(), &page.status), ("", &None));
            assert!(page.types.is_empty() && page.leads.is_empty());
            assert_eq!((page.due_day, page.ticket_count), (None, None));
        }
    }

    #[test]
    fn a_due_day_is_the_last_one_as_written() {
        for (start, end, day) in [
            ("2027-01-04", Value::Null, "2027-01-04"),
            ("2027-01-04T23:30:00.000+02:00", Value::Null, "2027-01-04"),
            (
                "2027-01-04",
                json!("2027-01-15T00:15:00.000+02:00"),
                "2027-01-15",
            ),
        ] {
            let dates = json!({ "type": "date", "date": { "start": start, "end": end } });
            assert_eq!(page_with("Due", dates).due_day.unwrap().raw, day);
        }
    }

    #[test]
    fn a_number_of_tickets_is_a_count() {
        let count_of = |number: f64| {
            let value =
                json!({ "type": "formula", "formula": { "type": "number", "number": number } });
            page_with("Tickets", value).ticket_count
        };
        assert_eq!((count_of(0.0), count_of(7.0)), (Some(0), Some(7)));
        assert_eq!(
            (count_of(-1.0), count_of(2.5), count_of(1e12)),
            (None, None, None)
        );
    }

    #[test]
    fn only_asks_for_the_columns_that_are_still_there() {
        let mut schema = schema_json();
        let ids = |schema: &Value| -> Vec<String> {
            let schema = parse_data_source(schema.clone()).unwrap();
            let database = database();
            columns(&database, &schema)
                .into_iter()
                .map(String::from)
                .collect()
        };
        assert_eq!(ids(&schema), ["title", "aB%3Fz", "ty", "le", "du", "co"]);
        for name in ["Status", "Lead"] {
            schema["properties"].as_object_mut().unwrap().remove(name);
        }
        assert_eq!(ids(&schema), ["title", "ty", "du", "co"]);
    }

    #[test]
    fn a_database_in_the_trash_is_not_found() {
        let found = |in_trash: bool| {
            let mut found = schema_json();
            found["in_trash"] = json!(in_trash);
            parse_found(found).unwrap()
        };
        assert_eq!(found(true), None);
        let found = found(false).unwrap();
        assert_eq!(
            (found.data_source_id.as_str(), &*found.title),
            (SOURCE, "Chantiers")
        );
    }
}
