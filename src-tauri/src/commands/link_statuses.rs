//! What their providers tell about the items linked to tickets (GitHub's pull requests and issues), fetched through the
//! active workspace's connection to each, and stored with each link.

use std::collections::{BTreeMap, HashMap, HashSet};

use jiff::Timestamp;
use rusqlite::{named_params, params_from_iter, Connection};
use serde::Serialize;
use tauri::State;

use crate::{
    commands::{
        links::link_not_found,
        sprints::{day_at, today},
        synced_tickets::{is_live, PullRequests, TicketSync},
        ticket_places::Places,
        ticket_sync::ask_pull_requests,
        tickets::{Me, TicketFilter},
    },
    database::models::{DbTicketLink, DbTimestamp, DbWorkspace},
    errors::{Result, TodaiError},
    gh::GhFinder,
    github::{GitHub, TokenSource},
    integrations::{IntegrationProblem, Provider},
    links::{
        self,
        snapshot::{FetchedItem, ItemResult, LinkSnapshot},
        FetchError, GitHubRef, LinkRef, NotionRef, ParsedLink,
    },
    models::{core::TicketScope, integrations::TicketLink},
    notion::{rules, setup, tickets::FetchedTicket, Notion},
    secrets::{Keychain, SecretStore},
    state::AppState,
    team::files::NotionTickets,
    workspaces,
};

/// How long an open item's status is shown before being fetched again, in seconds.
const OPEN_TTL: i64 = 5 * 60;

/// The same for a settled one (e.g. a merged or closed pull request), or one linked to a completed ticket: it rarely
/// changes anymore.
const SETTLED_TTL: i64 = 24 * 60 * 60;

/// What refreshing links did.
#[derive(Serialize, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct RefreshOutcome {
    /// Links whose status was fetched: the tickets are worth listing again if any.
    pub refreshed: u32,
    /// Why a provider couldn't be asked, by provider: its links keep their last known status.
    pub problems: BTreeMap<Provider, IntegrationProblem>,
}

/// The providers linked items are fetched from.
pub(crate) struct Providers<'a, T, S> {
    pub github: &'a GitHub,
    /// Where GitHub's tokens come from: the GitHub CLI.
    pub gh_tokens: &'a T,
    pub notion: &'a Notion,
    /// Where Notion's tokens are kept: the Keychain.
    pub secrets: &'a S,
}

/// Refreshes the status of the items linked to the non-deleted tickets of `scope`, if fetched long enough ago (or
/// whenever if `force`), through the active workspace's connection to their provider. Does nothing for a provider it
/// isn't connected to.
#[tauri::command]
pub async fn refresh_links(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    scope: TicketScope,
    force: Option<bool>,
) -> Result<RefreshOutcome> {
    let providers = Providers {
        github: &github,
        gh_tokens: &*finder,
        notion: &notion,
        secrets: &*keychain,
    };
    let target = Target::Scope(scope);
    refresh(&state, &providers, &target, force.unwrap_or(false)).await
}

/// Refreshes the status of the item of the link `id`, however recently fetched, as `refresh_links`.
#[tauri::command]
pub async fn refresh_link(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    id: String,
) -> Result<RefreshOutcome> {
    let providers = Providers {
        github: &github,
        gh_tokens: &*finder,
        notion: &notion,
        secrets: &*keychain,
    };
    refresh(&state, &providers, &Target::Link(id), true).await
}

/// What a link would show once added, before adding it.
#[derive(Serialize, Debug, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkPreview {
    /// As recognized from its URL, or where its provider says it is: e.g. a pull request pasted as an issue.
    pub link: ParsedLink,
    /// What its provider tells about its item, if it could be asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<LinkSnapshot>,
    /// Why its provider had nothing to tell about it, if so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fetch_error: Option<FetchError>,
    /// Why its provider couldn't be asked, if so.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub problem: Option<IntegrationProblem>,
}

/// Recognizes what `url` points to, then, for an item fetched from a provider (e.g. a GitHub pull request or issue),
/// asks it about it through the active workspace's connection, if any. Nothing is stored. Fails if it's not an http(s)
/// URL, as `parse_link`.
#[tauri::command]
pub async fn preview_link(
    state: State<'_, AppState>,
    finder: State<'_, GhFinder>,
    github: State<'_, GitHub>,
    notion: State<'_, Notion>,
    keychain: State<'_, Keychain>,
    url: String,
) -> Result<LinkPreview> {
    let providers = Providers {
        github: &github,
        gh_tokens: &*finder,
        notion: &notion,
        secrets: &*keychain,
    };
    preview(&state, &providers, &url).await
}

async fn preview(
    state: &AppState,
    providers: &Providers<'_, impl TokenSource, impl SecretStore>,
    url: &str,
) -> Result<LinkPreview> {
    let mut preview = LinkPreview {
        link: links::parse(url)?,
        snapshot: None,
        fetch_error: None,
        problem: None,
    };
    let Some(item) = preview.link.item() else {
        return Ok(preview);
    };
    let workspace = active_workspace(&state.app_db())?;
    let (provider, items) = (item.provider(), [item]);
    let results = fetch(state, providers, &workspace, provider, &items, None);
    let Some(results) = results.await else {
        return Ok(preview);
    };
    match results {
        Ok(results) => match results.into_iter().next() {
            Some(ItemResult::Found(item)) => {
                let mut snapshot = item.snapshot;
                rules::apply_to_snapshot(&mut snapshot, &rules::load(&*state.db()?)?);
                preview.link = item.link;
                preview.snapshot = Some(snapshot);
            }
            Some(ItemResult::NoAccess) => preview.fetch_error = Some(FetchError::NoAccess),
            Some(ItemResult::SsoRequired) => preview.fetch_error = Some(FetchError::SsoRequired),
            Some(ItemResult::Unreadable) | None => {}
        },
        Err(problem) => preview.problem = Some(problem),
    }
    Ok(preview)
}

/// The account through which `workspace` is connected to `provider`, if it is: for Notion, the workspace itself, which
/// has a token of its own.
fn connection(workspace: &DbWorkspace, provider: Provider) -> Option<&str> {
    match provider {
        Provider::GitHub => workspace.github_login.as_deref(),
        Provider::Notion => workspace
            .notion_user_id
            .as_ref()
            .map(|_| workspace.id.as_str()),
    }
}

