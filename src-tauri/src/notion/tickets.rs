//! What a ticket's page tells in Notion, for the tickets that are synced with their chantier: read from the columns that
//! the user picked (see `NotionTickets`), by their ID. No network, no database.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde_json::{json, Value};

use super::{
    chantiers::{self, NotionPerson, RawPage, RawResult, RawValue, GROUP_SIZE, TITLE},
    snapshot::{
        DataColumnKind, DataSourceInfo, NotionColumnValue, NotionOptionValue, NotionPageSnapshot,
        StatusGroup, SyncedValues, MAX_PEOPLE,
    },
};
use crate::{
    errors::Result,
    integrations::IntegrationProblem,
    links::{
        self,
        snapshot::{FetchedItem, LinkSnapshot},
        LinkKind,
    },
    models::core::Estimate,
    team::files::{DataSourceId, NotionName, NotionTickets, PageId},
};

/// The tickets to ask for.
#[derive(Debug, Clone, Copy)]
pub struct AskedTickets<'a> {
    pub of: TicketsOf<'a>,
    /// The database of the sprints, if the workspace gets them from Notion: each ticket then tells those it's in.
    pub sprints: Option<&'a DataSourceId>,
    /// The columns that tell their teams.
    pub teams: &'a [NotionName],
    /// The one of `teams` that they can't be read without, if any.
    pub needed_team: Option<&'a NotionName>,
}

#[derive(Debug, Clone, Copy)]
pub enum TicketsOf<'a> {
    /// Those of the chantier of the page `page_id`: only those edited since `edited_since`, if set.
    Chantier {
        page_id: &'a PageId,
        edited_since: Option<Timestamp>,
    },
    /// Those of the sprint of the page `page_id`, of everyone: only those edited since `edited_since`, if set.
    Sprint {
        page_id: &'a PageId,
        edited_since: Option<Timestamp>,
    },
    /// Those of the person `user_id` (Notion's ID) in one of the sprints of the pages `page_ids`. None if the setup has
    /// no column for the people, or if the tickets aren't related to the sprints.
    Sprints {
        page_ids: &'a [PageId],
        user_id: &'a str,
    },
}

/// How many tickets the pull requests are asked for at once: Notion refuses larger filters.
pub(super) const TICKETS_PER_QUERY: usize = 100;

/// The page of a ticket, as Notion last told about it.
#[derive(Debug, Clone, PartialEq)]
pub struct TicketPage {
    pub page_id: PageId,
    /// Empty for an untitled page.
    pub title: String,
    pub is_finished: bool,
    /// Whether its status is in the "In progress" group. `None` if its statuses have no groups, as those of a select.
    pub is_started: Option<bool>,
    pub people: Vec<NotionPerson>,
    /// In points: `None` if it has none, or one that can't be an estimate.
    pub weight: Option<u32>,
    pub chantiers: RelatedPages,
    /// `None` if no column tells them.
    pub pull_requests: Option<RelatedPages>,
    /// Those of each of its columns that relate it to pages, the ones above included.
    pub relations: Vec<Relation>,
    /// The start of each of its date columns that has one, by the ID of the column.
    pub dates: BTreeMap<String, String>,
    pub created_at: Timestamp,
    /// To the minute, as Notion rounds it.
    pub last_edited_at: Timestamp,
}

impl TicketPage {
    pub fn is_related_to(&self, page_id: &PageId) -> bool {
        let mut relations = self.relations.iter();
        relations.any(|relation| relation.pages.ids.contains(page_id))
    }

    /// The pages that the column `id` relates it to. `None` if the database doesn't have this column, as far as the token
    /// can tell: an empty one would be of a database that it can't read.
    pub fn related_by(&self, id: &str) -> Option<&RelatedPages> {
        let mut relations = self.relations.iter();
        let relation = relations.find(|relation| relation.column == id)?;
        relation.data_source_id.as_ref().map(|_| &relation.pages)
    }

    /// The pages of the database `source` that it's related to. `None` if it has no column for them.
    pub fn related_in(&self, source: &DataSourceId) -> Option<RelatedPages> {
        let is_to = |relation: &&Relation| {
            let to = relation.data_source_id.as_deref();
            to.is_some_and(|to| chantiers::is_same_source(to, source.as_str()))
        };
        let columns = self.relations.iter().filter(is_to);
        columns.fold(None, |all, column| {
            let mut all = all.unwrap_or(RelatedPages {
                ids: Vec::new(),
                is_complete: true,
            });
            all.ids.extend(column.pages.ids.iter().cloned());
            all.is_complete &= column.pages.is_complete;
            Some(all)
        })
    }
}

/// A column that relates a page to others.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Relation {
    /// The ID of this column.
    pub column: String,
    /// The database that they're in, if it's known.
    pub data_source_id: Option<String>,
    pub pages: RelatedPages,
}

/// The pages that a column relates a page to.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RelatedPages {
    pub ids: Vec<PageId>,
    /// Whether all of them are there: Notion gives the first 25.
    pub is_complete: bool,
}

/// The page of a ticket, with what its link shows.
#[derive(Debug, Clone, PartialEq)]
pub struct FetchedTicket {
    pub page: TicketPage,
    pub item: FetchedItem,
}

impl FetchedTicket {
    /// What the page of `item` tells its ticket, if it's in the database of the tickets.
    pub fn new(mut item: FetchedItem) -> Option<Self> {
        let page = *item.ticket.take()?;
        Some(Self { page, item })
    }

    pub fn is_in_trash(&self) -> bool {
        matches!(&self.item.snapshot, LinkSnapshot::NotionPage(page) if page.in_trash)
    }
}

