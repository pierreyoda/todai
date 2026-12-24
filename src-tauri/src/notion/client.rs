//! Notion's REST API, with each workspace's personal access token: read from the Keychain when needed, then kept in
//! memory.

use std::{
    borrow::Cow,
    collections::HashMap,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use jiff::{SignedDuration, Timestamp};
use reqwest::{
    header::{HeaderMap, ACCEPT, RETRY_AFTER},
    Method,
};
use serde::Deserialize;
use serde_json::{json, Value};

use super::{
    chantiers::{self, ChantierAnswer, ChantierPages, FoundDatabase, FoundDatabases, RawGroup},
    snapshot::{self, DataSourceInfo, NotionPageSnapshot},
    sprints::{self, SprintsAnswer},
    teams::{self, Team},
    tickets::{
        self, AskedTickets, ChangeAnswer, FetchedTicket, LeftAsIs, PullRequestPages, TicketChange,
        TicketsAnswer, TicketsOf, ToWrite,
    },
};
use crate::{
    errors::{self, TodaiError},
    integrations::IntegrationProblem,
    links::{
        snapshot::{FetchedItem, ItemResult, LinkSnapshot},
        NotionRef,
    },
    models::integrations::NotionAccount,
    secrets::SecretStore,
    team::files::{DataSourceId, NotionDatabase, NotionSprints, NotionTickets, PageId},
};

pub const ENDPOINT: &str = "https://api.notion.com/v1";

/// The version of the API todai is written for: Notion keeps answering as it did then.
pub const API_VERSION: &str = "2026-03-11";

/// The Keychain's service the workspaces' tokens are kept under, by workspace ID.
pub const KEYCHAIN_SERVICE: &str = "todai.notion";

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(20);

/// How long to wait when Notion asks to slow down without telling for how long.
const DEFAULT_RATE_LIMIT_WAIT: SignedDuration = SignedDuration::from_secs(60);

/// How long a database's schema (its title and status groups) is kept before asking Notion again.
const SCHEMA_TTL: Duration = Duration::from_secs(60 * 60);

/// What Notion answered to a request for a page, a database...
#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Found(Value),
    /// Missing, deleted, or out of the token's reach: Notion can't tell these apart. Or of another kind, e.g. a database
    /// asked for as a page. With what it said.
    NoAccess(String),
}

/// Notion's API, shared by all the workspaces: each one asks with its own token.
pub struct Notion {
    http: reqwest::Client,
    endpoint: String,
    /// By workspace ID, as read from the Keychain (or just kept there).
    tokens: Mutex<HashMap<String, String>>,
    /// By workspace ID, until when Notion asked to wait.
    rate_limited: Mutex<HashMap<String, Timestamp>>,
    /// By data source ID: its schema (`None` when the token can't read it), with when it was fetched.
    schemas: Mutex<HashMap<String, (Option<DataSourceInfo>, Instant)>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many groups of 100 results are read, at most: Notion gives no more than 10,000 pages of a database.
const MAX_PAGE_GROUPS: usize = 100;

/// What to ask Notion for. It can only read, but for `Change`: a search and a query are `POST` requests, but change
/// nothing, and there's no way to make another one.
#[derive(Debug, Clone, Copy)]
enum Request<'a> {
    /// What's at this path, e.g. `pages/<id>`.
    Get(&'a str),
    /// The pages and databases that the token can read.
    Search(&'a Value),
    /// The pages of a database, with only these columns, by their ID.
    Query {
        data_source_id: &'a DataSourceId,
        columns: &'a [&'a str],
        query: &'a Value,
    },
    /// Sets a status or select column of the page of a ticket to one of its options, its sprints, or both: the only thing
    /// that todai changes in Notion.
    Change {
        page_id: &'a PageId,
        to_write: &'a ToWrite<'a>,
    },
}

impl Request<'_> {
    fn method(&self) -> Method {
        match self {
            Self::Get(_) => Method::GET,
            Self::Search(_) | Self::Query { .. } => Method::POST,
            Self::Change { .. } => Method::PATCH,
        }
    }

    fn path(&self) -> String {
        match self {
            Self::Get(path) => (*path).into(),
            Self::Search(_) => "search".into(),
            Self::Query {
                data_source_id,
                columns,
                ..
            } => {
                let columns: Vec<String> = columns
                    .iter()
                    .map(|id| format!("filter_properties={}", as_written(id)))
                    .collect();
                format!("data_sources/{data_source_id}/query?{}", columns.join("&"))
            }
            Self::Change { page_id, .. } => format!("pages/{}", page_id.as_str()),
        }
    }

    /// What it sends: `None` for a `GET` one.
    fn body(&self) -> Option<Cow<'_, Value>> {
        match self {
            Self::Get(_) => None,
            Self::Search(query) | Self::Query { query, .. } => Some(Cow::Borrowed(query)),
            Self::Change { to_write, .. } => {
                Some(Cow::Owned(json!({ "properties": to_write.properties() })))
            }
        }
    }
}

/// The ID of a column for an address: Notion gives it already encoded (e.g. `aB%3Fz`), and wants it as it gave it. What
/// can't be in an address is encoded, as IDs also come from teammates.
fn as_written(id: &str) -> String {
    let mut written = String::new();
    for byte in id.bytes() {
        match byte {
            b'%' | b'-' | b'_' | b'.' | b'~' => written.push(byte.into()),
            byte if byte.is_ascii_alphanumeric() => written.push(byte.into()),
            byte => written.push_str(&format!("%{byte:02X}")),
        }
    }
    written
}

/// The pages to ask for, group by group.
struct Asked<'a> {
    data_source_id: &'a DataSourceId,
    /// All of them if it's empty.
    columns: &'a [&'a str],
    /// What to send for the group after the one that ended at this cursor.
    query: &'a (dyn Fn(Option<&str>) -> Value + Sync),
}

/// What was read of the pages of a database.
struct Read<T> {
    pages: Vec<T>,
    /// Whether all of them are there.
    is_complete: bool,
    /// Why it stopped before the end, if so.
    problem: Option<IntegrationProblem>,
}

impl<T> Read<T> {
    /// The pages, and whether all of them are there: none if there was a problem.
    fn whole(self) -> Result<(Vec<T>, bool), IntegrationProblem> {
        match self.problem {
            Some(problem) => Err(problem),
            None => Ok((self.pages, self.is_complete)),
        }
    }
}

/// Reads `page`, in the database of this `schema`, if any. If it's the one of the synced tickets, as `tickets` tells,
/// with what its ticket gets from it.
pub(super) fn read_page(
    id: &NotionRef,
    page: Value,
    schema: Option<&DataSourceInfo>,
    tickets: Option<&NotionTickets>,
) -> errors::Result<FetchedItem> {
    let ticket = match (tickets, schema) {
        (Some(tickets), Some(schema)) if chantiers::is_in(&page, &tickets.data_source_id) => {
            tickets::parse_ticket(tickets, schema, &page)?
        }
        _ => None,
    };
    let parsed = snapshot::parse_page(id, page)?;
    let mut snapshot: NotionPageSnapshot = parsed.snapshot;
    if let (Some(database), Some(schema)) = (&mut snapshot.database, schema) {
        database.title = Some(schema.title.clone());
        if let (Some(status), Some(option_id)) = (&mut snapshot.status, &parsed.status_option_id) {
            status.group = schema.group_of(option_id);
        }
    }
    if let (Some(ticket), Some(tickets)) = (&ticket, tickets) {
        tickets::show(ticket, &mut snapshot, tickets);
    }
    Ok(FetchedItem {
        link: parsed.link,
        snapshot: LinkSnapshot::NotionPage(snapshot),
        ticket: ticket.map(Box::new),
    })
}

/// Why Notion didn't answer with what was asked.
#[derive(Debug, PartialEq)]
enum Refusal {
    /// It refused the token.
    Unauthorized,
    Error(IntegrationProblem),
}

impl Notion {
    pub fn new() -> errors::Result<Self> {
        Self::with_endpoint(ENDPOINT)
    }