/// What `provider` says about `items`, all of its own, in the same order, asked through `workspace`'s connection to
/// it: `None` without one. The pages of the database of `tickets` also tell what their ticket gets.
async fn fetch(
    state: &AppState,
    providers: &Providers<'_, impl TokenSource, impl SecretStore>,
    workspace: &DbWorkspace,
    provider: Provider,
    items: &[LinkRef],
    tickets: Option<&NotionTickets>,
) -> Option<std::result::Result<Vec<ItemResult>, IntegrationProblem>> {
    let account = connection(workspace, provider)?;
    let results = match provider {
        Provider::GitHub => {
            let refs: Vec<GitHubRef> = items.iter().filter_map(LinkRef::github).cloned().collect();
            providers
                .github
                .fetch_items(providers.gh_tokens, account, &refs)
                .await
        }
        Provider::Notion => {
            let refs: Vec<NotionRef> = items.iter().filter_map(LinkRef::notion).cloned().collect();
            providers
                .notion
                .fetch_items(providers.secrets, account, &refs, tickets)
                .await
        }
    };
    state.note(provider, account, &results);
    Some(results)
}

/// The links to refresh.
enum Target {
    /// Those of the non-deleted tickets a view shows.
    Scope(TicketScope),
    /// One link, of a non-deleted ticket.
    Link(String),
}

/// A link whose status is due for a refresh.
#[derive(Debug, Clone, PartialEq, Eq)]
struct DueLink {
    id: String,
    item: LinkRef,
}

async fn refresh(
    state: &AppState,
    providers: &Providers<'_, impl TokenSource, impl SecretStore>,
    target: &Target,
    force: bool,
) -> Result<RefreshOutcome> {
    let _refreshing = state.refreshing().await;

    // Locked to read the links, then to write what the providers said, but not while waiting for them.
    let (workspace, due, setup) = {
        let app_db = state.app_db();
        let workspace = active_workspace(&app_db)?;
        let db = state.db()?;
        let me = Me::load(&app_db)?;
        let due = due_links(&db, target, &me, Timestamp::now(), force)?;
        (workspace, due, setup::load_tickets(&db)?)
    };

    // By provider, each item once: several tickets can link to the same pull request or issue.
    let mut items: BTreeMap<Provider, Vec<LinkRef>> = BTreeMap::new();
    for link in &due {
        let items = items.entry(link.item.provider()).or_default();
        if !items.contains(&link.item) {
            items.push(link.item.clone());
        }
    }
    let mut outcome = RefreshOutcome::default();
    let mut results: HashMap<LinkRef, ItemResult> = HashMap::new();
    for (provider, items) in items {
        match fetch(
            state,
            providers,
            &workspace,
            provider,
            &items,
            setup.as_ref(),
        )
        .await
        {
            None => {}
            Some(Ok(answered)) => results.extend(items.into_iter().zip(answered)),
            Some(Err(problem)) => {
                log::warn!(
                    "Could not refresh {} items from {}: {problem}",
                    items.len(),
                    provider.name()
                );
                outcome.problems.insert(provider, problem);
            }
        }
    }
    if results.is_empty() {
        return Ok(outcome);
    }
    let synced = match &setup {
        Some(setup) => synced_pages(state, providers, &workspace, setup, &due, &results).await?,
        None => None,
    };

    let app_db = state.app_db();
    let current = active_workspace(&app_db)?;
    let switched = current.id != workspace.id;
    results.retain(|item, _| {
        let provider = item.provider();
        let kept = !switched && connection(&current, provider) == connection(&workspace, provider);
        if !kept {
            log::info!(
                "Dropped the links refreshed from {} for a workspace or account not in use anymore",
                provider.name()
            );
        }
        kept
    });
    if results.is_empty() {
        return Ok(outcome);
    }
    let mut db = state.db()?;
    let now = Timestamp::now().as_second();
    let is_notion_kept = results
        .keys()
        .any(|item| item.provider() == Provider::Notion);
    let synced = synced.filter(|_| is_notion_kept);
    let tx = db.transaction()?;
    if let Some((tickets, pull_requests)) = synced {
        // First: they need what the links to their pages last showed
        if setup::load_tickets(&tx)? == setup {
            pull_requests.save(&tx)?;
            let mut sync = TicketSync {
                places: Places::load(&tx, today()?)?,
                pull_requests: &pull_requests,
                now,
            };
            sync.apply_known(&tx, &tickets)?;
        }
    }
    outcome.refreshed = save_results(&tx, &due, &results, now)?;
    tx.commit()?;
    Ok(outcome)
}

/// The pages of synced tickets among the `results` of the `due` links, with their pull requests, asked for if some are
/// unknown. `None` without any, or once another workspace is in use.
async fn synced_pages(
    state: &AppState,
    providers: &Providers<'_, impl TokenSource, impl SecretStore>,
    workspace: &DbWorkspace,
    setup: &NotionTickets,
    due: &[DueLink],
    results: &HashMap<LinkRef, ItemResult>,
) -> Result<Option<(Vec<FetchedTicket>, PullRequests)>> {
    let mut asked = HashSet::new();
    let found = due
        .iter()
        .filter(|link| asked.insert(&link.item))
        .filter_map(|link| match results.get(&link.item) {
            Some(ItemResult::Found(item)) => FetchedTicket::new((**item).clone()),
            _ => None,
        });
    let mut tickets: Vec<FetchedTicket> = found.collect();
    let mut pull_requests = {
        let app_db = state.app_db();
        if tickets.is_empty() || active_workspace(&app_db)?.id != workspace.id {
            return Ok(None);
        }
        let db = state.db()?;
        let mut synced = Vec::new();
        for ticket in tickets {
            if is_live(&db, &ticket.page.page_id)? {
                synced.push(ticket);
            }
        }
        tickets = synced;
        PullRequests::load(&db, tickets.iter().map(|ticket| &ticket.page))?
    };
    if tickets.is_empty() {
        return Ok(None);
    }
    let asked = ask_pull_requests(
        providers.notion,
        providers.secrets,
        &workspace.id,
        setup,
        &tickets,
        &mut pull_requests,
        false,
    );
    // The rest is known
    if let Err(problem) = asked.await {
        log::warn!("Could not ask Notion for the pull requests of tickets: {problem}");
    }
    Ok(Some((tickets, pull_requests)))
}