/// What the database of the tickets tells of their statuses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TicketStatusesInfo {
    /// All those that they can have, in the order of Notion.
    pub options: Vec<NotionOptionValue>,
    /// The date columns, by name: some tell when a ticket got a status.
    pub date_columns: Vec<NotionName>,
}

impl TicketStatusesInfo {
    pub(super) fn new(tickets: &NotionTickets, schema: &DataSourceInfo) -> Self {
        let mut columns = schema.columns.iter();
        let status = columns.find(|it| it.property_id == tickets.status_column.id);
        let dates = schema.data_columns.iter();
        Self {
            options: status.map(|it| it.options.clone()).unwrap_or_default(),
            date_columns: dates
                .filter(|column| column.kind == DataColumnKind::Date)
                .map(|column| NotionName {
                    id: column.property_id.clone(),
                    name: column.name.clone(),
                })
                .collect(),
        }
    }
}

/// The tickets of a chantier.
#[derive(Debug, Clone, PartialEq)]
pub enum TicketsAnswer {
    Found {
        /// In the order they were created.
        tickets: Vec<FetchedTicket>,
        statuses: TicketStatusesInfo,
        /// Whether all those asked for are there.
        is_complete: bool,
        /// Why Notion stopped answering before the end, if so.
        problem: Option<IntegrationProblem>,
    },
    /// The database doesn't have these picked columns anymore.
    MissingColumns(Vec<String>),
    /// The database has no relation to the one of the sprints: only for `TicketsOf::Sprint`.
    NoSprints,
    /// The database doesn't have the column `needed_team` anymore, or the token can't read the teams.
    NoTeams(String),
    /// The token can't read the database.
    NoAccess,
}

/// What to change on the page of a ticket, all at once.
#[derive(Debug, Clone, Copy, Default)]
pub struct TicketChange<'a> {
    pub option: Option<OptionChange<'a>>,
    pub sprint: Option<SprintChange<'a>>,
}

/// What to set on the page of a ticket.
#[derive(Debug, Clone, Copy)]
pub struct OptionChange<'a> {
    /// The ID of a status or select column.
    pub column_id: &'a str,
    /// The ID of the option that it must still have, `None` if none: the page isn't changed otherwise.
    pub expected: Option<&'a str>,
    pub option_id: &'a str,
}

/// Which sprint to put a ticket in. Those that aren't `open` stay: they ended, or the workspace doesn't have them.
#[derive(Debug, Clone, Copy)]
pub struct SprintChange<'a> {
    /// The database of the sprints.
    pub source: &'a DataSourceId,
    /// The sprints of the workspace that didn't end, and `to`: once changed, the ticket is in no other one of them.
    pub open: &'a [PageId],
    /// Those of `open` that it must still be in: the page isn't changed otherwise.
    pub expected: &'a [PageId],
    /// `None` for none.
    pub to: Option<&'a PageId>,
    /// Whether it's known that a ticket can only be in one sprint: `to` then replaces the others too.
    pub is_single: bool,
}

impl SprintChange<'_> {
    /// Those of `current` that it can replace.
    fn open_of<'a>(&'a self, current: &'a [PageId]) -> impl Iterator<Item = &'a PageId> + Clone {
        current.iter().filter(|id| self.open.contains(id))
    }

    /// Whether a ticket in the sprints `current` is as asked.
    fn is_done(&self, current: &[PageId]) -> bool {
        self.open_of(current).eq(self.to)
    }

    /// Whether a ticket in the sprints `current` is as the user saw it, in any order.
    fn is_expected(&self, current: &[PageId]) -> bool {
        let mut open = self.open_of(current);
        self.expected.iter().all(|id| current.contains(id))
            && open.all(|id| self.expected.contains(id))
    }

    /// The sprints of a ticket that is in `current`, once changed.
    fn apply(&self, current: &[PageId]) -> Vec<PageId> {
        let kept = current
            .iter()
            .filter(|id| !self.open.contains(id) && !(self.is_single && self.to.is_some()));
        kept.chain(self.to).cloned().collect()
    }
}

/// What to write on a page for a `TicketChange`, once it's read: only what isn't there yet.
#[derive(Debug, Clone, PartialEq, Default)]
pub(super) struct ToWrite<'a> {
    /// The column, whether it's a status one, and its option.
    pub option: Option<(&'a str, bool, &'a str)>,
    /// The column, and all the pages that it relates it to.
    pub sprints: Option<(String, Vec<PageId>)>,
}

impl ToWrite<'_> {
    pub fn is_empty(&self) -> bool {
        self.option.is_none() && self.sprints.is_none()
    }

    /// The columns to set, for Notion.
    pub fn properties(&self) -> Value {
        let option = self.option.map(|(column, is_status, id)| {
            let kind = if is_status { "status" } else { "select" };
            // By its ID: a select would get a new option for a name that it doesn't have
            (column.to_owned(), json!({ kind: { "id": id } }))
        });
        let sprints = self.sprints.as_ref().map(|(column, pages)| {
            let pages: Vec<Value> = pages
                .iter()
                .map(|id| json!({ "id": id.as_str() }))
                .collect();
            (column.clone(), json!({ "relation": pages }))
        });
        Value::Object(option.into_iter().chain(sprints).collect())
    }
}

/// Why a page is left as is.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum LeftAsIs {
    Changed(Option<NotionOptionValue>),
    Moved(Vec<PageId>),
    TooManySprints,
    Missing,
}