    pub(crate) fn with_endpoint(endpoint: &str) -> errors::Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("todai/", env!("CARGO_PKG_VERSION")))
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(REQUEST_TIMEOUT)
            .build()
            .map_err(|error| {
                TodaiError::CommandError(format!("Could not set up Notion's client: {error}"))
            })?;
        Ok(Self {
            http,
            endpoint: endpoint.trim_end_matches('/').into(),
            tokens: Mutex::default(),
            rate_limited: Mutex::default(),
            schemas: Mutex::default(),
        })
    }

    /// Who `token` belongs to, as Notion tells: checks it before it's kept, e.g. when connecting a workspace.
    pub async fn account_of(&self, token: &str) -> Result<NotionAccount, IntegrationProblem> {
        let answer = match self.send(token, Request::Get("users/me")).await {
            Ok(answer) => answer,
            Err(Refusal::Unauthorized) => return Err(IntegrationProblem::TokenRefused),
            Err(Refusal::Error(problem)) => return Err(problem),
        };
        account(answer)
    }

    /// Who the token of the workspace `workspace_id` belongs to, as Notion tells: which also checks that it still accepts
    /// it.
    pub async fn account(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
    ) -> Result<NotionAccount, IntegrationProblem> {
        account(self.get(secrets, workspace_id, "users/me").await?)
    }

    /// The pages (or databases) `refs`, as the token of the workspace `workspace_id` sees them, in the same order: one
    /// request each, plus one per database they're in, for its status groups (kept an hour). Those in the database of
    /// `tickets` also tell what their ticket gets. Fails at the first problem asking Notion, e.g. offline.
    pub async fn fetch_items(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        refs: &[NotionRef],
        tickets: Option<&NotionTickets>,
    ) -> Result<Vec<ItemResult>, IntegrationProblem> {
        let mut results = Vec::with_capacity(refs.len());
        for notion_ref in refs {
            let item = self.fetch_item(secrets, workspace_id, notion_ref, tickets);
            results.push(item.await?);
        }
        Ok(results)
    }

    async fn fetch_item(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        notion_ref: &NotionRef,
        tickets: Option<&NotionTickets>,
    ) -> Result<ItemResult, IntegrationProblem> {
        let path = format!("pages/{}", notion_ref.id);
        let page = match self.get(secrets, workspace_id, &path).await? {
            Answer::Found(page) => page,
            // Maybe a whole database, which has no page
            Answer::NoAccess(_) => {
                let path = format!("databases/{}", notion_ref.id);
                return Ok(match self.get(secrets, workspace_id, &path).await? {
                    Answer::Found(database) => match snapshot::parse_database(notion_ref, database)
                    {
                        Ok((link, snapshot)) => ItemResult::Found(Box::new(FetchedItem {
                            link,
                            snapshot: LinkSnapshot::NotionDatabase(snapshot),
                            ticket: None,
                        })),
                        Err(error) => {
                            log::warn!(
                                "Could not read Notion's database {}: {error}",
                                notion_ref.id
                            );
                            ItemResult::Unreadable
                        }
                    },
                    Answer::NoAccess(_) => ItemResult::NoAccess,
                });
            }
        };
        let source = page["parent"]["data_source_id"].as_str().map(String::from);
        let schema = match source {
            Some(source) => self.schema(secrets, workspace_id, &source).await?,
            None => None,
        };
        Ok(
            match read_page(notion_ref, page, schema.as_ref(), tickets) {
                Ok(item) => ItemResult::Found(Box::new(item)),
                Err(error) => {
                    log::warn!("Could not read Notion's page {}: {error}", notion_ref.id);
                    ItemResult::Unreadable
                }
            },
        )
    }

    /// Makes this `change` to the page `page_id` of a ticket of `tickets`, with the token of the workspace `workspace_id`,
    /// unless the page changed. Two requests, plus one for the options of the database (kept an hour).
    ///
    /// Notion can't be asked to only change a page if it's still the same: a change made between both requests is lost.
    pub async fn change_ticket(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        tickets: &NotionTickets,
        page_id: &PageId,
        change: TicketChange<'_>,
    ) -> ChangeAnswer {
        let problem = |problem| ChangeAnswer::Problem {
            problem,
            is_unsure: false,
        };
        let notion_ref = NotionRef {
            id: page_id.as_str().into(),
        };
        let read = self.fetch_item(secrets, workspace_id, &notion_ref, Some(tickets));
        let item = match read.await {
            Ok(ItemResult::Found(item)) => item,
            Ok(_) => return ChangeAnswer::Gone,
            Err(it) => return problem(it),
        };
        match &item.snapshot {
            LinkSnapshot::NotionPage(page) if !page.in_trash && item.ticket.is_some() => {}
            _ => return ChangeAnswer::Gone,
        }
        let to_write = match change.to_write(&item) {
            Ok(to_write) => to_write,
            Err(LeftAsIs::Changed(current)) => return ChangeAnswer::Changed { item, current },
            Err(LeftAsIs::Moved(sprints)) => return ChangeAnswer::Moved { item, sprints },
            Err(LeftAsIs::TooManySprints) => return ChangeAnswer::TooManySprints,
            Err(LeftAsIs::Missing) => return ChangeAnswer::Missing,
        };
        if to_write.is_empty() {
            return ChangeAnswer::Unchanged(item);
        }
        match self
            .can_write(secrets, workspace_id, tickets, change, &to_write)
            .await
        {
            Ok(true) => {}
            Ok(false) => return ChangeAnswer::Missing,
            Err(it) => return problem(it),
        }

        let request = Request::Change {
            page_id,
            to_write: &to_write,
        };
        let page = match self.ask(secrets, workspace_id, request).await {
            Ok(Answer::Found(page)) => page,
            // It could just be read: it's the token, or the sprint
            Ok(Answer::NoAccess(_)) => {
                let Some(sprint) = change.sprint.and_then(|sprint| sprint.to) else {
                    return ChangeAnswer::NotAllowed;
                };
                let path = format!("pages/{}", sprint.as_str());
                return match self.get(secrets, workspace_id, &path).await {
                    Ok(Answer::NoAccess(_)) => ChangeAnswer::Missing,
                    _ => ChangeAnswer::NotAllowed,
                };
            }
            Err(problem) => {
                // It may have got the request without its answer coming back
                let is_unsure = problem == IntegrationProblem::Offline;
                return ChangeAnswer::Problem { problem, is_unsure };
            }
        };
        let source = tickets.data_source_id.as_str();
        let schema = self.schema(secrets, workspace_id, source).await;
        let schema = schema.ok().flatten();
        let updated = read_page(&notion_ref, page, schema.as_ref(), Some(tickets));
        if let Some(item) = updated.ok().filter(|item| item.ticket.is_some()) {
            return ChangeAnswer::Updated(Some(Box::new(item)));
        }
        // Notion can answer with only the ID of the page
        let read = self.fetch_item(secrets, workspace_id, &notion_ref, Some(tickets));
        ChangeAnswer::Updated(match read.await {
            Ok(ItemResult::Found(item)) => Some(item),
            _ => None,
        })
    }

    /// Whether the database of `tickets` still has what `to_write` sets for `change`, asking again if it isn't in the kept
    /// schema.
    async fn can_write(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        tickets: &NotionTickets,
        change: TicketChange<'_>,
        to_write: &ToWrite<'_>,
    ) -> Result<bool, IntegrationProblem> {
        let has_option = |schema: &DataSourceInfo| match to_write.option {
            Some((column_id, _, option_id)) => schema.columns.iter().any(|column| {
                column.property_id == column_id
                    && column.options.iter().any(|it| it.id == option_id)
            }),
            None => true,
        };
        let has_sprints = |schema: &DataSourceInfo| match (&to_write.sprints, change.sprint) {
            (Some((column_id, _)), Some(sprint)) => {
                let column = schema.only_relation_to(sprint.source.as_str());
                column == Some((&**column_id, sprint.is_single))
            }
            _ => true,
        };
        let has_all = |schema: Option<DataSourceInfo>| {
            schema.is_some_and(|schema| has_option(&schema) && has_sprints(&schema))
        };
        let source = tickets.data_source_id.as_str();
        if has_all(self.schema(secrets, workspace_id, source).await?) {
            return Ok(true);
        }
        Ok(has_all(
            self.fresh_schema(secrets, workspace_id, source).await?,
        ))
    }

    /// Whether the tickets have a single column for the sprints of the database `sprints`, and if so whether each can only
    /// be in one of them.
    pub async fn sprint_column(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        tickets: &NotionTickets,
        sprints: &DataSourceId,
    ) -> Result<Option<bool>, IntegrationProblem> {
        let source = tickets.data_source_id.as_str();
        let schema = self.schema(secrets, workspace_id, source).await?;
        let column = schema.as_ref().and_then(|schema| {
            let (_, is_single) = schema.only_relation_to(sprints.as_str())?;
            Some(is_single)
        });
        Ok(column)
    }

    /// The databases that the token of the workspace `workspace_id` can read whose title has `text`, or any if it's
    /// empty: the last edited ones, up to 100. Notion's search can miss some.
    pub async fn find_databases(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        text: &str,
    ) -> Result<FoundDatabases, IntegrationProblem> {
        let query = chantiers::databases_query(text);
        let request = Request::Search(&query);
        let Some(group) = self.group(secrets, workspace_id, request).await? else {
            return Err(IntegrationProblem::failed("Notion refused to search"));
        };
        let is_complete = group.next().is_none() && !group.is_cut();
        let mut databases = Vec::new();
        for database in group.results {
            match chantiers::parse_found(database) {
                Ok(database) => databases.extend(database),
                Err(error) => log::warn!("Could not read a database of Notion's: {error}"),
            }
        }
        Ok(FoundDatabases {
            databases,
            is_complete,
        })
    }

    /// The databases at the address of the database `id`, which a search can miss, or the one that has the page `id`:
    /// none if the token of the workspace `workspace_id` can't read it, or if this page is in none.
    pub async fn databases_at(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        id: &NotionRef,
    ) -> Result<FoundDatabases, IntegrationProblem> {
        let path = format!("databases/{}", id.id);
        let databases = match self.get(secrets, workspace_id, &path).await? {
            Answer::Found(database) => chantiers::parse_at_address(database).map_err(|error| {
                IntegrationProblem::failed(format!("Notion answered something unexpected: {error}"))
            })?,
            Answer::NoAccess(_) => {
                let database = self.database_of(secrets, workspace_id, id).await?;
                database.into_iter().collect()
            }
        };
        Ok(FoundDatabases {
            databases,
            is_complete: true,
        })
    }

    /// The database that has the page `id`, if it's in one that the token of the workspace `workspace_id` can read.
    async fn database_of(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        id: &NotionRef,
    ) -> Result<Option<FoundDatabase>, IntegrationProblem> {
        let path = format!("pages/{}", id.id);
        let Answer::Found(page) = self.get(secrets, workspace_id, &path).await? else {
            return Ok(None);
        };
        let Some(source) = page["parent"]["data_source_id"].as_str() else {
            return Ok(None);
        };
        let Some(schema) = self.fresh_schema(secrets, workspace_id, source).await? else {
            return Ok(None);
        };
        let data_source_id = source.to_string().try_into();
        let data_source_id = data_source_id.map_err(|error: TodaiError| {
            IntegrationProblem::failed(format!("Notion answered something unexpected: {error}"))
        })?;
        Ok(Some(FoundDatabase {
            data_source_id,
            title: schema.title,
        }))
    }

    /// The pages of `database`, as the token of the workspace `workspace_id` sees them: all of them, or only those
    /// edited since `edited_since`. One request for its schema, then one per 100 pages: `on_progress` is told how many
    /// were read after each. `None` if the token can't read this database.
    pub async fn fetch_chantiers(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        database: &NotionDatabase,
        edited_since: Option<Timestamp>,
        on_progress: impl Fn(usize) + Send,
    ) -> Result<Option<ChantierPages>, IntegrationProblem> {
        let data_source_id = &database.data_source_id;
        // Not as kept: Notion refuses the whole request for a column that was just deleted.
        let schema = self
            .fresh_schema(secrets, workspace_id, data_source_id.as_str())
            .await?;
        let Some(schema) = schema else {
            return Ok(None);
        };
        let columns = chantiers::columns(database, &schema);
        let query = |cursor: Option<&str>| chantiers::pages_query(edited_since, cursor);
        let asked = Asked {
            data_source_id,
            columns: &columns,
            query: &query,
        };
        let parse = |page: Value| chantiers::parse_chantier(database, &page);
        let pages = self
            .pages(secrets, workspace_id, asked, parse, on_progress)
            .await?;
        let Some((pages, is_complete)) = pages.map(Read::whole).transpose()? else {
            return Ok(None);
        };
        Ok(Some(ChantierPages {
            schema,
            pages,
            is_complete,
        }))
    }

    /// All the sprints of `sprints`, as the token of the workspace `workspace_id` sees them: one request for its schema,
    /// then one per 100 pages.
    pub async fn fetch_sprints(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        sprints: &NotionSprints,
    ) -> Result<SprintsAnswer, IntegrationProblem> {
        let data_source_id = &sprints.data_source_id;
        let schema = self
            .fresh_schema(secrets, workspace_id, data_source_id.as_str())
            .await?;
        let Some(schema) = schema else {
            return Ok(SprintsAnswer::NoAccess);
        };
        let missing = sprints::missing_columns(sprints, &schema);
        if !missing.is_empty() {
            return Ok(SprintsAnswer::MissingColumns(missing));
        }
        let asked = Asked {
            data_source_id,
            columns: &sprints::columns(sprints),
            query: &|cursor: Option<&str>| chantiers::pages_query(None, cursor),
        };
        let parse = |page: Value| sprints::parse_sprint(sprints, &page);
        let pages = self.pages(secrets, workspace_id, asked, parse, |_| {});
        Ok(match pages.await?.map(Read::whole).transpose()? {
            Some((pages, is_complete)) => SprintsAnswer::Found { pages, is_complete },
            None => SprintsAnswer::NoAccess,
        })
    }

    /// The tickets that `asked` tells, as the token of the workspace `workspace_id` sees them. As many requests as for
    /// `fetch_chantiers`. A problem after the first one comes with the tickets that were read.
    pub async fn fetch_tickets(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        tickets: &NotionTickets,
        asked: AskedTickets<'_>,
        on_progress: impl Fn(usize) + Send,
    ) -> Result<TicketsAnswer, IntegrationProblem> {
        let data_source_id = &tickets.data_source_id;
        let schema = self
            .fresh_schema(secrets, workspace_id, data_source_id.as_str())
            .await?;
        let Some(schema) = schema else {
            return Ok(TicketsAnswer::NoAccess);
        };
        let missing = tickets::missing_columns(tickets, &schema);
        if !missing.is_empty() {
            return Ok(TicketsAnswer::MissingColumns(missing));
        }
        if let Some(column) = asked.needed_team.filter(|it| !schema.has_column(&it.id)) {
            return Ok(TicketsAnswer::NoTeams(column.name.clone()));
        }
        let mut columns = schema.columns.iter();
        let status = columns.find(|it| it.property_id == tickets.status_column.id);
        let statuses = status.map(|it| it.options.clone()).unwrap_or_default();
        let Some(condition) = tickets::condition(tickets, &schema, &asked) else {
            if matches!(asked.of, TicketsOf::Sprint { .. }) {
                return Ok(TicketsAnswer::NoSprints);
            }
            return Ok(TicketsAnswer::Found {
                tickets: Vec::new(),
                statuses,
                is_complete: true,
                problem: None,
            });
        };
        let columns = tickets::columns(tickets, &schema, asked.sprints, asked.teams);
        let query = |cursor: Option<&str>| tickets::pages_query(&condition, &asked.of, cursor);
        let asked = Asked {
            data_source_id,
            columns: &columns,
            query: &query,
        };
        let parse = |page: Value| {
            let id = page["id"].as_str().unwrap_or_default().replace('-', "");
            let mut item = read_page(&NotionRef { id }, page, Some(&schema), Some(tickets))?;
            let page = item.ticket.take().ok_or_else(|| {
                TodaiError::CommandError("it does not have the columns of a ticket".into())
            })?;
            Ok(FetchedTicket { page: *page, item })
        };
        let pages = self
            .pages(secrets, workspace_id, asked, parse, on_progress)
            .await?;
        Ok(match pages {
            Some(read) => TicketsAnswer::Found {
                tickets: read.pages,
                statuses,
                is_complete: read.is_complete,
                problem: read.problem,
            },
            None => TicketsAnswer::NoAccess,
        })
    }

    /// The teams of the database `data_source_id`, as the token of the workspace `workspace_id` sees them: `None` if it
    /// can't read it. One request for its schema, then one per 100 teams.
    pub async fn fetch_teams(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        data_source_id: &DataSourceId,
    ) -> Result<Option<Vec<Team>>, IntegrationProblem> {
        let schema = self
            .fresh_schema(secrets, workspace_id, data_source_id.as_str())
            .await?;
        let Some(schema) = schema else {
            return Ok(None);
        };
        let asked = Asked {
            data_source_id,
            columns: &teams::columns(&schema),
            query: &|cursor: Option<&str>| chantiers::pages_query(None, cursor),
        };
        let parse = |page: Value| teams::parse_team(&page);
        let pages = self.pages(secrets, workspace_id, asked, parse, |_| {});
        let found = pages.await?.map(Read::whole).transpose()?;
        Ok(found.map(|(teams, _)| teams))
    }

    /// The pull requests of the tickets of the pages `of`, as the token of the workspace `workspace_id` sees them: `None`
    /// if it can't read their database. One request per 100 tickets, or more if they have more than 100 of them.
    pub async fn fetch_pull_requests(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        tickets: &NotionTickets,
        of: &[PageId],
    ) -> Result<Option<PullRequestPages>, IntegrationProblem> {
        let Some(column) = &tickets.pull_request_column else {
            return Ok(None);
        };
        let source = tickets.data_source_id.as_str();
        let schema = self.schema(secrets, workspace_id, source).await?;
        let relation = schema.as_ref().and_then(|it| it.relation(&column.id));
        let Some((source, Some(back))) = relation else {
            return Ok(None);
        };
        let Ok(data_source_id) = DataSourceId::try_from(source.to_string()) else {
            return Ok(None);
        };
        let mut found = PullRequestPages {
            pages: Vec::new(),
            is_complete: true,
        };
        for of in of.chunks(tickets::TICKETS_PER_QUERY) {
            let query = |cursor: Option<&str>| tickets::pull_requests_query(back, of, cursor);
            let asked = Asked {
                data_source_id: &data_source_id,
                // All of them: Notion refuses to be asked for the one with the address, which its schema doesn't have.
                columns: &[],
                query: &query,
            };
            let parse = |page: Value| tickets::parse_pull_request(back, &page);
            let pages = self.pages(secrets, workspace_id, asked, parse, |_| {});
            let Some((pages, is_complete)) = pages.await?.map(Read::whole).transpose()? else {
                return Ok(None);
            };
            found.is_complete &= is_complete;
            found.pages.extend(pages);
        }
        Ok(Some(found))
    }

    /// The pages of a database that `asked` tells, each one read by `parse`. One request per 100 pages: `on_progress` is
    /// told how many were read after each. `None` if the token can't read them.
    async fn pages<T>(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        asked: Asked<'_>,
        parse: impl Fn(Value) -> errors::Result<T>,
        on_progress: impl Fn(usize),
    ) -> Result<Option<Read<T>>, IntegrationProblem> {
        let Asked {
            data_source_id,
            columns,
            query,
        } = asked;
        let mut pages = Vec::new();
        let mut cursor: Option<String> = None;
        let mut is_complete = false;
        // One that can't be read is missing, whatever Notion says.
        let mut is_missing_any = false;
        for _ in 0..MAX_PAGE_GROUPS {
            let query = query(cursor.as_deref());
            let request = Request::Query {
                data_source_id,
                columns,
                query: &query,
            };
            let group = match self.group(secrets, workspace_id, request).await {
                Ok(Some(group)) => group,
                Ok(None) => return Ok(None),
                Err(problem) if cursor.is_none() => return Err(problem),
                Err(problem) => {
                    return Ok(Some(Read {
                        pages,
                        is_complete: false,
                        problem: Some(problem),
                    }))
                }
            };
            cursor = group.next().map(String::from);
            is_complete = cursor.is_none() && !group.is_cut();
            for page in group.results {
                match parse(page) {
                    Ok(page) => pages.push(page),
                    Err(error) => {
                        log::warn!("Could not read a page of Notion's {data_source_id}: {error}");
                        is_missing_any = true;
                    }
                }
            }
            on_progress(pages.len());
            if cursor.is_none() {
                break;
            }
        }
        Ok(Some(Read {
            pages,
            is_complete: is_complete && !is_missing_any,
            problem: None,
        }))
    }

    /// The page `page_id` of a chantier of `database`, as the token of the workspace `workspace_id` sees it.
    pub async fn fetch_chantier(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        database: &NotionDatabase,
        page_id: &PageId,
    ) -> Result<ChantierAnswer, IntegrationProblem> {
        let path = format!("pages/{}", page_id.as_str());
        let page = match self.get(secrets, workspace_id, &path).await? {
            Answer::Found(page) => page,
            Answer::NoAccess(_) => return Ok(ChantierAnswer::NoAccess),
        };
        Ok(
            chantiers::parse_alone(database, &page).unwrap_or_else(|error| {
                log::warn!("Could not read Notion's page {}: {error}", page_id.as_str());
                ChantierAnswer::Unreadable
            }),
        )
    }

    /// A group of the results of `request`. `None` if the token can't read them.
    async fn group(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        request: Request<'_>,
    ) -> Result<Option<RawGroup>, IntegrationProblem> {
        match self.ask(secrets, workspace_id, request).await? {
            Answer::Found(group) => serde_json::from_value(group).map(Some).map_err(|error| {
                IntegrationProblem::failed(format!("Notion answered something unexpected: {error}"))
            }),
            Answer::NoAccess(_) => Ok(None),
        }
    }

    /// The schema of the database (data source) `data_source_id`, fetched now rather than as kept: e.g. to pick the
    /// column telling its pages are done, maybe just added. `None` if the token can't read it.
    pub async fn fresh_schema(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        data_source_id: &str,
    ) -> Result<Option<DataSourceInfo>, IntegrationProblem> {
        lock(&self.schemas).remove(data_source_id);
        self.schema(secrets, workspace_id, data_source_id).await
    }

    /// The schema of the data source `data_source_id`, as kept or fetched: `None` if the token can't read it.
    async fn schema(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        data_source_id: &str,
    ) -> Result<Option<DataSourceInfo>, IntegrationProblem> {
        let known = lock(&self.schemas)
            .get(data_source_id)
            .filter(|(_, at)| at.elapsed() < SCHEMA_TTL)
            .map(|(schema, _)| schema.clone());
        if let Some(schema) = known {
            return Ok(schema);
        }
        let path = format!("data_sources/{data_source_id}");
        let schema = match self.get(secrets, workspace_id, &path).await? {
            Answer::Found(source) => match snapshot::parse_data_source(source) {
                Ok(schema) => Some(schema),
                Err(error) => {
                    log::warn!("Could not read Notion's data source {data_source_id}: {error}");
                    None
                }
            },
            Answer::NoAccess(_) => None,
        };
        lock(&self.schemas).insert(data_source_id.into(), (schema.clone(), Instant::now()));
        Ok(schema)
    }

    /// Remembers `token` as the one of the workspace `workspace_id`, as just kept in the Keychain.
    pub fn remember_token(&self, workspace_id: &str, token: &str) {
        lock(&self.tokens).insert(workspace_id.into(), token.into());
        lock(&self.rate_limited).remove(workspace_id);
    }

    /// Forgets the token of the workspace `workspace_id`, e.g. once disconnected from Notion.
    pub fn forget(&self, workspace_id: &str) {
        lock(&self.tokens).remove(workspace_id);
        lock(&self.rate_limited).remove(workspace_id);
    }

    /// Asks Notion for `path` (e.g. `pages/<id>`) with the token of the workspace `workspace_id`.
    pub(crate) async fn get(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        path: &str,
    ) -> Result<Answer, IntegrationProblem> {
        self.ask(secrets, workspace_id, Request::Get(path)).await
    }

    /// Sends `request` to Notion with the token of the workspace `workspace_id`.
    async fn ask(
        &self,
        secrets: &impl SecretStore,
        workspace_id: &str,
        request: Request<'_>,
    ) -> Result<Answer, IntegrationProblem> {
        if let Some(reset_at) = self.rate_limited_until(workspace_id, Timestamp::now()) {
            return Err(IntegrationProblem::RateLimited { reset_at });
        }
        let mut known = lock(&self.tokens).get(workspace_id).cloned();
        loop {
            let from_memory = known.is_some();
            let token = match known.take() {
                Some(token) => token,
                None => {
                    let token = secrets
                        .get(workspace_id)
                        .await
                        .map_err(|error| IntegrationProblem::failed(error.to_string()))?
                        .ok_or(IntegrationProblem::TokenMissing)?;
                    lock(&self.tokens).insert(workspace_id.into(), token.clone());
                    token
                }
            };
            match self.send(&token, request).await {
                Ok(answer) => return Ok(answer),
                // Maybe replaced in the Keychain since it was read: asked for again, once
                Err(Refusal::Unauthorized) => {
                    lock(&self.tokens).remove(workspace_id);
                    if !from_memory {
                        return Err(IntegrationProblem::TokenRefused);
                    }
                }
                Err(Refusal::Error(problem)) => {
                    if let IntegrationProblem::RateLimited { reset_at } = problem {
                        log::warn!("Notion's rate limit for workspace {workspace_id} was reached, until {reset_at}");
                        lock(&self.rate_limited).insert(workspace_id.into(), reset_at);
                    }
                    return Err(problem);
                }
            }
        }
    }

    fn rate_limited_until(&self, workspace_id: &str, now: Timestamp) -> Option<Timestamp> {
        lock(&self.rate_limited)
            .get(workspace_id)
            .copied()
            .filter(|reset_at| *reset_at > now)
    }

    async fn send(&self, token: &str, request: Request<'_>) -> Result<Answer, Refusal> {
        let offline = |error: reqwest::Error| {
            log::warn!("Could not reach Notion: {error}");
            Refusal::Error(IntegrationProblem::Offline)
        };
        let url = format!("{}/{}", self.endpoint, request.path());
        let mut asked = self.http.request(request.method(), url);
        if let Some(body) = request.body() {
            asked = asked.json(&*body);
        }
        let response = asked
            .bearer_auth(token)
            .header("Notion-Version", API_VERSION)
            .header(ACCEPT, "application/json")
            .send()
            .await
            .map_err(offline)?;
        let status = response.status().as_u16();
        let retry_after = retry_after(response.headers());
        let body = response.bytes().await.map_err(offline)?;
        if status == 400 && matches!(request, Request::Get(_)) {
            let error: ErrorBody = serde_json::from_slice(&body).unwrap_or_default();
            // Its only parameter is an ID: that of something else, e.g. "is a database, not a page"
            if error.code == "validation_error" {
                return Ok(Answer::NoAccess(error.message));
            }
        }
        classify(status, retry_after, &body, Timestamp::now())
    }
}