fn active_workspace(app_db: &Connection) -> Result<DbWorkspace> {
    let id = workspaces::active_id(app_db)?.ok_or(TodaiError::NoActiveWorkspace)?;
    workspaces::get(app_db, &id)
}

/// The links of `target` fetched from a provider whose status is due for a refresh at `now`, in the order they were
/// added. Not those of the synced tickets of a synced sprint that ended, unless `force`: they aren't refreshed anymore,
/// but for those to GitHub that were never fetched, which are asked for in groups, unlike the pages of Notion.
fn due_links(
    db: &Connection,
    target: &Target,
    me: &Me,
    now: Timestamp,
    force: bool,
) -> Result<Vec<DueLink>> {
    let today = day_at(now)?;
    let now = now.as_second();
    const SELECT: &str =
        "SELECT ticket_links.*, tickets.completed_at IS NOT NULL AS ticket_completed
         FROM tickets
         JOIN ticket_links ON ticket_links.ticket_id = tickets.id";
    let (condition, params) = match target {
        Target::Scope(scope) => {
            let filter = TicketFilter::scope(scope, me);
            let mut condition = format!("{} AND ticket_links.kind <> 'url'", filter.condition);
            let mut params = filter.params;
            if let (TicketScope::Sprint { .. }, false) = (scope, force) {
                condition += " AND NOT (
                     tickets.notion_page_id IS NOT NULL
                     AND (ticket_links.github_number IS NULL OR ticket_links.fetched_at IS NOT NULL)
                     AND EXISTS (
                         SELECT 1 FROM sprints WHERE sprints.id = ?1 AND sync_tickets AND end_day < ?2
                     )
                 )";
                params.push(today.raw);
            }
            (condition, params)
        }
        Target::Link(id) => ("ticket_links.id = ?1".to_string(), vec![id.clone()]),
    };
    let mut statement = db.prepare_cached(&format!(
        "{SELECT} WHERE {condition} AND tickets.deleted_at IS NULL
         ORDER BY ticket_links.created_at, ticket_links.id"
    ))?;
    let rows = statement.query_map(params_from_iter(&params), |row| {
        Ok((
            DbTicketLink::from_row(row)?,
            row.get::<_, bool>("ticket_completed")?,
        ))
    })?;
    // Settled as their database's done rule tells, for Notion pages
    let rules = rules::load(db)?;
    let mut due = Vec::new();
    for row in rows {
        let (link, ticket_completed) = row?;
        let mut link = TicketLink::try_from(link)?;
        rules::apply_to_link(&mut link, &rules);
        if let Target::Link(id) = target {
            if link.kind.provider().is_none() {
                return Err(TodaiError::CommandError(format!(
                    "Link {id} has no status to refresh: it's a plain web link"
                )));
            }
        }
        if let Some(item) = link
            .item()
            .filter(|_| force || is_due(&link, ticket_completed, now))
        {
            due.push(DueLink { id: link.id, item });
        }
    }
    if let (Target::Link(id), true) = (target, due.is_empty()) {
        return Err(link_not_found(id));
    }
    Ok(due)
}

/// Whether the status of `link`, of a ticket `ticket_completed` or not, is old enough to be fetched again at `now`.
fn is_due(link: &TicketLink, ticket_completed: bool, now: DbTimestamp) -> bool {
    let Some(fetched_at) = link.fetched_at else {
        return true;
    };
    let settled = ticket_completed || link.snapshot.as_ref().is_some_and(LinkSnapshot::is_settled);
    let ttl = if settled { SETTLED_TTL } else { OPEN_TTL };
    now - fetched_at.as_second() >= ttl
}

/// Stores on the link `link_id` what its provider said about its `item`, at `now`, returning whether it's still there.
pub(super) fn save_item(
    db: &Connection,
    link_id: &str,
    item: &FetchedItem,
    now: DbTimestamp,
) -> Result<usize> {
    // The link `:id`, if it isn't at `:url` yet, nor another link of its ticket.
    const MOVED: &str = "id = :id
         AND COALESCE(current_url, url) <> :url
         AND NOT EXISTS (
             SELECT 1 FROM ticket_links AS other
             WHERE other.ticket_id = ticket_links.ticket_id
               AND other.id <> ticket_links.id
               AND COALESCE(other.current_url, other.url) = :url
         )";
    // Where its provider says it is (e.g. a pull request linked as an issue, or in a renamed repository, or
    // a Notion page with its current slug), unless its ticket already links there too. The address the user added
    // is kept as is.
    if item.link.notion.is_some() {
        db.prepare_cached(&format!(
            "UPDATE ticket_links SET current_url = NULLIF(:url, url) WHERE {MOVED}"
        ))?
        .execute(named_params! { ":id": link_id, ":url": item.link.url })?;
    }
    if let Some(github) = &item.link.github {
        db.prepare_cached(&format!(
            "UPDATE ticket_links
                 SET kind = :kind, current_url = NULLIF(:url, url),
                     github_owner = :owner, github_repo = :repo, github_number = :number
                 WHERE {MOVED}"
        ))?
        .execute(named_params! {
            ":id": link_id,
            ":kind": item.link.kind.to_db(),
            ":url": item.link.url,
            ":owner": github.owner,
            ":repo": github.repo,
            ":number": github.number,
        })?;
    }
    Ok(db
        .prepare_cached(
            "UPDATE ticket_links SET snapshot = :snapshot, fetched_at = :now, fetch_error = NULL
             WHERE id = :id",
        )?
        .execute(named_params! {
            ":id": link_id,
            ":snapshot": item.snapshot.to_db()?,
            ":now": now,
        })?)
}