impl<'a> TicketChange<'a> {
    /// What it writes on the page `item` of a ticket.
    pub(super) fn to_write(self, item: &FetchedItem) -> std::result::Result<ToWrite<'a>, LeftAsIs> {
        Ok(ToWrite {
            option: match self.option {
                Some(change) => option_to_write(change, item)?,
                None => None,
            },
            sprints: match self.sprint {
                Some(change) => sprints_to_write(change, item)?,
                None => None,
            },
        })
    }
}

type OptionToWrite<'a> = Option<(&'a str, bool, &'a str)>;

fn option_to_write<'a>(
    change: OptionChange<'a>,
    item: &FetchedItem,
) -> std::result::Result<OptionToWrite<'a>, LeftAsIs> {
    let LinkSnapshot::NotionPage(page) = &item.snapshot else {
        return Err(LeftAsIs::Missing);
    };
    let mut columns = page.columns.iter();
    let column = columns.find(|column| column.property_id == change.column_id);
    let (is_status, current) = match column.map(|column| &column.value) {
        Some(NotionColumnValue::Status { option }) => (true, option),
        Some(NotionColumnValue::Select { option }) => (false, option),
        _ => return Err(LeftAsIs::Missing),
    };
    let current_id = current.as_ref().map(|option| &*option.id);
    if current_id == Some(change.option_id) {
        return Ok(None);
    }
    if current_id != change.expected {
        return Err(LeftAsIs::Changed(current.clone()));
    }
    Ok(Some((change.column_id, is_status, change.option_id)))
}

fn sprints_to_write(
    change: SprintChange<'_>,
    item: &FetchedItem,
) -> std::result::Result<Option<(String, Vec<PageId>)>, LeftAsIs> {
    let relations = item.ticket.as_ref().map(|page| page.relations.iter());
    let mut columns = relations.into_iter().flatten().filter(|relation| {
        let to = relation.data_source_id.as_deref();
        to.is_some_and(|to| chantiers::is_same_source(to, change.source.as_str()))
    });
    // With several of them, it can't be told which one to set
    let (Some(column), None) = (columns.next(), columns.next()) else {
        return Err(LeftAsIs::Missing);
    };
    // It would lose the others: what's written replaces them all
    if !column.pages.is_complete {
        return Err(LeftAsIs::TooManySprints);
    }
    let current = &column.pages.ids;
    if change.is_done(current) {
        return Ok(None);
    }
    if !change.is_expected(current) {
        let open = change.open_of(current).cloned().collect();
        return Err(LeftAsIs::Moved(open));
    }
    Ok(Some((column.column.clone(), change.apply(current))))
}

/// What became of a `TicketChange`, with the page as it is now.
#[derive(Debug, Clone, PartialEq)]
pub enum ChangeAnswer {
    /// Without the page if it can't be read anymore.
    Updated(Option<Box<FetchedItem>>),
    /// It was already as asked.
    Unchanged(Box<FetchedItem>),
    /// It had neither the option nor the expected one: left as is.
    Changed {
        item: Box<FetchedItem>,
        current: Option<NotionOptionValue>,
    },
    /// It was neither in the sprint nor in the expected ones, but in these ones, of those that didn't end: left as is.
    Moved {
        item: Box<FetchedItem>,
        sprints: Vec<PageId>,
    },
    /// It's in more sprints than Notion gives: left as is.
    TooManySprints,
    /// The token can't read the page, or it isn't one of the tickets anymore, or it's in the trash.
    Gone,
    /// The token can read the page, but not change it.
    NotAllowed,
    /// The database doesn't have the column or the option anymore, or it doesn't have a single one for the sprints.
    Missing,
    /// The page may have changed if `is_unsure`.
    Problem {
        problem: IntegrationProblem,
        is_unsure: bool,
    },
}

/// The page of a pull request, in the database that Notion keeps from GitHub.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PullRequestPage {
    pub page_id: PageId,
    /// Its address on GitHub, normalized. `None` if it isn't one of a pull request.
    pub url: Option<String>,
    pub tickets: RelatedPages,
    pub created_at: Timestamp,
}

/// The pull requests of some tickets.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PullRequestPages {
    pub pages: Vec<PullRequestPage>,
    /// Whether all those that the token can read are there.
    pub is_complete: bool,
}

/// Every column that the user picked.
fn picked(tickets: &NotionTickets) -> impl Iterator<Item = &NotionName> {
    [
        Some(&tickets.chantier_column),
        Some(&tickets.status_column),
        tickets.people_column.as_ref(),
        tickets.weight_column.as_ref(),
        tickets.pull_request_column.as_ref(),
    ]
    .into_iter()
    .flatten()
}

/// The names of the picked columns that `schema` doesn't have anymore: without one of them, what the pages tell would
/// be wrong rather than missing.
pub fn missing_columns(tickets: &NotionTickets, schema: &DataSourceInfo) -> Vec<String> {
    picked(tickets)
        .filter(|column| !schema.has_column(&column.id))
        .map(|column| column.name.clone())
        .collect()
}