/// `Retry-After`, in seconds.
fn retry_after(headers: &HeaderMap) -> Option<i64> {
    headers.get(RETRY_AFTER)?.to_str().ok()?.trim().parse().ok()
}

/// What Notion says when it refuses a request, e.g. `{"object":"error","status":401,"code":"unauthorized",...}`.
#[derive(Deserialize, Default)]
struct ErrorBody {
    #[serde(default)]
    code: String,
    #[serde(default)]
    message: String,
    #[serde(default)]
    additional_data: Option<AdditionalData>,
}

#[derive(Deserialize)]
struct AdditionalData {
    /// In whole seconds, as a string.
    retry_after: Option<String>,
}

/// What Notion's answer `body`, with HTTP `status`, means.
fn classify(
    status: u16,
    retry_after: Option<i64>,
    body: &[u8],
    now: Timestamp,
) -> Result<Answer, Refusal> {
    let error = || serde_json::from_slice::<ErrorBody>(body).unwrap_or_default();
    match status {
        200..=299 => serde_json::from_slice(body)
            .map(Answer::Found)
            .map_err(|error| {
                Refusal::Error(IntegrationProblem::failed(format!(
                    "Notion answered something unexpected: {error}"
                )))
            }),
        401 => Err(Refusal::Unauthorized),
        403 | 404 => Ok(Answer::NoAccess(error().message)),
        // `rate_limited`, or `service_overload` (529): to retry the same way
        429 | 529 => {
            let wait = retry_after
                .or_else(|| error().additional_data?.retry_after?.trim().parse().ok())
                .filter(|seconds| *seconds > 0)
                .map_or(DEFAULT_RATE_LIMIT_WAIT, SignedDuration::from_secs);
            Err(Refusal::Error(IntegrationProblem::RateLimited {
                reset_at: now.checked_add(wait).unwrap_or(Timestamp::MAX),
            }))
        }
        500..=599 => {
            log::warn!("Notion failed to answer: HTTP {status}");
            Err(Refusal::Error(IntegrationProblem::Offline))
        }
        _ => {
            let error = error();
            Err(Refusal::Error(IntegrationProblem::failed(format!(
                "Notion answered with HTTP {status}{}: {}",
                if error.code.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", error.code)
                },
                error.message
            ))))
        }
    }
}