/// Stores what their provider said about each of the `due` links, at `now`, returning how many were updated. To call
/// within a transaction.
fn save_results(
    db: &Connection,
    due: &[DueLink],
    results: &HashMap<LinkRef, ItemResult>,
    now: DbTimestamp,
) -> Result<u32> {
    let mut refreshed = 0;
    for link in due {
        let error = match results.get(&link.item) {
            Some(ItemResult::Found(item)) => {
                let updated = save_item(db, &link.id, item, now)?;
                refreshed += updated as u32;
                continue;
            }
            Some(ItemResult::NoAccess) => FetchError::NoAccess,
            Some(ItemResult::SsoRequired) => FetchError::SsoRequired,
            // Kept as it was, as are the links of providers that couldn't be asked.
            Some(ItemResult::Unreadable) | None => continue,
        };
        // Its last known status, if any, is kept.
        let updated = db
            .prepare_cached(
                "UPDATE ticket_links SET fetched_at = :now, fetch_error = :error WHERE id = :id",
            )?
            .execute(named_params! { ":id": link.id, ":now": now, ":error": error.to_db() })?;
        refreshed += updated as u32;
    }
    Ok(refreshed)
}

#[cfg(test)]
mod tests {
    use rusqlite::{params, OptionalExtension};
    use serde_json::{json, Value};

    use super::*;
    use crate::{
        database,
        github::{
            snapshot::{IssueSnapshot, IssueState, IssueStateReason, PullRequestState},
            testing::FakeTokens,
        },
        links::LinkKind,
        models::core::Day,
        secrets::FakeSecrets,
        testing::{ok, FakeServer},
    };

    const NOW: i64 = 1_791_000_000;

    fn providers<'a, T>(github: &'a GitHub, gh_tokens: &'a T) -> Providers<'a, T, FakeSecrets> {
        Providers {
            github,
            gh_tokens,
            notion: Box::leak(Box::new(
                Notion::with_endpoint(&FakeServer::unreachable_url()).unwrap(),
            )),
            secrets: Box::leak(Box::default()),
        }
    }

    fn github_problem(problem: IntegrationProblem) -> BTreeMap<Provider, IntegrationProblem> {
        BTreeMap::from([(Provider::GitHub, problem)])
    }

    struct Setup {
        _dir: tempfile::TempDir,
        state: AppState,
        other: DbWorkspace,
    }

    /// The active workspace, connected to GitHub as `octocat` if `connected`, with the ticket `t` on 2026-10-10; and
    /// another workspace.
    fn setup(connected: bool) -> Setup {
        let dir = tempfile::tempdir().unwrap();
        let app_db = database::open_test_database(&database::APP);
        let (active, db) =
            workspaces::create(&app_db, "Active", &dir.path().join("active.sqlite3"), NOW).unwrap();
        let (other, _) =
            workspaces::create(&app_db, "Other", &dir.path().join("other.sqlite3"), NOW).unwrap();
        workspaces::set_active(&app_db, &active.id, NOW).unwrap();
        if connected {
            workspaces::set_github_login(&app_db, &active.id, Some("octocat")).unwrap();
        }
        insert_ticket(&db, "t", "2026-10-10");
        let backups_dir = dir.path().join("backups");
        Setup {
            _dir: dir,
            state: AppState::new(app_db, Some(db), backups_dir),
            other,
        }
    }

    fn insert_ticket(db: &Connection, id: &str, day: &str) {
        db.execute(
            "INSERT INTO tickets (id, day, title, position, created_at, updated_at) VALUES (?1, ?2, ?1, 'a0', 0, 0)",
            (id, day),
        )
        .unwrap();
    }

    /// Adds the link `url` as `id` to the ticket `ticket_id`, last fetched at `fetched_at` with `snapshot`.
    fn add_link(
        state: &AppState,
        id: &str,
        ticket_id: &str,
        url: &str,
        fetched: Option<(DbTimestamp, &LinkSnapshot)>,
    ) {
        let link = links::parse(url).unwrap();
        let github = link.github.as_ref();
        state
            .db()
            .unwrap()
            .execute(
                "INSERT INTO ticket_links
                 (id, ticket_id, kind, url, github_owner, github_repo, github_number, notion_id, created_at, snapshot, fetched_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 0, ?9, ?10)",
                params![
                    id,
                    ticket_id,
                    link.kind.to_db(),
                    link.url,
                    github.map(|github| &github.owner),
                    github.map(|github| &github.repo),
                    github.map(|github| github.number),
                    link.notion.as_ref().map(|notion| &notion.id),
                    fetched.map(|(_, snapshot)| snapshot.to_db().unwrap()),
                    fetched.map(|(at, _)| at),
                ],
            )
            .unwrap();
    }

    fn stored(state: &AppState, id: &str) -> TicketLink {
        state
            .db()
            .unwrap()
            .query_row(
                "SELECT * FROM ticket_links WHERE id = ?1",
                [id],
                DbTicketLink::from_row,
            )
            .optional()
            .unwrap()
            .map(|link| TicketLink::try_from(link).unwrap())
            .expect("link exists")
    }

    fn issue(state: IssueState) -> LinkSnapshot {
        LinkSnapshot::Issue(IssueSnapshot {
            title: "Issue".into(),
            state,
            state_reason: (state == IssueState::Closed).then_some(IssueStateReason::Completed),
            author: None,
            updated_at: Timestamp::from_second(NOW).unwrap(),
            assignees: Vec::new(),
            labels: Vec::new(),
            milestone: None,
            comments: 0,
            closed_by: Vec::new(),
        })
    }

    fn day() -> Day {
        "2026-10-10".to_string().try_into().unwrap()
    }

    /// The links of the tickets of `day()`.
    fn today() -> Target {
        Target::Scope(TicketScope::Day { day: day() })
    }

    fn due_ids(
        state: &AppState,
        target: &Target,
        now: DbTimestamp,
        force: bool,
    ) -> Result<Vec<String>> {
        Ok(due_links(
            &*state.db()?,
            target,
            &Me::default(),
            Timestamp::from_second(now)?,
            force,
        )?
        .into_iter()
        .map(|link| link.id)
        .collect())
    }