/// The columns to ask for: the picked ones, and those that the link to a page shows. Notion takes long to answer with
/// all the others, e.g. formulas. With those that relate them to the pages of `sprints`, if any, and those of their `teams`
/// that it still has.
pub(super) fn columns<'a>(
    tickets: &'a NotionTickets,
    schema: &'a DataSourceInfo,
    sprints: Option<&DataSourceId>,
    teams: &'a [NotionName],
) -> Vec<&'a str> {
    let shown = schema.data_columns.iter().filter(|column| {
        matches!(
            column.kind,
            DataColumnKind::People | DataColumnKind::Date | DataColumnKind::UniqueId
        )
    });
    let teams = teams.iter().map(|column| &*column.id);
    let mut ids = vec![TITLE];
    let all = picked(tickets)
        .map(|column| column.id.as_str())
        .chain(schema.columns.iter().map(|column| &*column.property_id))
        .chain(shown.map(|column| &*column.property_id))
        .chain(sprints.map_or(Vec::new(), |it| schema.relations_to(it.as_str())))
        .chain(teams.filter(|id| schema.has_column(id)));
    for id in all {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

/// The condition of the tickets of `asked`. `None` if there can't be any.
pub(super) fn condition(
    tickets: &NotionTickets,
    schema: &DataSourceInfo,
    asked: &AskedTickets,
) -> Option<Value> {
    let in_sprints = |page_ids: &[PageId]| -> Option<Value> {
        let columns = schema.relations_to(asked.sprints?.as_str());
        let conditions: Vec<Value> = columns
            .iter()
            .flat_map(|column| {
                page_ids.iter().map(move |page_id| {
                    json!({ "property": column, "relation": { "contains": page_id.as_str() } })
                })
            })
            .collect();
        (!conditions.is_empty()).then(|| json!({ "or": conditions }))
    };
    match asked.of {
        TicketsOf::Chantier { page_id, .. } => Some(json!({
            "property": tickets.chantier_column.id,
            "relation": { "contains": page_id.as_str() },
        })),
        TicketsOf::Sprints { page_ids, user_id } => {
            let people = tickets.people_column.as_ref()?;
            Some(json!({ "and": [
                { "property": people.id, "people": { "contains": user_id } },
                in_sprints(page_ids)?,
            ]}))
        }
        TicketsOf::Sprint { page_id, .. } => in_sprints(std::slice::from_ref(page_id)),
    }
}

/// What to ask for a group of the tickets that meet this `condition`, as `chantiers::pages_query`.
pub(super) fn pages_query(condition: &Value, of: &TicketsOf, cursor: Option<&str>) -> Value {
    let edited_since = match of {
        TicketsOf::Chantier { edited_since, .. } | TicketsOf::Sprint { edited_since, .. } => {
            *edited_since
        }
        TicketsOf::Sprints { .. } => None,
    };
    let mut query = chantiers::pages_query(edited_since, cursor);
    query["filter"] = match query.get_mut("filter").map(Value::take) {
        Some(edited) => json!({ "and": [condition, edited] }),
        None => condition.clone(),
    };
    query
}

/// What to ask for a group of the pull requests of the pages `tickets`, which the column `back` of their database
/// relates them to.
pub(super) fn pull_requests_query(back: &str, tickets: &[PageId], cursor: Option<&str>) -> Value {
    let of_ticket =
        |id: &PageId| json!({ "property": back, "relation": { "contains": id.as_str() } });
    let filters: Vec<Value> = tickets.iter().map(of_ticket).collect();
    let mut query = json!({ "page_size": GROUP_SIZE, "filter": { "or": filters } });
    if let Some(cursor) = cursor {
        query["start_cursor"] = json!(cursor);
    }
    query
}

/// Reads the page of a ticket, as Notion answered it. `None` if it doesn't have a picked column.
pub(super) fn parse_ticket(
    tickets: &NotionTickets,
    schema: &DataSourceInfo,
    page: &Value,
) -> Result<Option<TicketPage>> {
    let page = RawPage::read(page)?;
    let value = |column: &NotionName| page.value(&column.id);
    if picked(tickets).any(|column| value(column).is_none()) {
        return Ok(None);
    }
    let picked = |column: &Option<NotionName>| value(column.as_ref()?);

    let (status, is_started) = match value(&tickets.status_column) {
        Some(RawValue::Status { status }) => {
            let group = status.as_ref().and_then(|it| schema.group_of(&it.id));
            (status, Some(group == Some(StatusGroup::InProgress)))
        }
        Some(RawValue::Select { select }) => (select, None),
        _ => return Ok(None),
    };
    let is_finished = |status: &NotionOptionValue| {
        let mut finished = tickets.finished_options.iter();
        finished.any(|option| option.id == status.id)
    };
    let people = match picked(&tickets.people_column) {
        Some(RawValue::People { people }) => people.clone(),
        _ => Vec::new(),
    };
    let weight = picked(&tickets.weight_column).and_then(weight);
    let Some(chantiers) = value(&tickets.chantier_column).and_then(related) else {
        return Ok(None);
    };
    Ok(Some(TicketPage {
        title: page.title(),
        is_finished: status.as_ref().is_some_and(is_finished),
        is_started,
        people,
        weight,
        chantiers,
        pull_requests: picked(&tickets.pull_request_column).and_then(related),
        relations: page
            .columns()
            .filter_map(|(id, value)| {
                Some(Relation {
                    column: id.into(),
                    data_source_id: schema.relation(id).map(|(source, _)| source.into()),
                    pages: related(value)?,
                })
            })
            .collect(),
        dates: page
            .columns()
            .filter_map(|(id, value)| match value {
                RawValue::Date { date: Some(dates) } => Some((id.into(), dates.start.clone())),
                _ => None,
            })
            .collect(),
        created_at: page.created_time,
        last_edited_at: page.last_edited_time,
        page_id: page.page_id()?,
    }))
}

fn related(value: &RawValue) -> Option<RelatedPages> {
    let RawValue::Relation { relation, has_more } = value else {
        return None;
    };
    let ids = relation
        .iter()
        .map(|page| page.id.replace('-', "").to_lowercase());
    Some(RelatedPages {
        ids: ids.filter_map(|id| id.try_into().ok()).collect(),
        is_complete: !has_more,
    })
}

/// The points that `value` gives, if it's a whole number that an estimate can be: that of a number, or the name of an
/// option.
fn weight(value: &RawValue) -> Option<u32> {
    let points = match value {
        RawValue::Number { number }
        | RawValue::Rollup {
            rollup: RawResult { number },
        }
        | RawValue::Formula {
            formula: RawResult { number },
        } => chantiers::count((*number)?),
        RawValue::Select { select: option } | RawValue::Status { status: option } => {
            option.as_ref()?.name.trim().parse().ok()
        }
        _ => None,
    };
    points.filter(|points| (1..=Estimate::MAX_POINTS).contains(points))
}

/// Shows on the link to `page` the people of the picked column, rather than those of the first one.
pub(super) fn show(page: &TicketPage, snapshot: &mut NotionPageSnapshot, tickets: &NotionTickets) {
    if tickets.people_column.is_some() {
        let names = page.people.iter().filter_map(|person| person.name.clone());
        snapshot.assignees = names.take(MAX_PEOPLE).collect();
    }
    snapshot.synced = Some(SyncedValues {
        person_ids: page.people.iter().map(|person| person.id.clone()).collect(),
        weight: page.weight,
        has_progress: page.is_started.is_some(),
        dates: page.dates.clone(),
    });
}

/// Reads the page of a pull request, as Notion answered it: whatever the name of the column with its address, which its
/// schema hides. The column `back` relates it to its tickets.
pub(crate) fn parse_pull_request(back: &str, page: &Value) -> Result<PullRequestPage> {
    let page = RawPage::read(page)?;
    let url = page.values().find_map(|value| match value {
        RawValue::Url { url: Some(url) } => {
            let link = links::parse(url).ok()?;
            (link.kind == LinkKind::GithubPull).then_some(link.url)
        }
        _ => None,
    });
    Ok(PullRequestPage {
        page_id: page.page_id()?,
        url,
        tickets: page.value(back).and_then(related).unwrap_or_default(),
        created_at: page.created_time,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::{
        links::NotionRef,
        notion::{
            client,
            snapshot::parse_data_source,
            sprints::tests::{sprint_id, SPRINTS},
            teams::tests::with_teams,
        },
    };

    pub(crate) const TICKETS: &str = "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c11";
    pub(crate) const PULLS: &str = "5c3a1f20-9b7e-4d6c-8a2f-1e0d9c8b7a65";
    pub(crate) const CHANTIERS: &str = "1b2c3d4e-0f6a-4b8c-9d0e-1f2a3b4c5d6e";

    /// The setup of the tickets, as picked.
    pub(crate) fn setup() -> NotionTickets {
        serde_json::from_value(json!({
            "dataSourceId": TICKETS,
            "title": "Tickets",
            "chantierColumn": { "id": "rL%3Dt", "name": "Chantiers" },
            "statusColumn": { "id": "sT", "name": "Status" },
            "peopleColumn": { "id": "pE", "name": "Assignee" },
            "weightColumn": { "id": "wG", "name": "Points" },
            "pullRequestColumn": { "id": "pR%40q", "name": "Pull Requests" },
            "finishedOptions": [{ "id": "released", "name": "Released" }],
        }))
        .unwrap()
    }

    pub(crate) fn schema_json() -> Value {
        let option = |id: &str, name: &str| json!({ "id": id, "name": name, "color": "default" });
        let relation = |id: &str, to: &str, back: &str| {
            json!({ "id": id, "type": "relation", "relation": {
                "data_source_id": to, "type": "dual_property",
                "dual_property": { "synced_property_id": back, "synced_property_name": "" },
            }})
        };
        json!({
            "object": "data_source", "id": TICKETS, "title": [{ "plain_text": "Tickets" }],
            "properties": {
                "Name": { "id": "title", "type": "title", "title": {} },
                "Status": { "id": "sT", "type": "status", "status": {
                    "options": [
                        option("todo", "To do"), option("doing", "Doing"),
                        option("released", "Released"), option("dropped", "Dropped"),
                    ],
                    "groups": [
                        { "id": "g1", "name": "To-do", "option_ids": ["todo"] },
                        { "id": "g2", "name": "In progress", "option_ids": ["doing"] },
                        { "id": "g3", "name": "Complete", "option_ids": ["released", "dropped"] },
                    ],
                }},
                "Assignee": { "id": "pE", "type": "people", "people": {} },
                "Author": { "id": "aU", "type": "people", "people": {} },
                "Points": { "id": "wG", "type": "number", "number": {} },
                "Ref": { "id": "uI", "type": "unique_id", "unique_id": { "prefix": "TIC" } },
                "Score": { "id": "sC", "type": "formula", "formula": {} },
                "Chantiers": relation("rL%3Dt", CHANTIERS, "tI"),
                "Partners": relation("pA", CHANTIERS, "pB"),
                "Blocked by": relation("bL", TICKETS, "bM"),
                "Pull Requests": relation("pR%40q", PULLS, "bA%3Ec"),
            },
        })
    }

    /// The schema `json`, once the tickets are related to the sprints.
    pub(crate) fn with_sprints(mut json: Value) -> Value {
        json["properties"]["Sprint"] = json!({ "id": "sP%3Fr", "type": "relation", "relation": { "data_source_id": SPRINTS } });
        json
    }

    /// The page `json` of a ticket, in the sprints `sprints`.
    pub(crate) fn in_sprints(mut json: Value, sprints: &[u32]) -> Value {
        let sprints: Vec<PageId> = sprints.iter().copied().map(sprint_id).collect();
        json["properties"]["Sprint"] = json!({ "id": "sP%3Fr", "type": "relation",
            "has_more": false, "relation": related(&sprints) });
        json
    }

    pub(crate) fn schema() -> DataSourceInfo {
        parse_data_source(schema_json()).unwrap()
    }

    /// The ID of the `n`th page of a ticket, of a chantier, or of a pull request.
    pub(crate) fn ticket_id(n: u32) -> PageId {
        format!("0b7c1f7a2f0e4a579d6c3f1f{n:08x}")
            .try_into()
            .unwrap()
    }

    pub(crate) fn chantier_id(n: u32) -> PageId {
        format!("4d5e6f708192a3b4c5d6e7f8{n:08x}")
            .try_into()
            .unwrap()
    }

    pub(crate) fn pull_id(n: u32) -> PageId {
        format!("9a8b7c6d5e4f3a2b1c0d9e8f{n:08x}")
            .try_into()
            .unwrap()
    }

    fn related(ids: &[PageId]) -> Vec<Value> {
        ids.iter().map(|id| json!({ "id": id.as_str() })).collect()
    }

    /// The page of the `n`th ticket, in progress in the chantier 1 with the pull requests `pulls`.
    pub(crate) fn ticket_json(n: u32, pulls: &[u32]) -> Value {
        let pulls: Vec<PageId> = pulls.iter().copied().map(pull_id).collect();
        json!({
            "object": "page", "id": ticket_id(n).as_str(), "in_trash": false,
            "created_time": "2026-12-01T09:00:00.000Z", "last_edited_time": "2026-12-20T10:12:00.000Z",
            "parent": { "type": "data_source_id", "data_source_id": TICKETS },
            "url": format!("https://www.notion.so/Ticket-{}", ticket_id(n).as_str()),
            "properties": {
                "Name": { "id": "title", "type": "title", "title": [{ "plain_text": format!("Ticket {n}") }] },
                "Status": { "id": "sT", "type": "status",
                    "status": { "id": "doing", "name": "Doing", "color": "blue" } },
                "Assignee": { "id": "pE", "type": "people", "people": [{ "id": "u1", "name": "Ada" }, { "id": "u2" }] },
                "Author": { "id": "aU", "type": "people", "people": [{ "id": "u3", "name": "Grace" }] },
                "Points": { "id": "wG", "type": "number", "number": 3 },
                "Ref": { "id": "uI", "type": "unique_id", "unique_id": { "prefix": "TIC", "number": n } },
                "Chantiers": { "id": "rL%3Dt", "type": "relation", "has_more": false,
                    "relation": related(&[chantier_id(1)]) },
                "Pull Requests": { "id": "pR%40q", "type": "relation", "has_more": false,
                    "relation": related(&pulls) },
            },
        })
    }

    /// The page of a ticket, as Notion gives it with those of its chantier.
    pub(crate) fn fetched(page: Value) -> FetchedTicket {
        let id = page["id"].as_str().unwrap().into();
        let schema = with_teams(with_sprints(schema_json()));
        let schema = parse_data_source(schema).unwrap();
        let read = client::read_page(&NotionRef { id }, page, Some(&schema), Some(&setup()));
        let mut item = read.unwrap();
        let page = *item.ticket.take().unwrap();
        FetchedTicket { page, item }
    }

    pub(crate) fn pull_url(n: u32) -> String {
        format!("https://github.com/octocat/hello-world/pull/{n}")
    }

    /// The page of the `n`th pull request, of the tickets `tickets`.
    pub(crate) fn pull_json(n: u32, tickets: &[u32]) -> Value {
        let tickets: Vec<PageId> = tickets.iter().copied().map(ticket_id).collect();
        json!({
            "object": "page", "id": pull_id(n).as_str(),
            "created_time": "2026-12-15T09:00:00.000Z", "last_edited_time": "2026-12-20T10:12:00.000Z",
            "properties": {
                "Title": { "id": "title", "type": "title", "title": [] },
                "Website": { "id": "wS", "type": "url", "url": "https://example.com" },
                "_external_object_url": { "id": "_external_object_url", "type": "url",
                    "url": format!("{}?from=notion", pull_url(n)) },
                "Tickets": { "id": "bA%3Ec", "type": "relation", "has_more": false, "relation": related(&tickets) },
            },
        })
    }

    fn parsed(page: &Value) -> TicketPage {
        parse_ticket(&setup(), &schema(), page).unwrap().unwrap()
    }

    /// The sprints of the ticket 1, in `current`, once in `to`, or why it's left as is. The user saw it in `expected`, and the
    /// workspace has the sprints 42 to 44, which didn't end.
    fn moved(
        current: &[u32],
        expected: &[u32],
        to: Option<u32>,
        is_single: bool,
    ) -> std::result::Result<Option<Vec<PageId>>, LeftAsIs> {
        let ids = |sprints: &[u32]| sprints.iter().copied().map(sprint_id).collect::<Vec<_>>();
        let (open, expected) = (ids(&[42, 43, 44]), ids(expected));
        let to = to.map(sprint_id);
        let source = SPRINTS.to_string().try_into().unwrap();
        let change = TicketChange {
            option: None,
            sprint: Some(SprintChange {
                source: &source,
                open: &open,
                expected: &expected,
                to: to.as_ref(),
                is_single,
            }),
        };
        let FetchedTicket { page, mut item } = fetched(in_sprints(ticket_json(1, &[]), current));
        item.ticket = Some(Box::new(page));
        let to_write = change.to_write(&item)?;
        Ok(to_write.sprints.map(|(column, pages)| {
            assert_eq!(column, "sP%3Fr");
            pages
        }))
    }

    #[test]
    fn a_new_sprint_replaces_those_that_did_not_end() {
        let ids = |sprints: &[u32]| Ok(Some(sprints.iter().copied().map(sprint_id).collect()));
        // 41 ended, and 50 isn't in the workspace
        assert_eq!(moved(&[41, 42], &[42], Some(43), false), ids(&[41, 43]));
        assert_eq!(moved(&[42, 43], &[43, 42], Some(43), false), ids(&[43]));
        assert_eq!(moved(&[], &[], Some(43), false), ids(&[43]));
        assert_eq!(moved(&[50, 42], &[42], Some(44), false), ids(&[50, 44]));
        assert_eq!(moved(&[41, 42], &[42], None, false), ids(&[41]));
        assert_eq!(moved(&[42], &[42], None, false), ids(&[]));
        assert_eq!(moved(&[41], &[], Some(43), true), ids(&[43]));

        let nothing = Ok(None);
        assert_eq!(moved(&[41], &[], None, false), nothing);
        assert_eq!(moved(&[41], &[], None, true), nothing);
        assert_eq!(moved(&[41, 43], &[43], Some(43), false), nothing);
        // As when trying again
        assert_eq!(moved(&[41, 43], &[42], Some(43), false), nothing);
    }

    #[test]
    fn a_ticket_that_changed_sprint_is_left_as_is() {
        let now_in = |sprints: &[u32]| {
            Err(LeftAsIs::Moved(
                sprints.iter().copied().map(sprint_id).collect(),
            ))
        };
        assert_eq!(moved(&[41, 44], &[42], Some(43), false), now_in(&[44]));
        assert_eq!(moved(&[42, 44], &[42], Some(43), false), now_in(&[42, 44]));
        assert_eq!(moved(&[41], &[42], Some(43), false), now_in(&[]));
    }

    #[test]
    fn a_page_gives_the_values_of_its_ticket() {
        let page = parsed(&ticket_json(1, &[7, 8]));
        assert_eq!(page.page_id, ticket_id(1));
        assert_eq!(page.title, "Ticket 1");
        assert_eq!((page.is_finished, page.is_started), (false, Some(true)));
        let people: Vec<&str> = page.people.iter().map(|person| &*person.id).collect();
        assert_eq!(people, ["u1", "u2"]);
        assert_eq!(page.weight, Some(3));
        assert_eq!(page.chantiers.ids, [chantier_id(1)]);
        assert_eq!(
            page.pull_requests,
            Some(RelatedPages {
                ids: vec![pull_id(7), pull_id(8)],
                is_complete: true
            })
        );
        assert_eq!(page.created_at.to_string(), "2026-12-01T09:00:00Z");
    }

    #[test]
    fn a_page_gives_the_start_of_its_dates() {
        let mut page = ticket_json(1, &[]);
        assert!(parsed(&page).dates.is_empty());
        let date = |id: &str, date: Value| json!({ "id": id, "type": "date", "date": date });
        page["properties"]["Date Released"] = date(
            "dR",
            json!({ "start": "2026-12-15T12:38:00.000+01:00", "end": null }),
        );
        page["properties"]["Leave"] =
            date("lE", json!({ "start": "2026-12-10", "end": "2026-12-12" }));
        page["properties"]["Date Doing"] = date("dD", Value::Null);
        let ticket = fetched(page);
        let expected = [
            ("dR", "2026-12-15T12:38:00.000+01:00"),
            ("lE", "2026-12-10"),
        ];
        let expected: BTreeMap<String, String> =
            expected.map(|(id, date)| (id.into(), date.into())).into();
        assert_eq!(ticket.page.dates, expected);
        let LinkSnapshot::NotionPage(snapshot) = &ticket.item.snapshot else {
            panic!("{ticket:?}");
        };
        assert_eq!(snapshot.synced.as_ref().unwrap().dates, expected);
    }

    #[test]
    fn the_values_kept_before_the_dates_are_still_read() {
        let kept: SyncedValues =
            serde_json::from_value(json!({ "personIds": ["u1"], "hasProgress": true })).unwrap();
        assert!(kept.dates.is_empty());
    }

    #[test]
    fn the_database_tells_its_date_columns() {
        let mut json = schema_json();
        json["properties"]["Date Released"] = json!({ "id": "dR", "type": "date", "date": {} });
        let schema = parse_data_source(json).unwrap();
        let info = TicketStatusesInfo::new(&setup(), &schema);
        assert_eq!(info.options.len(), 4);
        let names: Vec<(&str, &str)> = info
            .date_columns
            .iter()
            .map(|it| (&*it.id, &*it.name))
            .collect();
        assert_eq!(names, [("dR", "Date Released")]);
        // They're asked for with the pages
        assert!(columns(&setup(), &schema, None, &[]).contains(&"dR"));
    }

    #[test]
    fn a_page_tells_the_sprints_it_is_in() {
        let sprints: DataSourceId = SPRINTS.to_string().try_into().unwrap();
        let none = fetched(ticket_json(1, &[7])).page;
        assert_eq!(none.related_in(&sprints), None);
        assert!(none.is_related_to(&pull_id(7)) && !none.is_related_to(&sprint_id(42)));
        let mut page = in_sprints(ticket_json(1, &[7]), &[42, 43]);
        page["properties"]["Pull Requests"]["has_more"] = json!(true);
        let told = fetched(page.clone()).page.related_in(&sprints).unwrap();
        assert_eq!(told.ids, [sprint_id(42), sprint_id(43)]);
        assert!(told.is_complete);
        page["properties"]["Sprint"]["has_more"] = json!(true);
        let page = fetched(page).page;
        assert!(!page.related_in(&sprints).unwrap().is_complete);
        assert!(page.is_related_to(&sprint_id(43)));
    }

    #[test]
    fn only_the_picked_statuses_are_finished() {
        let of = |id: &str| {
            let mut page = ticket_json(1, &[]);
            page["properties"]["Status"]["status"]["id"] = json!(id);
            let page = parsed(&page);
            (page.is_finished, page.is_started)
        };
        assert_eq!(of("released"), (true, Some(false)));
        // Complete in Notion, but not picked
        assert_eq!(of("dropped"), (false, Some(false)));
        assert_eq!(of("todo"), (false, Some(false)));
        let mut none = ticket_json(1, &[]);
        none["properties"]["Status"]["status"] = Value::Null;
        assert!(!parsed(&none).is_finished);
    }

    #[test]
    fn a_select_does_not_tell_what_is_in_progress() {
        let mut page = ticket_json(1, &[]);
        page["properties"]["Status"] = json!({ "id": "sT", "type": "select",
            "select": { "id": "released", "name": "Released", "color": "green" } });
        let page = parsed(&page);
        assert_eq!((page.is_finished, page.is_started), (true, None));
    }

    #[test]
    fn a_weight_is_a_whole_number_of_points_or_nothing() {
        let of = |value: Value| {
            let mut page = ticket_json(1, &[]);
            page["properties"]["Points"] = value;
            page["properties"]["Points"]["id"] = json!("wG");
            parsed(&page).weight
        };
        let number = |number: Value| of(json!({ "type": "number", "number": number }));
        assert_eq!(number(json!(100)), Some(100));
        for ignored in [json!(null), json!(0), json!(2.5), json!(101), json!(-1)] {
            assert_eq!(number(ignored), None);
        }
        let option = |name: &str| {
            of(json!({ "type": "select", "select": { "id": "o", "name": name, "color": "red" } }))
        };
        assert_eq!(option("13"), Some(13));
        assert_eq!(option("Large"), None);
        assert_eq!(of(json!({ "type": "select", "select": null })), None);
        assert_eq!(
            of(json!({ "type": "formula", "formula": { "type": "number", "number": 8 } })),
            Some(8)
        );
    }

    #[test]
    fn a_page_without_a_picked_column_is_not_read() {
        for name in ["Status", "Chantiers", "Points", "Pull Requests"] {
            let mut page = ticket_json(1, &[]);
            page["properties"].as_object_mut().unwrap().remove(name);
            assert_eq!(parse_ticket(&setup(), &schema(), &page).unwrap(), None);
        }
        let mut gone = schema_json();
        gone["properties"].as_object_mut().unwrap().remove("Points");
        let gone = parse_data_source(gone).unwrap();
        assert_eq!(missing_columns(&setup(), &gone), ["Points"]);
        assert!(missing_columns(&setup(), &schema()).is_empty());
    }

    #[test]
    fn tells_when_a_page_has_more_relations_than_given() {
        let mut page = ticket_json(1, &[7]);
        page["properties"]["Pull Requests"]["has_more"] = json!(true);
        assert!(!parsed(&page).pull_requests.unwrap().is_complete);
    }

    #[test]
    fn asks_for_what_the_ticket_and_its_link_show() {
        let (setup, schema) = (setup(), schema());
        let expected = ["title", "rL%3Dt", "sT", "pE", "wG", "pR%40q", "aU", "uI"];
        assert_eq!(columns(&setup, &schema, None, &[]), expected);
        // Not related to them
        let sprints = SPRINTS.to_string().try_into().unwrap();
        assert_eq!(columns(&setup, &schema, Some(&sprints), &[]), expected);
        let related = parse_data_source(with_sprints(schema_json())).unwrap();
        let columns = columns(&setup, &related, Some(&sprints), &[]);
        assert_eq!(columns[..8], expected);
        assert_eq!(columns[8..], ["sP%3Fr"]);
    }

    #[test]
    fn the_tickets_of_a_person_in_some_sprints_need_columns_that_tell_them() {
        let sprints: DataSourceId = SPRINTS.to_string().try_into().unwrap();
        let page_ids = [sprint_id(43), sprint_id(44)];
        let asked = AskedTickets {
            of: TicketsOf::Sprints {
                page_ids: &page_ids,
                user_id: "u1",
            },
            sprints: Some(&sprints),
            teams: &[],
            needed_team: None,
        };
        let related = parse_data_source(with_sprints(schema_json())).unwrap();
        let in_sprint =
            |id: &PageId| json!({ "property": "sP%3Fr", "relation": { "contains": id.as_str() } });
        assert_eq!(
            condition(&setup(), &related, &asked),
            Some(json!({ "and": [
                { "property": "pE", "people": { "contains": "u1" } },
                { "or": [in_sprint(&page_ids[0]), in_sprint(&page_ids[1])] },
            ]}))
        );
        assert_eq!(condition(&setup(), &schema(), &asked), None);
        let mut nobody = setup();
        nobody.people_column = None;
        assert_eq!(condition(&nobody, &related, &asked), None);
    }

    #[test]
    fn a_pull_request_has_its_address_on_github() {
        let page = parse_pull_request("bA%3Ec", &pull_json(7, &[1])).unwrap();
        assert_eq!(page.url, Some(pull_url(7)));
        assert_eq!(page.tickets.ids, [ticket_id(1)]);
        let mut other = pull_json(7, &[1]);
        other["properties"]["_external_object_url"]["url"] = json!("https://github.com/octocat");
        assert_eq!(parse_pull_request("bA%3Ec", &other).unwrap().url, None);
    }
}