/// A user, as `users/me` tells: the creator of a personal access token, or for other tokens, a bot (owned by a user,
/// or by its workspace).
#[derive(Deserialize)]
struct RawUser {
    id: String,
    name: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    person: Option<RawPerson>,
    bot: Option<RawBot>,
}

#[derive(Deserialize)]
struct RawPerson {
    email: Option<String>,
}

#[derive(Deserialize)]
struct RawBot {
    owner: Option<RawOwner>,
    workspace_name: Option<String>,
}

#[derive(Deserialize)]
struct RawOwner {
    user: Option<Box<RawUser>>,
}

/// Whose token it is, from what `users/me` answered: the person behind it, if Notion tells.
fn account(answer: Answer) -> Result<NotionAccount, IntegrationProblem> {
    let unknown = || IntegrationProblem::failed("Notion didn't tell who the token belongs to");
    let Answer::Found(value) = answer else {
        return Err(unknown());
    };
    let RawUser {
        id,
        name,
        kind,
        person,
        bot,
    } = serde_json::from_value(value).map_err(|_| unknown())?;
    let workspace_name = bot.as_ref().and_then(|bot| bot.workspace_name.clone());
    // A bot owned by a user: that user's
    let owner = bot
        .and_then(|bot| bot.owner?.user)
        .filter(|_| kind.as_deref() == Some("bot"));
    let (user_id, name, person) = match owner {
        Some(owner) => (owner.id, owner.name, owner.person),
        None => (id, name, person),
    };
    Ok(NotionAccount {
        user_id,
        name: name.filter(|name| !name.is_empty()),
        email: person.and_then(|person| person.email),
        workspace_name,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::{tickets::TicketsOf, *};
    use crate::{
        notion::chantiers::tests::{database, page_json, schema_json, SOURCE},
        secrets::FakeSecrets,
        testing::{ok, FakeServer, Response},
    };

    const NOW: i64 = 1_791_000_000;

    fn now() -> Timestamp {
        Timestamp::from_second(NOW).unwrap()
    }

    fn person() -> Value {
        json!({
            "object": "user", "id": "u1", "name": "Pierre-Yves", "avatar_url": null,
            "type": "person", "person": { "email": "py@example.org" },
        })
    }

    fn me() -> Response {
        ok(person().to_string())
    }

    fn unauthorized() -> Response {
        (
            401,
            Vec::new(),
            r#"{"object":"error","status":401,"code":"unauthorized","message":"API token is invalid."}"#.into(),
        )
    }

    #[tokio::test]
    async fn tells_who_a_token_belongs_to() {
        let server = FakeServer::serve(vec![me()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();

        assert_eq!(
            notion.account_of("ntn_t").await,
            Ok(NotionAccount {
                user_id: "u1".into(),
                name: Some("Pierre-Yves".into()),
                email: Some("py@example.org".into()),
                workspace_name: None,
            })
        );
        let request = &server.requests()[0];
        assert_eq!(
            (request.method.as_str(), request.path.as_str()),
            ("GET", "/users/me")
        );
        assert_eq!(request.header("authorization"), Some("Bearer ntn_t"));
        assert_eq!(request.header("notion-version"), Some(API_VERSION));
    }

    #[tokio::test]
    async fn a_refused_token_is_told_apart() {
        let server = FakeServer::serve(vec![unauthorized()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        assert_eq!(
            notion.account_of("ntn_expired").await,
            Err(IntegrationProblem::TokenRefused)
        );
    }

    #[tokio::test]
    async fn reads_a_workspace_token_from_the_keychain_once() {
        let server = FakeServer::serve(vec![me(), me()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_kept");

        notion.account(&secrets, "w1").await.unwrap();
        notion.account(&secrets, "w1").await.unwrap();
        assert_eq!(secrets.reads(), 1);
        assert_eq!(
            server.authorizations(),
            ["Bearer ntn_kept", "Bearer ntn_kept"]
        );
    }

    #[tokio::test]
    async fn reads_the_keychain_again_once_notion_refuses_a_known_token() {
        let server = FakeServer::serve(vec![me(), unauthorized(), me()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_old");

        notion.account(&secrets, "w1").await.unwrap();
        // Replaced in the Keychain meanwhile, e.g. by another todai
        secrets.set("w1", "ntn_new").await.unwrap();
        notion.account(&secrets, "w1").await.unwrap();
        assert_eq!(
            server.authorizations(),
            ["Bearer ntn_old", "Bearer ntn_old", "Bearer ntn_new"]
        );
    }

    #[tokio::test]
    async fn a_token_refused_fresh_from_the_keychain_needs_the_user() {
        let server = FakeServer::serve(vec![unauthorized()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_expired");
        assert_eq!(
            notion.account(&secrets, "w1").await,
            Err(IntegrationProblem::TokenRefused)
        );
        assert_eq!(server.requests().len(), 1);
    }

    #[tokio::test]
    async fn a_token_missing_from_the_keychain_needs_the_user() {
        let server = FakeServer::serve(Vec::new());
        let notion = Notion::with_endpoint(&server.url).unwrap();
        assert_eq!(
            notion.account(&FakeSecrets::default(), "w1").await,
            Err(IntegrationProblem::TokenMissing)
        );
        assert!(server.requests().is_empty());
    }

    #[tokio::test]
    async fn remembered_and_forgotten_tokens() {
        let server = FakeServer::serve(vec![me()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::default();

        notion.remember_token("w1", "ntn_just_kept");
        notion.account(&secrets, "w1").await.unwrap();
        assert_eq!(secrets.reads(), 0);
        notion.forget("w1");
        assert_eq!(
            notion.account(&secrets, "w1").await,
            Err(IntegrationProblem::TokenMissing)
        );
    }

    #[tokio::test]
    async fn waits_for_the_rate_limit_to_reset_without_asking_notion() {
        let server = FakeServer::serve(vec![(
            429,
            vec![("retry-after", "600".into())],
            r#"{"object":"error","status":429,"code":"rate_limited","message":"Slow down."}"#
                .into(),
        )]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");

        let first = notion.account(&secrets, "w1").await;
        assert!(matches!(first, Err(IntegrationProblem::RateLimited { .. })));
        assert_eq!(notion.account(&secrets, "w1").await, first);
        assert_eq!(server.requests().len(), 1);
    }

    #[tokio::test]
    async fn an_unreachable_notion_is_offline() {
        let notion = Notion::with_endpoint(&FakeServer::unreachable_url()).unwrap();
        assert_eq!(
            notion.account_of("ntn_t").await,
            Err(IntegrationProblem::Offline)
        );
    }

    fn not_found() -> Response {
        (
            404,
            Vec::new(),
            r#"{"object":"error","status":404,"code":"object_not_found","message":"Could not find page."}"#.into(),
        )
    }

    #[tokio::test]
    async fn fetches_pages_with_their_database_s_schema_once() {
        use crate::notion::snapshot::{
            tests::{ticket_json, tickets_schema_json, ID},
            StatusGroup,
        };
        let other = {
            let mut page = ticket_json();
            page["properties"]["Status"]["status"]["id"] = json!("opt-done");
            page["properties"]["Status"]["status"]["name"] = json!("Done");
            page
        };
        let server = FakeServer::serve(vec![
            ok(ticket_json().to_string()),
            ok(tickets_schema_json().to_string()),
            ok(other.to_string()),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let refs = [
            NotionRef { id: ID.into() },
            NotionRef {
                id: "00000000000000000000000000000001".into(),
            },
        ];

        let results = notion
            .fetch_items(&secrets, "w1", &refs, None)
            .await
            .unwrap();
        let [ItemResult::Found(first), ItemResult::Found(second)] = &results[..] else {
            panic!("{results:?}");
        };
        let LinkSnapshot::NotionPage(page) = &first.snapshot else {
            panic!("{first:?}");
        };
        assert_eq!(
            page.status.as_ref().unwrap().group,
            Some(StatusGroup::InProgress)
        );
        assert_eq!(
            page.database.as_ref().unwrap().title.as_deref(),
            Some("Tickets")
        );
        assert!(!page.is_settled());
        assert_eq!(first.link.label, "Add links metadata to todos");
        let LinkSnapshot::NotionPage(page) = &second.snapshot else {
            panic!("{second:?}");
        };
        assert_eq!(
            page.status.as_ref().unwrap().group,
            Some(StatusGroup::Complete)
        );
        assert!(page.is_settled());
        let paths: Vec<String> = server.requests().iter().map(|r| r.path.clone()).collect();
        assert_eq!(
            paths,
            [
                format!("/pages/{ID}"),
                "/data_sources/ds1".to_string(),
                "/pages/00000000000000000000000000000001".to_string()
            ]
        );
    }

    #[tokio::test]
    async fn a_missing_page_may_be_a_database_or_out_of_reach() {
        let not_a_page = (
            400,
            Vec::new(),
            r#"{"code":"validation_error","message":"It is a database, not a page."}"#.to_string(),
        );
        let database = json!({ "object": "database", "id": "x", "title": [{ "plain_text": "Tickets" }],
            "last_edited_time": "2026-10-14T08:00:00.000Z", "in_trash": false });
        let server = FakeServer::serve(vec![
            not_a_page,
            ok(database.to_string()),
            not_found(),
            ok(database.to_string()),
            not_found(),
            not_found(),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let refs = [
            "2b7c9d0e1f2a43b5c6d7e8f9a0b1c2d3",
            "2b7c9d0e1f2a43b5c6d7e8f9a0b1c2d4",
            "00000000000000000000000000000002",
        ]
        .map(|id| NotionRef { id: id.into() });

        let results = notion
            .fetch_items(&secrets, "w1", &refs, None)
            .await
            .unwrap();
        for result in &results[..2] {
            assert!(matches!(
                result,
                ItemResult::Found(item) if matches!(&item.snapshot, LinkSnapshot::NotionDatabase(db) if db.title == "Tickets")
            ));
        }
        assert_eq!(results[2], ItemResult::NoAccess);
    }

    #[tokio::test]
    async fn fetching_stops_at_the_first_problem() {
        let server = FakeServer::serve(vec![unauthorized()]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_expired");
        assert_eq!(
            notion
                .fetch_items(
                    &secrets,
                    "w1",
                    &[NotionRef {
                        id: "00000000000000000000000000000002".into()
                    }],
                    None,
                )
                .await,
            Err(IntegrationProblem::TokenRefused)
        );
    }

    /// A group of results, before the one at `next` if there's one.
    fn group(results: Vec<Value>, next: Option<&str>) -> Response {
        ok(json!({
            "object": "list", "results": results, "has_more": next.is_some(), "next_cursor": next,
            "request_status": { "type": "complete" },
        })
        .to_string())
    }

    /// A page whose ID ends with `n`.
    fn page(n: u32) -> Value {
        page_json(&format!("0b7c1f7a-2f0e-4a57-9d6c-3f1f{n:08x}"))
    }

    #[tokio::test]
    async fn reads_all_the_groups_of_a_database_s_pages() {
        let server = FakeServer::serve(vec![
            ok(schema_json().to_string()),
            group(vec![page(1), page(2)], Some("next")),
            group(vec![page(3)], None),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let progress = Mutex::new(Vec::new());
        let found = notion
            .fetch_chantiers(&secrets, "w1", &database(), None, |count| {
                lock(&progress).push(count);
            })
            .await
            .unwrap()
            .unwrap();
        assert_eq!((found.pages.len(), found.is_complete), (3, true));
        assert_eq!(found.schema.title, "Chantiers");
        assert_eq!(*lock(&progress), [2, 3]);

        let requests = server.requests();
        assert_eq!(
            (requests[0].method.as_str(), &*requests[0].path),
            ("GET", &*format!("/data_sources/{SOURCE}"))
        );
        let columns = ["title", "aB%3Fz", "ty", "le", "du", "co"]
            .map(|id| format!("filter_properties={id}"))
            .join("&");
        let sorts = json!([{ "timestamp": "created_time", "direction": "ascending" }]);
        for (request, body) in requests[1..].iter().zip([
            json!({ "page_size": 100, "sorts": sorts }),
            json!({ "page_size": 100, "sorts": sorts, "start_cursor": "next" }),
        ]) {
            assert_eq!(request.method, "POST");
            assert_eq!(
                request.path,
                format!("/data_sources/{SOURCE}/query?{columns}")
            );
            assert_eq!(serde_json::from_str::<Value>(&request.body).unwrap(), body);
            assert_eq!(request.header("notion-version"), Some(API_VERSION));
        }
    }

    #[tokio::test]
    async fn only_asks_for_the_pages_edited_since() {
        let server = FakeServer::serve(vec![ok(schema_json().to_string()), group(vec![], None)]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let found = notion
            .fetch_chantiers(&secrets, "w1", &database(), Some(now()), |_| {})
            .await;
        assert!(found.unwrap().unwrap().is_complete);
        let body: Value = serde_json::from_str(&server.requests()[1].body).unwrap();
        assert_eq!(
            body["filter"],
            json!({
                "timestamp": "last_edited_time",
                "last_edited_time": { "on_or_after": now().to_string() },
            })
        );
    }

    #[tokio::test]
    async fn tells_when_pages_are_missing() {
        let cut = ok(json!({
            "results": [page(1)], "has_more": false, "next_cursor": null,
            "request_status": { "type": "incomplete", "incomplete_reason": "query_result_limit_reached" },
        })
        .to_string());
        let without_cursor = json!({ "results": [page(1)], "has_more": true, "next_cursor": null });
        let unreadable = group(vec![page(1), json!({ "object": "page", "id": "x" })], None);
        for answer in [cut, ok(without_cursor.to_string()), unreadable] {
            let server = FakeServer::serve(vec![ok(schema_json().to_string()), answer]);
            let notion = Notion::with_endpoint(&server.url).unwrap();
            let secrets = FakeSecrets::with("w1", "ntn_t");
            let found = notion
                .fetch_chantiers(&secrets, "w1", &database(), None, |_| {})
                .await
                .unwrap()
                .unwrap();
            assert_eq!((found.pages.len(), found.is_complete), (1, false));
        }
    }

    #[tokio::test]
    async fn reads_all_the_sprints_of_a_database() {
        use crate::notion::sprints::tests as fixtures;
        let server = FakeServer::serve(vec![
            ok(fixtures::schema_json().to_string()),
            group(
                vec![fixtures::sprint_json(1, "2026-12-07", "2026-12-18")],
                Some("next"),
            ),
            group(
                vec![fixtures::sprint_json(2, "2026-12-21", "2027-01-01")],
                None,
            ),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let setup = fixtures::setup();
        let answer = notion.fetch_sprints(&secrets, "w1", &setup).await.unwrap();
        let SprintsAnswer::Found { pages, is_complete } = answer else {
            panic!("{answer:?}");
        };
        assert!(is_complete);
        let titles: Vec<&str> = pages.iter().map(|page| &*page.title).collect();
        assert_eq!(titles, ["Sprint 1", "Sprint 2"]);
        let requests = server.requests();
        assert_eq!(
            requests[1].path,
            format!(
                "/data_sources/{}/query?filter_properties=title&filter_properties=sT%3Aa&filter_properties=eN%3Fd",
                fixtures::SPRINTS
            )
        );
    }

    #[tokio::test]
    async fn sprints_stopped_halfway_without_a_column_or_out_of_reach_are_told_apart() {
        use crate::notion::sprints::tests as fixtures;
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let ask = async |responses: Vec<Response>| {
            let server = FakeServer::serve(responses);
            let notion = Notion::with_endpoint(&server.url).unwrap();
            let setup = fixtures::setup();
            notion.fetch_sprints(&secrets, "w1", &setup).await
        };
        let not_found = || (404, Vec::new(), r#"{"object":"error"}"#.to_string());
        let page = fixtures::sprint_json(1, "2026-12-07", "2026-12-18");
        assert_eq!(
            ask(vec![
                ok(fixtures::schema_json().to_string()),
                group(vec![page], Some("next")),
                (503, Vec::new(), String::new()),
            ])
            .await,
            Err(IntegrationProblem::Offline)
        );
        assert_eq!(ask(vec![not_found()]).await, Ok(SprintsAnswer::NoAccess));
        let mut schema = fixtures::schema_json();
        schema["properties"].as_object_mut().unwrap().remove("End");
        assert_eq!(
            ask(vec![ok(schema.to_string())]).await,
            Ok(SprintsAnswer::MissingColumns(vec!["End".into()]))
        );
    }

    fn of(page_id: &PageId, edited_since: Option<Timestamp>) -> AskedTickets<'_> {
        AskedTickets {
            of: TicketsOf::Chantier {
                page_id,
                edited_since,
            },
            sprints: None,
            teams: &[],
            needed_team: None,
        }
    }

    #[tokio::test]
    async fn reads_the_tickets_of_a_chantier_with_what_their_links_show() {
        use crate::notion::tickets::tests as fixtures;
        let server = FakeServer::serve(vec![
            ok(fixtures::schema_json().to_string()),
            group(vec![fixtures::ticket_json(1, &[7])], Some("next")),
            group(vec![fixtures::ticket_json(2, &[])], None),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let (setup, chantier) = (fixtures::setup(), fixtures::chantier_id(1));
        let answer = notion
            .fetch_tickets(&secrets, "w1", &setup, of(&chantier, Some(now())), |_| {})
            .await
            .unwrap();
        let TicketsAnswer::Found {
            tickets,
            statuses,
            is_complete,
            problem: None,
        } = answer
        else {
            panic!("{answer:?}");
        };
        assert!(is_complete);
        let titles: Vec<&str> = tickets.iter().map(|ticket| &*ticket.page.title).collect();
        assert_eq!(titles, ["Ticket 1", "Ticket 2"]);
        let statuses: Vec<&str> = statuses.iter().map(|status| &*status.name).collect();
        assert_eq!(statuses, ["To do", "Doing", "Released", "Dropped"]);
        let LinkSnapshot::NotionPage(page) = &tickets[0].item.snapshot else {
            panic!("{tickets:?}");
        };
        // Those of the picked column only
        assert_eq!(page.assignees, ["Ada"]);
        let synced = page.synced.as_ref().unwrap();
        assert_eq!(synced.person_ids, ["u1", "u2"]);
        assert_eq!((synced.weight, synced.has_progress), (Some(3), true));
        assert_eq!(page.label().as_deref(), Some("TIC-1"));
        let database = page.database.as_ref().unwrap();
        assert_eq!(database.title.as_deref(), Some("Tickets"));
        let body: Value = serde_json::from_str(&server.requests()[2].body).unwrap();
        assert_eq!(body["start_cursor"], json!("next"));
        assert_eq!(
            body["filter"],
            json!({ "and": [
                { "property": "rL%3Dt", "relation": { "contains": chantier.as_str() } },
                { "timestamp": "last_edited_time",
                    "last_edited_time": { "on_or_after": now().to_string() } },
            ]})
        );
    }

    #[tokio::test]
    async fn a_ticket_database_without_a_picked_column_or_out_of_reach_gives_no_tickets() {
        use crate::notion::tickets::tests as fixtures;
        let mut schema = fixtures::schema_json();
        schema["properties"]
            .as_object_mut()
            .unwrap()
            .remove("Status");
        for (answer, expected) in [
            (
                ok(schema.to_string()),
                TicketsAnswer::MissingColumns(vec!["Status".into()]),
            ),
            (not_found(), TicketsAnswer::NoAccess),
        ] {
            let server = FakeServer::serve(vec![answer]);
            let notion = Notion::with_endpoint(&server.url).unwrap();
            let secrets = FakeSecrets::with("w1", "ntn_t");
            let (setup, chantier) = (fixtures::setup(), fixtures::chantier_id(1));
            let found = notion.fetch_tickets(&secrets, "w1", &setup, of(&chantier, None), |_| {});
            assert_eq!(found.await.unwrap(), expected);
        }
    }

    #[tokio::test]
    async fn a_page_asked_alone_tells_its_ticket_in_the_picked_database_only() {
        use crate::notion::tickets::tests as fixtures;
        let mut elsewhere = fixtures::ticket_json(2, &[]);
        elsewhere["parent"] = json!({ "type": "workspace", "workspace": true });
        let server = FakeServer::serve(vec![
            ok(fixtures::ticket_json(1, &[]).to_string()),
            ok(fixtures::schema_json().to_string()),
            ok(elsewhere.to_string()),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let refs = [1, 2].map(|n| NotionRef {
            id: fixtures::ticket_id(n).as_str().into(),
        });
        let setup = fixtures::setup();
        let results = notion.fetch_items(&secrets, "w1", &refs, Some(&setup));
        let results = results.await.unwrap();
        let [ItemResult::Found(first), ItemResult::Found(second)] = &results[..] else {
            panic!("{results:?}");
        };
        assert_eq!(first.ticket.as_ref().unwrap().title, "Ticket 1");
        assert_eq!(second.ticket, None);
    }

    #[tokio::test]
    async fn reads_the_pull_requests_of_a_hundred_tickets_at_once() {
        use crate::notion::tickets::tests as fixtures;
        let server = FakeServer::serve(vec![
            ok(fixtures::schema_json().to_string()),
            group(vec![fixtures::pull_json(7, &[1])], Some("next")),
            group(vec![fixtures::pull_json(8, &[2])], None),
            group(vec![], None),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let of: Vec<PageId> = (1..=101).map(fixtures::ticket_id).collect();
        let setup = fixtures::setup();
        let found = notion.fetch_pull_requests(&secrets, "w1", &setup, &of);
        let found = found.await.unwrap();
        let found = found.unwrap();
        assert!(found.is_complete);
        let urls: Vec<_> = found.pages.iter().map(|page| page.url.clone()).collect();
        assert_eq!(urls, [7, 8].map(|n| Some(fixtures::pull_url(n))));
        let requests = server.requests();
        let path = format!("/data_sources/{}/query?", fixtures::PULLS);
        let asked = |n: usize| {
            assert_eq!(
                requests[n].path.trim_end_matches('?'),
                path.trim_end_matches('?')
            );
            let body: Value = serde_json::from_str(&requests[n].body).unwrap();
            body["filter"]["or"].as_array().unwrap().clone()
        };
        assert_eq!(
            (asked(1).len(), asked(2).len(), asked(3).len()),
            (100, 100, 1)
        );
        assert_eq!(
            asked(3)[0],
            json!({ "property": "bA%3Ec",
                "relation": { "contains": fixtures::ticket_id(101).as_str() } })
        );
    }

    #[tokio::test]
    async fn stops_reading_a_database_that_never_ends() {
        let server = FakeServer::answering(MAX_PAGE_GROUPS + 1, |request| {
            if request.method == "GET" {
                ok(schema_json().to_string())
            } else {
                group(vec![page(1)], Some("again"))
            }
        });
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        let found = notion
            .fetch_chantiers(&secrets, "w1", &database(), None, |_| {})
            .await
            .unwrap()
            .unwrap();
        assert!(!found.is_complete);
        assert_eq!(server.requests().len(), MAX_PAGE_GROUPS + 1);
    }

    #[tokio::test]
    async fn a_database_out_of_reach_or_a_problem_gives_no_pages() {
        let secrets = FakeSecrets::with("w1", "ntn_t");
        for answers in [
            vec![not_found()],
            vec![ok(schema_json().to_string()), not_found()],
        ] {
            let server = FakeServer::serve(answers);
            let notion = Notion::with_endpoint(&server.url).unwrap();
            let found = notion
                .fetch_chantiers(&secrets, "w1", &database(), None, |_| {})
                .await;
            assert_eq!(found, Ok(None));
        }

        // Rather than only the first pages
        let server = FakeServer::serve(vec![
            ok(schema_json().to_string()),
            group(vec![page(1)], Some("next")),
            (502, Vec::new(), String::new()),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let found = notion
            .fetch_chantiers(&secrets, "w1", &database(), None, |_| {})
            .await;
        assert_eq!(found, Err(IntegrationProblem::Offline));
    }

    #[tokio::test]
    async fn finds_the_databases_of_the_token() {
        let trashed = {
            let mut database = schema_json();
            database["in_trash"] = json!(true);
            database
        };
        let server = FakeServer::serve(vec![
            group(vec![trashed, schema_json()], Some("next")),
            group(vec![schema_json()], None),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with("w1", "ntn_t");
        for (text, is_complete) in [("", false), (" chant ", true)] {
            let found = notion.find_databases(&secrets, "w1", text).await.unwrap();
            assert_eq!(found.is_complete, is_complete);
            assert_eq!(found.databases.len(), 1);
            assert_eq!(found.databases[0].title, "Chantiers");
        }
        let bodies: Vec<Value> = server
            .requests()
            .iter()
            .map(|request| {
                assert_eq!((&*request.method, &*request.path), ("POST", "/search"));
                serde_json::from_str(&request.body).unwrap()
            })
            .collect();
        let filter = json!({ "property": "object", "value": "data_source" });
        assert_eq!(
            (&bodies[0]["filter"], &bodies[1]["filter"]),
            (&filter, &filter)
        );
        assert_eq!(
            (bodies[0].get("query"), &bodies[1]["query"]),
            (None, &json!("chant"))
        );
    }

    #[test]
    fn the_id_of_a_column_cannot_change_what_is_asked() {
        assert_eq!(as_written("aB%3Fz"), "aB%3Fz");
        assert_eq!(as_written("a&b=c#d/é"), "a%26b%3Dc%23d%2F%C3%A9");
    }

    /// The database of chantiers titled `title` that the token of the workspace `workspace_id` can read on notion.com,
    /// with the first column of each kind.
    pub(crate) async fn real_database(
        notion: &Notion,
        secrets: &impl SecretStore,
        workspace_id: &str,
        title: &str,
    ) -> NotionDatabase {
        use crate::notion::snapshot::{ColumnKind, DataColumnKind};

        let found = notion.find_databases(secrets, workspace_id, title).await;
        let found = found.unwrap();
        let source = found.databases.iter().find(|found| found.title == title);
        let source = source.expect("the database").data_source_id.clone();
        let schema = notion
            .fresh_schema(secrets, workspace_id, source.as_str())
            .await
            .unwrap()
            .unwrap();
        // The first column of each kind
        let choice = |kinds: &[ColumnKind], hint: &str| {
            let mut columns = schema.columns.iter().filter(|c| kinds.contains(&c.kind));
            let column = columns.find(|c| c.name.to_lowercase().contains(hint));
            column.map(|c| json!({ "id": c.property_id, "name": c.name }))
        };
        let data = |kind: DataColumnKind| {
            let columns: Vec<Value> = schema
                .data_columns
                .iter()
                .filter(|c| c.kind == kind)
                .map(|c| json!({ "id": c.property_id, "name": c.name }))
                .collect();
            println!("{} columns of kind {kind:?}", columns.len());
            columns
        };
        let single = [ColumnKind::Status, ColumnKind::Select];
        let status = choice(&single, "stat").expect("a status column");
        let kind = choice(&[ColumnKind::Select, ColumnKind::MultiSelect], "type");
        let (people, dates) = (data(DataColumnKind::People), data(DataColumnKind::Date));
        let numbers = data(DataColumnKind::Number);
        let is_of_tickets = |column: &&Value| {
            let name = column["name"].as_str().unwrap_or_default();
            name.to_lowercase().contains("ticket")
        };
        let count = numbers.iter().find(is_of_tickets).or(numbers.first());
        serde_json::from_value(json!({
            "dataSourceId": source, "title": title, "statusColumn": status, "typeColumn": kind,
            "leadColumn": people.first(), "dueColumn": dates.first(), "ticketCountColumn": count,
            "finishedOptions": [{ "id": "none", "name": "None" }],
        }))
        .unwrap()
    }

    /// Reads the tickets and the pull requests of the chantier `TODAI_TEST_NOTION_CHANTIER` (the ID of its page) with
    /// the suggested setup, and tells how many there are, but nothing of what they are.
    #[tokio::test]
    #[ignore = "reads a database of notion.com with a token of the user's login keychain"]
    async fn real_notion_gives_the_tickets_of_a_chantier() {
        use crate::{
            notion::{setup, KEYCHAIN_SERVICE},
            secrets::Keychain,
        };

        let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
        let workspace_id = variable("TODAI_TEST_NOTION_WORKSPACE");
        let title = variable("TODAI_TEST_NOTION_DATABASE");
        let chantier = PageId::try_from(variable("TODAI_TEST_NOTION_CHANTIER")).unwrap();
        let keychain = Keychain::new(KEYCHAIN_SERVICE);
        let notion = Notion::new().unwrap();
        let database = real_database(&notion, &keychain, &workspace_id, &title).await;
        let schema = notion
            .fresh_schema(&keychain, &workspace_id, database.data_source_id.as_str())
            .await
            .unwrap()
            .unwrap();
        let found = setup::ticket_databases(&schema, &database).remove(0);
        let schema = notion
            .fresh_schema(&keychain, &workspace_id, found.data_source_id.as_str())
            .await
            .unwrap()
            .unwrap();
        let columns = setup::ticket_columns(schema, &found, &database, None, None);
        println!("Suggested: {:?}", columns.suggested);
        let tickets = columns.confirmed(&found.data_source_id).unwrap();

        let start = Instant::now();
        let answer = notion
            .fetch_tickets(
                &keychain,
                &workspace_id,
                &tickets,
                of(&chantier, None),
                |_| {},
            )
            .await
            .unwrap();
        let TicketsAnswer::Found {
            tickets: found,
            is_complete,
            problem: None,
            ..
        } = answer
        else {
            panic!("{answer:?}");
        };
        let with = |has: fn(&FetchedTicket) -> bool| found.iter().filter(|it| has(it)).count();
        println!(
            "{} tickets in {:?}, complete: {is_complete}; finished {}, started {}, with people {}, a weight {}, \
             a pull request {}, in another chantier too {}",
            found.len(),
            start.elapsed(),
            with(|it| it.page.is_finished),
            with(|it| it.page.is_started == Some(true)),
            with(|it| !it.page.people.is_empty()),
            with(|it| it.page.weight.is_some()),
            with(|it| it.page.pull_requests.iter().any(|it| !it.ids.is_empty())),
            with(|it| it.page.chantiers.ids.len() > 1),
        );
        let ids: Vec<PageId> = found.iter().map(|it| it.page.page_id.clone()).collect();
        let start = Instant::now();
        let pulls = notion
            .fetch_pull_requests(&keychain, &workspace_id, &tickets, &ids)
            .await
            .unwrap();
        let pulls = pulls.unwrap();
        println!(
            "{} pull requests in {:?}, complete: {}; with an address {}",
            pulls.pages.len(),
            start.elapsed(),
            pulls.is_complete,
            pulls.pages.iter().filter(|it| it.url.is_some()).count()
        );
        assert!(!found.is_empty());
    }

    /// Reads a database of the user's with the token of one of their workspaces, and only tells how many pages have
    /// each value. To run with the workspace's ID and the database's title in `TODAI_TEST_NOTION_WORKSPACE` and
    /// `TODAI_TEST_NOTION_DATABASE`.
    #[tokio::test]
    #[ignore = "reads a database of notion.com with a token of the user's login keychain"]
    async fn real_notion_gives_the_pages_of_a_database() {
        use crate::{notion::KEYCHAIN_SERVICE, secrets::Keychain};

        let variable = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("Set {name}"));
        let workspace_id = variable("TODAI_TEST_NOTION_WORKSPACE");
        let title = variable("TODAI_TEST_NOTION_DATABASE");
        let keychain = Keychain::new(KEYCHAIN_SERVICE);
        let notion = Notion::new().unwrap();

        let start = Instant::now();
        let found = notion
            .find_databases(&keychain, &workspace_id, &title)
            .await;
        let found = found.unwrap();
        println!(
            "{} databases in {:?}, complete: {}",
            found.databases.len(),
            start.elapsed(),
            found.is_complete
        );
        let database = real_database(&notion, &keychain, &workspace_id, &title).await;
        let source = database.data_source_id.clone();
        let start = Instant::now();
        let found = notion
            .fetch_chantiers(&keychain, &workspace_id, &database, None, |_| {})
            .await
            .unwrap()
            .unwrap();
        let with = |has: fn(&chantiers::ChantierPage) -> bool| {
            found.pages.iter().filter(|page| has(page)).count()
        };
        println!(
                "{} pages in {:?}, complete: {}; with a title {}, a status {}, a type {}, a lead {} (named {}), \
                 a due day {}, a number {}",
                found.pages.len(),
                start.elapsed(),
                found.is_complete,
                with(|page| !page.title.is_empty()),
                with(|page| page.status.is_some()),
                with(|page| !page.types.is_empty()),
                with(|page| !page.leads.is_empty()),
                with(|page| page.leads.iter().any(|lead| lead.name.is_some())),
                with(|page| page.due_day.is_some()),
                with(|page| page.ticket_count.is_some()),
            );
        assert!(!found.pages.is_empty());

        let newest = found.pages.iter().map(|page| page.last_edited_at).max();
        let start = Instant::now();
        let recent = notion
            .fetch_chantiers(&keychain, &workspace_id, &database, newest, |_| {})
            .await
            .unwrap()
            .unwrap();
        println!(
            "{} last edited in {:?}",
            recent.pages.len(),
            start.elapsed()
        );
        assert!((1..found.pages.len()).contains(&recent.pages.len()));

        // A column that was deleted
        let query = chantiers::pages_query(newest, None);
        let request = Request::Query {
            data_source_id: &source,
            columns: &["title", "gone"],
            query: &query,
        };
        let refused = notion.ask(&keychain, &workspace_id, request).await;
        assert!(
            matches!(refused, Err(IntegrationProblem::Failed { .. })),
            "Notion answers without the column"
        );
    }

    #[test]
    fn classify_tells_what_notion_answered() {
        let classified =
            |status, retry_after, body: &str| classify(status, retry_after, body.as_bytes(), now());
        let in_a_minute = IntegrationProblem::RateLimited {
            reset_at: now().checked_add(DEFAULT_RATE_LIMIT_WAIT).unwrap(),
        };

        assert_eq!(
            classified(200, None, r#"{"object":"user"}"#),
            Ok(Answer::Found(json!({ "object": "user" })))
        );
        assert_eq!(classified(401, None, ""), Err(Refusal::Unauthorized));
        assert_eq!(
            classified(
                404,
                None,
                r#"{"code":"object_not_found","message":"Could not find page."}"#
            ),
            Ok(Answer::NoAccess("Could not find page.".into()))
        );
        assert_eq!(
            classified(
                403,
                None,
                r#"{"code":"restricted_resource","message":"Nope."}"#
            ),
            Ok(Answer::NoAccess("Nope.".into()))
        );
        assert_eq!(
            classified(429, Some(30), "{}"),
            Err(Refusal::Error(IntegrationProblem::RateLimited {
                reset_at: now().checked_add(SignedDuration::from_secs(30)).unwrap()
            }))
        );
        assert_eq!(
            classified(
                529,
                None,
                r#"{"code":"service_overload","additional_data":{"retry_after":"12"}}"#
            ),
            Err(Refusal::Error(IntegrationProblem::RateLimited {
                reset_at: now().checked_add(SignedDuration::from_secs(12)).unwrap()
            }))
        );
        assert_eq!(
            classified(429, None, "not json"),
            Err(Refusal::Error(in_a_minute))
        );
        assert_eq!(
            classified(502, None, "<html>Bad gateway</html>"),
            Err(Refusal::Error(IntegrationProblem::Offline))
        );
        assert!(matches!(
            classified(400, None, r#"{"code":"validation_error","message":"Bad path."}"#),
            Err(Refusal::Error(IntegrationProblem::Failed { message }))
                if message == "Notion answered with HTTP 400 (validation_error): Bad path."
        ));
        assert!(matches!(
            classified(200, None, "not json"),
            Err(Refusal::Error(IntegrationProblem::Failed { .. }))
        ));
    }

    #[test]
    fn the_account_is_the_person_behind_the_token() {
        let bot_of_a_user = json!({
            "object": "user", "id": "b1", "name": "todai", "type": "bot",
            "bot": {
                "owner": { "type": "user", "user": {
                    "object": "user", "id": "u1", "name": "Pierre-Yves", "type": "person",
                    "person": { "email": "py@example.org" },
                }},
                "workspace_id": "nw1", "workspace_name": "Acme",
            },
        });
        assert_eq!(
            account(Answer::Found(bot_of_a_user)),
            Ok(NotionAccount {
                user_id: "u1".into(),
                name: Some("Pierre-Yves".into()),
                email: Some("py@example.org".into()),
                workspace_name: Some("Acme".into()),
            })
        );
        let bot_of_a_workspace = json!({
            "object": "user", "id": "b2", "name": "Acme sync", "type": "bot",
            "bot": { "owner": { "type": "workspace", "workspace": true }, "workspace_name": "Acme" },
        });
        assert_eq!(
            account(Answer::Found(bot_of_a_workspace)),
            Ok(NotionAccount {
                user_id: "b2".into(),
                name: Some("Acme sync".into()),
                email: None,
                workspace_name: Some("Acme".into()),
            })
        );
        assert!(account(Answer::Found(json!({ "object": "list" }))).is_err());
        assert!(account(Answer::NoAccess("Nope.".into())).is_err());
    }
}