    #[test]
    fn the_synced_tickets_of_a_synced_sprint_that_ended_are_not_refreshed_on_their_own() {
        let s = setup(true);
        let synced = "1f3b2c4d5e6f47a8b9c0d1e2f3a4b5c6";
        {
            let db = s.state.db().unwrap();
            insert_ticket(&db, "synced", "2026-10-10");
            db.execute(
                "INSERT INTO sprints (id, name, start_day, end_day, notion_page_id, sync_tickets, created_at, updated_at)
                 VALUES ('s', 'S', '2026-09-01', '2026-09-14', ?1, 1, 0, 0)",
                ["0f3b2c4d5e6f47a8b9c0d1e2f3a4b5c6"],
            )
            .unwrap();
            db.execute("UPDATE tickets SET sprint_id = 's'", [])
                .unwrap();
            db.execute(
                "UPDATE tickets SET notion_page_id = ?1 WHERE id = 'synced'",
                [synced],
            )
            .unwrap();
        }
        add_link(&s.state, "own", "t", "https://github.com/o/r/pull/1", None);
        let url = format!("https://www.notion.so/{synced}");
        add_link(&s.state, "page", "synced", &url, None);
        let due = |target: &Target, force: bool| due_ids(&s.state, target, NOW, force).unwrap();
        let sprint = Target::Scope(TicketScope::Sprint { id: "s".into() });
        // But for one to GitHub that was just added, until it's fetched
        let pull = "https://github.com/o/r/pull/2";
        add_link(&s.state, "pull", "synced", pull, None);
        assert_eq!(due(&sprint, false), ["own", "pull"]);
        s.state
            .db()
            .unwrap()
            .execute(
                "UPDATE ticket_links SET fetched_at = 1 WHERE id = 'pull'",
                [],
            )
            .unwrap();
        assert_eq!(due(&sprint, false), ["own"]);
        assert_eq!(due(&sprint, true), ["own", "page", "pull"]);
        s.state
            .db()
            .unwrap()
            .execute("DELETE FROM ticket_links WHERE id = 'pull'", [])
            .unwrap();
        assert_eq!(due(&sprint, false), ["own"]);
        assert_eq!(due(&sprint, true), ["own", "page"]);
        assert_eq!(due(&today(), false), ["own", "page"]);
        for change in [
            "end_day = '2099-01-01'",
            "end_day = '2026-09-14', sync_tickets = 0",
        ] {
            let db = s.state.db().unwrap();
            db.execute(&format!("UPDATE sprints SET {change}"), [])
                .unwrap();
            drop(db);
            assert_eq!(due(&sprint, false), ["own", "page"]);
        }
    }

    /// What GitHub answers about the items asked for, in order (`null` when it can't see one).
    fn answer(items: &[Value]) -> String {
        let mut data = serde_json::Map::new();
        data.insert(
            "rateLimit".into(),
            json!({ "limit": 5000, "remaining": 4999, "resetAt": "2026-10-10T21:00:00Z" }),
        );
        for (i, item) in items.iter().enumerate() {
            data.insert(format!("l{i}"), json!({ "issueOrPullRequest": item }));
        }
        json!({ "data": data }).to_string()
    }

    fn raw_issue(url: &str, state: &str) -> Value {
        json!({
            "__typename": "Issue", "url": url, "title": "Issue", "state": state, "stateReason": null,
            "updatedAt": "2026-10-10T10:00:00Z", "assignees": { "nodes": [] }, "comments": { "totalCount": 0 },
        })
    }

    fn raw_pull(url: &str, state: &str) -> Value {
        json!({
            "__typename": "PullRequest", "url": url, "title": "Pull request", "state": state, "isDraft": false,
            "updatedAt": "2026-10-10T10:00:00Z", "additions": 1, "deletions": 0, "changedFiles": 1,
            "headRefName": "feature", "baseRefName": "main",
        })
    }

    #[test]
    fn links_are_due_once_their_status_is_old_enough() {
        let s = setup(true);
        let (open, closed) = (issue(IssueState::Open), issue(IssueState::Closed));
        let url = |n: u32| format!("https://github.com/o/r/issues/{n}");
        add_link(&s.state, "never", "t", &url(1), None);
        add_link(
            &s.state,
            "open-fresh",
            "t",
            &url(2),
            Some((NOW - OPEN_TTL + 1, &open)),
        );
        add_link(
            &s.state,
            "open-old",
            "t",
            &url(3),
            Some((NOW - OPEN_TTL, &open)),
        );
        add_link(
            &s.state,
            "closed-fresh",
            "t",
            &url(4),
            Some((NOW - OPEN_TTL, &closed)),
        );
        add_link(
            &s.state,
            "closed-old",
            "t",
            &url(5),
            Some((NOW - SETTLED_TTL, &closed)),
        );
        add_link(&s.state, "web", "t", "https://example.org", None);

        let today = today();
        assert_eq!(
            due_ids(&s.state, &today, NOW, false).unwrap(),
            ["closed-old", "never", "open-old"]
        );
        // Except the plain web link, which has no status.
        assert_eq!(due_ids(&s.state, &today, NOW, true).unwrap().len(), 5);
    }

    #[test]
    fn links_of_completed_tickets_are_due_daily() {
        let s = setup(true);
        insert_ticket(&s.state.db().unwrap(), "done", "2026-10-10");
        s.state
            .db()
            .unwrap()
            .execute("UPDATE tickets SET completed_at = 1 WHERE id = 'done'", [])
            .unwrap();
        let open = issue(IssueState::Open);
        add_link(
            &s.state,
            "a",
            "done",
            "https://github.com/o/r/issues/1",
            Some((NOW - OPEN_TTL, &open)),
        );
        add_link(
            &s.state,
            "b",
            "done",
            "https://github.com/o/r/issues/2",
            Some((NOW - SETTLED_TTL, &open)),
        );
        assert_eq!(due_ids(&s.state, &today(), NOW, false).unwrap(), ["b"]);
    }

    #[test]
    fn links_of_deleted_tickets_and_other_days_are_left_out() {
        let s = setup(true);
        {
            let db = s.state.db().unwrap();
            insert_ticket(&db, "deleted", "2026-10-10");
            db.execute("UPDATE tickets SET deleted_at = 1 WHERE id = 'deleted'", [])
                .unwrap();
            insert_ticket(&db, "tomorrow", "2026-10-11");
        }
        add_link(&s.state, "a", "t", "https://github.com/o/r/pull/1", None);
        add_link(
            &s.state,
            "b",
            "deleted",
            "https://github.com/o/r/pull/2",
            None,
        );
        add_link(
            &s.state,
            "c",
            "tomorrow",
            "https://github.com/o/r/pull/3",
            None,
        );
        assert_eq!(due_ids(&s.state, &today(), NOW, false).unwrap(), ["a"]);

        // Nor can they be refreshed one by one.
        let one = |id: &str| due_ids(&s.state, &Target::Link(id.into()), NOW, true);
        assert_eq!(one("a").unwrap(), ["a"]);
        assert!(one("b").is_err());
        assert!(one("unknown").is_err());
        add_link(&s.state, "web", "t", "https://example.org", None);
        assert!(one("web").is_err());
    }

    #[tokio::test]
    async fn refresh_stores_what_github_said_about_the_due_links() {
        let s = setup(true);
        insert_ticket(&s.state.db().unwrap(), "u", "2026-10-10");
        add_link(&s.state, "a", "t", "https://github.com/o/r/issues/1", None);
        add_link(&s.state, "b", "t", "https://github.com/o/r/pull/2", None);
        add_link(&s.state, "c", "t", "https://github.com/o/r/issues/3", None);
        // The same issue as `a`, on another ticket: asked for once.
        add_link(&s.state, "d", "u", "https://github.com/o/r/issues/1", None);
        let server = FakeServer::serve(vec![ok(answer(&[
            raw_issue("https://github.com/o/r/issues/1", "OPEN"),
            raw_pull("https://github.com/o/r/pull/2", "MERGED"),
            Value::Null,
        ]))]);
        let github = GitHub::with_endpoint(&server.url).unwrap();
        let tokens = FakeTokens::default();

        let outcome = refresh(&s.state, &providers(&github, &tokens), &today(), false)
            .await
            .unwrap();
        assert_eq!(
            outcome,
            RefreshOutcome {
                refreshed: 4,
                problems: BTreeMap::new()
            }
        );
        for id in ["a", "d"] {
            let link = stored(&s.state, id);
            assert!(
                matches!(&link.snapshot, Some(LinkSnapshot::Issue(issue)) if issue.state == IssueState::Open)
            );
            assert!(link.fetched_at.is_some());
            assert_eq!(link.fetch_error, None);
        }
        assert!(matches!(
            stored(&s.state, "b").snapshot,
            Some(LinkSnapshot::PullRequest(pull)) if pull.state == PullRequestState::Merged
        ));
        let no_access = stored(&s.state, "c");
        assert_eq!(no_access.fetch_error, Some(FetchError::NoAccess));
        assert_eq!(no_access.snapshot, None);
        let json = serde_json::to_value(stored(&s.state, "b")).unwrap();
        assert_eq!(json["snapshot"]["type"], "pull_request");
        assert_eq!(json["snapshot"]["state"], "merged");
        assert!(json["fetchedAt"].is_string());

        // Nothing is due anymore: GitHub isn't asked again.
        let outcome = refresh(&s.state, &providers(&github, &tokens), &today(), false)
            .await
            .unwrap();
        assert_eq!(outcome, RefreshOutcome::default());
        assert_eq!(server.authorizations(), ["Bearer t1"]);
    }

    #[tokio::test]
    async fn refresh_follows_items_to_where_github_says_they_are() {
        let s = setup(true);
        // A pull request linked as an issue.
        add_link(&s.state, "a", "t", "https://github.com/o/r/issues/7", None);
        // In a renamed repository, whose new name the ticket also links to.
        add_link(&s.state, "b", "t", "https://github.com/o/old/pull/8", None);
        add_link(&s.state, "c", "t", "https://github.com/o/new/pull/8", None);
        let server = FakeServer::serve(vec![ok(answer(&[
            raw_pull("https://github.com/o/r/pull/7", "OPEN"),
            raw_pull("https://github.com/o/new/pull/8", "OPEN"),
            raw_pull("https://github.com/o/new/pull/8", "OPEN"),
        ]))]);
        let github = GitHub::with_endpoint(&server.url).unwrap();

        refresh(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            &today(),
            false,
        )
        .await
        .unwrap();
        let moved = stored(&s.state, "a");
        assert_eq!(moved.kind, LinkKind::GithubPull);
        assert_eq!(moved.url, "https://github.com/o/r/pull/7");
        assert_eq!(moved.label, "r#7");
        let kept = stored(&s.state, "b");
        assert_eq!(kept.url, "https://github.com/o/old/pull/8");
        assert!(kept.snapshot.is_some());
        // The addresses the user added are kept, apart from the current ones.
        let addresses = |id: &str| -> (String, Option<String>) {
            s.state
                .db()
                .unwrap()
                .query_row(
                    "SELECT url, current_url FROM ticket_links WHERE id = ?1",
                    [id],
                    |row| Ok((row.get(0)?, row.get(1)?)),
                )
                .unwrap()
        };
        assert_eq!(
            addresses("a"),
            (
                "https://github.com/o/r/issues/7".into(),
                Some("https://github.com/o/r/pull/7".into())
            )
        );
        for (id, url) in [
            ("b", "https://github.com/o/old/pull/8"),
            ("c", "https://github.com/o/new/pull/8"),
        ] {
            assert_eq!(addresses(id), (url.into(), None));
        }
    }

    #[tokio::test]
    async fn refresh_keeps_the_last_known_statuses_when_github_cannot_be_reached() {
        let s = setup(true);
        let open = issue(IssueState::Open);
        add_link(
            &s.state,
            "a",
            "t",
            "https://github.com/o/r/issues/1",
            Some((NOW, &open)),
        );
        let github = GitHub::with_endpoint(&FakeServer::unreachable_url()).unwrap();

        let outcome = refresh(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            &Target::Link("a".into()),
            true,
        )
        .await
        .unwrap();
        assert_eq!(
            outcome,
            RefreshOutcome {
                refreshed: 0,
                problems: github_problem(IntegrationProblem::Offline)
            }
        );
        let link = stored(&s.state, "a");
        assert_eq!(link.snapshot, Some(open));
        assert_eq!(link.fetched_at.map(|at| at.as_second()), Some(NOW));
        assert_eq!(
            serde_json::to_value(outcome).unwrap(),
            json!({ "refreshed": 0, "problems": { "github": { "kind": "offline" } } })
        );
    }

    #[tokio::test]
    async fn refresh_does_nothing_without_a_github_connection() {
        let s = setup(false);
        add_link(&s.state, "a", "t", "https://github.com/o/r/issues/1", None);
        let server = FakeServer::serve(Vec::new());
        let github = GitHub::with_endpoint(&server.url).unwrap();
        let tokens = FakeTokens::default();

        let outcome = refresh(&s.state, &providers(&github, &tokens), &today(), true)
            .await
            .unwrap();
        assert_eq!(outcome, RefreshOutcome::default());
        assert_eq!(tokens.asked(), 0);
        assert!(stored(&s.state, "a").fetched_at.is_none());
    }

    #[tokio::test]
    async fn preview_asks_github_about_pull_requests_and_issues_only() {
        let s = setup(true);
        let server = FakeServer::serve(vec![
            // A pull request pasted as an issue.
            ok(answer(&[raw_pull("https://github.com/o/r/pull/7", "OPEN")])),
            ok(answer(&[Value::Null])),
        ]);
        let github = GitHub::with_endpoint(&server.url).unwrap();
        let tokens = FakeTokens::default();

        let found = preview(
            &s.state,
            &providers(&github, &tokens),
            "github.com/o/r/issues/7",
        )
        .await
        .unwrap();
        assert_eq!(found.link.url, "https://github.com/o/r/pull/7");
        assert_eq!(found.link.kind, LinkKind::GithubPull);
        assert!(matches!(found.snapshot, Some(LinkSnapshot::PullRequest(_))));

        let hidden = preview(
            &s.state,
            &providers(&github, &tokens),
            "https://github.com/acme/infra/pull/311",
        )
        .await
        .unwrap();
        assert_eq!(hidden.link.label, "infra#311");
        assert_eq!(hidden.fetch_error, Some(FetchError::NoAccess));
        assert_eq!(hidden.snapshot, None);

        let page = preview(
            &s.state,
            &providers(&github, &tokens),
            "https://docs.rs/jiff",
        )
        .await
        .unwrap();
        assert_eq!(page.link.label, "docs.rs");
        assert_eq!(server.authorizations().len(), 2);
        assert!(preview(
            &s.state,
            &providers(&github, &tokens),
            "javascript:alert(1)"
        )
        .await
        .is_err());
        // Nothing was stored.
        let links: i64 = s
            .state
            .db()
            .unwrap()
            .query_row("SELECT COUNT(*) FROM ticket_links", [], |r| r.get(0))
            .unwrap();
        assert_eq!(links, 0);
    }

    #[tokio::test]
    async fn preview_without_a_github_connection_tells_what_the_url_does() {
        let s = setup(false);
        let server = FakeServer::serve(Vec::new());
        let github = GitHub::with_endpoint(&server.url).unwrap();

        let preview = preview(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            "https://github.com/o/r/pull/7",
        )
        .await
        .unwrap();
        assert_eq!(preview.link.label, "r#7");
        assert_eq!(
            (preview.snapshot, preview.fetch_error, preview.problem),
            (None, None, None)
        );
        assert!(server.authorizations().is_empty());
    }

    #[tokio::test]
    async fn preview_tells_why_github_could_not_be_asked() {
        let s = setup(true);
        let github = GitHub::with_endpoint(&FakeServer::unreachable_url()).unwrap();
        let preview = preview(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            "https://github.com/o/r/pull/7",
        )
        .await
        .unwrap();
        assert_eq!(preview.problem, Some(IntegrationProblem::Offline));
        assert_eq!(
            serde_json::to_value(&preview).unwrap(),
            json!({
                "link": {
                    "kind": "github_pull",
                    "url": "https://github.com/o/r/pull/7",
                    "label": "r#7",
                    "github": { "owner": "o", "repo": "r", "number": 7 },
                },
                "problem": { "kind": "offline" },
            })
        );
    }

    #[tokio::test]
    async fn refresh_remembers_when_the_connection_needs_the_user() {
        let s = setup(true);
        add_link(&s.state, "a", "t", "https://github.com/o/r/issues/1", None);
        let server = FakeServer::serve(vec![
            (401, Vec::new(), r#"{"message":"Bad credentials"}"#.into()),
            ok(answer(&[raw_issue(
                "https://github.com/o/r/issues/1",
                "OPEN",
            )])),
        ]);
        let github = GitHub::with_endpoint(&server.url).unwrap();
        let signed_out = IntegrationProblem::SignedOut {
            login: "octocat".into(),
        };

        let outcome = refresh(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            &today(),
            false,
        )
        .await
        .unwrap();
        assert_eq!(outcome.problems, github_problem(signed_out.clone()));
        assert_eq!(
            s.state.attention(Provider::GitHub, "octocat"),
            Some(signed_out)
        );

        // Signed in again since.
        refresh(
            &s.state,
            &providers(&github, &FakeTokens::default()),
            &today(),
            false,
        )
        .await
        .unwrap();
        assert_eq!(s.state.attention(Provider::GitHub, "octocat"), None);
    }

    #[tokio::test]
    async fn refresh_asks_notion_about_notion_pages_through_the_workspace_token() {
        use crate::{
            models::integrations::NotionAccount,
            notion::snapshot::{
                tests::{ticket_json, tickets_schema_json, ID},
                StatusGroup,
            },
        };
        let s = setup(false);
        let account = NotionAccount {
            user_id: "u1".into(),
            name: None,
            email: None,
            workspace_name: None,
        };
        let active_id = active_workspace(&s.state.app_db()).unwrap().id;
        workspaces::set_notion_account(&s.state.app_db(), &active_id, Some(&account)).unwrap();
        add_link(
            &s.state,
            "n",
            "t",
            &format!("https://www.notion.so/acme/Old-slug-{ID}"),
            None,
        );
        add_link(&s.state, "g", "t", "https://github.com/o/r/issues/1", None);
        let server = FakeServer::serve(vec![
            ok(ticket_json().to_string()),
            ok(tickets_schema_json().to_string()),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let secrets = FakeSecrets::with(&active_id, "ntn_t");
        let github = GitHub::with_endpoint(&FakeServer::unreachable_url()).unwrap();
        let providers = Providers {
            github: &github,
            gh_tokens: &FakeTokens::default(),
            notion: &notion,
            secrets: &secrets,
        };

        let outcome = refresh(&s.state, &providers, &today(), false)
            .await
            .unwrap();
        // GitHub isn't connected: its link is left alone, without a problem
        assert_eq!(
            outcome,
            RefreshOutcome {
                refreshed: 1,
                problems: BTreeMap::new()
            }
        );
        let link = stored(&s.state, "n");
        assert_eq!(link.label, "TOD-31");
        assert_eq!(
            link.url,
            format!("https://www.notion.so/Add-links-metadata-to-todos-{ID}")
        );
        let Some(LinkSnapshot::NotionPage(page)) = &link.snapshot else {
            panic!("{link:?}");
        };
        assert_eq!(
            page.status.as_ref().unwrap().group,
            Some(StatusGroup::InProgress)
        );
        let json = serde_json::to_value(&link).unwrap();
        assert_eq!(json["kind"], "notion");
        assert_eq!(json["notion"]["id"], ID);
        assert_eq!(json["snapshot"]["type"], "notion_page");
        assert_eq!(json["snapshot"]["status"]["group"], "in_progress");
        assert_eq!(json["snapshot"]["database"]["title"], "Tickets");
        assert!(stored(&s.state, "g").fetched_at.is_none());
        assert_eq!(server.requests().len(), 2);
    }

    #[test]
    fn a_done_rule_decides_when_a_notion_page_is_settled() {
        use crate::notion::{
            rules::{self, DoneOption, NotionDoneRule},
            snapshot::{tests::ID, ColumnKind},
        };
        let s = setup(false);
        let parsed = crate::notion::snapshot::tests::parsed_ticket();
        add_link(
            &s.state,
            "n",
            "t",
            &format!("https://www.notion.so/Ticket-{ID}"),
            Some((NOW - OPEN_TTL, &LinkSnapshot::NotionPage(parsed))),
        );
        let today = today();
        // In progress, by its Status: due after 5 minutes
        assert_eq!(due_ids(&s.state, &today, NOW, false).unwrap(), ["n"]);

        // Done by its Stage being QA, as the rule says
        rules::set(
            &s.state.db().unwrap(),
            &NotionDoneRule {
                data_source_id: "ds1".into(),
                database_title: "Tickets".into(),
                property_id: "st".into(),
                property_name: "Stage".into(),
                property_kind: ColumnKind::Select,
                done_options: vec![DoneOption {
                    id: "opt-qa".into(),
                    name: "QA".into(),
                }],
                updated_at: None,
                of_chantiers: false,
            },
            NOW,
        )
        .unwrap();
        assert!(due_ids(&s.state, &today, NOW, false).unwrap().is_empty());
        let listed = crate::commands::links::query_links(
            &s.state.db().unwrap(),
            &TicketFilter::between(&day(), &day()),
        )
        .unwrap()
        .remove("t")
        .unwrap();
        let Some(LinkSnapshot::NotionPage(page)) = &listed[0].snapshot else {
            panic!("{listed:?}");
        };
        let status = page.status.as_ref().unwrap();
        assert_eq!(
            (status.name.as_str(), status.group),
            ("QA", Some(crate::notion::snapshot::StatusGroup::Complete))
        );
    }

    /// Switches to another workspace while giving its token, as if the user did while GitHub was being asked.
    struct SwitchingTokens<'a> {
        state: &'a AppState,
        to: &'a str,
    }

    impl TokenSource for SwitchingTokens<'_> {
        async fn token(&self, _login: &str) -> std::result::Result<String, IntegrationProblem> {
            workspaces::set_active(&self.state.app_db(), self.to, NOW).unwrap();
            Ok("t".into())
        }
    }

    #[tokio::test]
    async fn refresh_drops_what_github_said_once_another_workspace_is_active() {
        let s = setup(true);
        add_link(&s.state, "a", "t", "https://github.com/o/r/issues/1", None);
        let server = FakeServer::serve(vec![ok(answer(&[raw_issue(
            "https://github.com/o/r/issues/1",
            "OPEN",
        )]))]);
        let github = GitHub::with_endpoint(&server.url).unwrap();
        let tokens = SwitchingTokens {
            state: &s.state,
            to: &s.other.id,
        };

        let outcome = refresh(&s.state, &providers(&github, &tokens), &today(), false)
            .await
            .unwrap();
        assert_eq!(outcome, RefreshOutcome::default());
        assert_eq!(server.authorizations().len(), 1);
        assert!(stored(&s.state, "a").fetched_at.is_none());
    }

    #[tokio::test]
    async fn reading_the_page_of_a_synced_ticket_changes_it() {
        use crate::{
            commands::{
                chantiers::tests::{group, setup as connected},
                ticket_sync::tests::{
                    in_chantiers, page_url, plan, rows, start_with, status, ticket, two_chantiers,
                },
            },
            notion::tickets::tests::{pull_json, pull_url, schema_json, ticket_json},
        };
        let mut db = two_chantiers();
        start_with(&mut db, 1, vec![ticket(1), ticket(2)]);
        for row in rows(&db) {
            plan(&db, &row.id);
        }
        let s = connected(db);
        let mut finished = ticket_json(1, &[7]);
        finished["properties"]["Status"] = status("released");
        let mut left = ticket_json(2, &[]);
        left["properties"]["Chantiers"] = in_chantiers(&[]);
        let server = FakeServer::serve(vec![
            ok(finished.to_string()),
            ok(schema_json().to_string()),
            ok(left.to_string()),
            group(vec![pull_json(7, &[1])]),
        ]);
        let notion = Notion::with_endpoint(&server.url).unwrap();
        let github = GitHub::with_endpoint(&FakeServer::unreachable_url()).unwrap();
        let providers = Providers {
            github: &github,
            gh_tokens: &FakeTokens::default(),
            notion: &notion,
            secrets: &s.secrets,
        };
        let day = "2026-12-22".to_string().try_into().unwrap();
        let target = Target::Scope(TicketScope::Day { day });
        let outcome = refresh(&s.state, &providers, &target, true).await.unwrap();
        assert_eq!(outcome.refreshed, 2);
        let tickets = rows(&s.state.db().unwrap());
        assert!(tickets[0].completed_at.is_some());
        assert_eq!(tickets[0].links, [page_url(1), pull_url(7)]);
        assert_eq!((&tickets[1].page, &tickets[1].chantier_id), (&None, &None));
    }
}
