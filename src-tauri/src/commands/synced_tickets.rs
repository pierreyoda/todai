//! Gives the synced tickets what their Notion page tells, and takes them out of the synchronization. No network.

use std::collections::{HashMap, HashSet};

use fractional_index::FractionalIndex;
use jiff::{SignedDuration, Timestamp};
use rusqlite::{named_params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::{
    commands::{
        chantiers,
        link_statuses::save_item,
        recap,
        sprint_teams::save_outsider,
        ticket_places::{is_covered, Current, Fate, Move, Places, PLACED_SPRINT},
        tickets::{position_after, position_after_last},
    },
    database::models::DbTimestamp,
    errors::{Result, TodaiError},
    links::{self, ParsedLink},
    models::core::{Day, Estimate, NotionValues},
    notion::{
        snapshot::SyncedValues,
        tickets::{FetchedTicket, PullRequestPages, TicketPage},
    },
    team::files::{ItemId, PageId},
};

/// The title of a ticket whose page has none.
const UNTITLED: &str = "Untitled";

/// A pull request on GitHub, as the page that Notion has for it tells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct PullRequest {
    /// Normalized.
    pub url: String,
    /// When its page was created.
    pub created_at: Timestamp,
}

/// The pull requests that the pages of tickets have, as far as todai knows.
#[derive(Debug, Default)]
pub(super) struct PullRequests {
    /// By page: `None` for one that Notion doesn't give.
    known: HashMap<PageId, Option<PullRequest>>,
    /// The pages that were just learned: to keep.
    learned: HashSet<PageId>,
    /// By the page of a ticket, those that Notion was asked for: all of them, unlike what the page of the ticket gives.
    asked: HashMap<PageId, HashSet<PageId>>,
}

impl PullRequests {
    /// What `db` knows about those of `pages`.
    pub fn load<'a>(db: &Connection, pages: impl Iterator<Item = &'a TicketPage>) -> Result<Self> {
        let ids: Vec<&str> = pages
            .filter_map(|page| page.pull_requests.as_ref())
            .flat_map(|pull_requests| pull_requests.ids.iter().map(PageId::as_str))
            .collect();
        let mut statement = db.prepare_cached(
            "SELECT page_id, url, created_at FROM notion_pull_requests
             WHERE page_id IN (SELECT value FROM json_each(?1))",
        )?;
        let mut rows = statement.query([serde_json::to_string(&ids)?])?;
        let mut known = HashMap::new();
        while let Some(row) = rows.next()? {
            let page_id: String = row.get("page_id")?;
            let url: Option<String> = row.get("url")?;
            let created_at: Option<DbTimestamp> = row.get("created_at")?;
            let pull_request = match (url, created_at) {
                (Some(url), Some(created_at)) => Some(PullRequest {
                    url,
                    created_at: Timestamp::from_second(created_at)?,
                }),
                _ => None,
            };
            known.insert(page_id.try_into()?, pull_request);
        }
        Ok(Self {
            known,
            ..Self::default()
        })
    }

    /// The pages of the tickets, among `pages`, whose pull requests have to be asked for: one of them is unknown, or the
    /// page doesn't give them all. With those that Notion didn't give the last time if `again`.
    pub fn to_ask<'a>(
        &self,
        pages: impl Iterator<Item = &'a TicketPage>,
        again: bool,
    ) -> Vec<PageId> {
        let is_known = |id: &PageId| match self.known.get(id) {
            Some(Some(_)) => true,
            Some(None) => !again,
            None => false,
        };
        pages
            .filter(|page| {
                let pull_requests = page.pull_requests.as_ref();
                pull_requests.is_some_and(|it| !it.is_complete || !it.ids.iter().all(is_known))
            })
            .map(|page| page.page_id.clone())
            .collect()
    }

    /// Adds what Notion `answered` about those of the tickets `asked`, among `pages`: `None` if the token can't read them.
    pub fn add<'a>(
        &mut self,
        pages: impl Iterator<Item = &'a TicketPage>,
        asked: &[PageId],
        answered: Option<PullRequestPages>,
    ) {
        let can_read = answered.is_some();
        let answered = answered.unwrap_or(PullRequestPages {
            pages: Vec::new(),
            is_complete: true,
        });
        let is_complete =
            answered.is_complete && answered.pages.iter().all(|page| page.tickets.is_complete);
        if is_complete && can_read {
            let asked = asked.iter().map(|id| (id.clone(), HashSet::new()));
            self.asked.extend(asked);
        }
        for page in answered.pages {
            for ticket in &page.tickets.ids {
                if let Some(ids) = self.asked.get_mut(ticket) {
                    ids.insert(page.page_id.clone());
                }
            }
            let pull_request = page.url.map(|url| PullRequest {
                url,
                created_at: page.created_at,
            });
            self.learned.insert(page.page_id.clone());
            self.known.insert(page.page_id, pull_request);
        }
        if !is_complete {
            return;
        }
        let asked: HashSet<&PageId> = asked.iter().collect();
        let missing = pages
            .filter(|page| asked.contains(&page.page_id))
            .filter_map(|page| page.pull_requests.as_ref())
            .flat_map(|pull_requests| &pull_requests.ids);
        for id in missing {
            if !self.known.contains_key(id) {
                self.learned.insert(id.clone());
                self.known.insert(id.clone(), None);
            }
        }
    }

    /// Keeps what was learned.
    pub fn save(&self, db: &Connection) -> Result<()> {
        let mut statement = db.prepare_cached(
            "INSERT INTO notion_pull_requests (page_id, url, created_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (page_id) DO UPDATE SET url = excluded.url, created_at = excluded.created_at",
        )?;
        for id in &self.learned {
            let pull_request = self.known.get(id).and_then(Option::as_ref);
            statement.execute((
                id.as_str(),
                pull_request.map(|it| &it.url),
                pull_request.map(|it| it.created_at.as_second()),
            ))?;
        }
        Ok(())
    }

    /// The known pull requests of `page`, and whether they are all of its. `None` if no column tells them.
    fn of(&self, page: &TicketPage) -> Option<(Vec<&PullRequest>, bool)> {
        let related = page.pull_requests.as_ref()?;
        let asked = self.asked.get(&page.page_id);
        let mut ids: HashSet<&PageId> = related.ids.iter().collect();
        ids.extend(asked.into_iter().flatten());
        let known: Vec<_> = ids.iter().map(|id| self.known.get(*id)).collect();
        // One that this token can't read may be a link that a teammate got
        let are_all_known = known.iter().all(|it| matches!(it, Some(Some(_))));
        Some((
            known.into_iter().flatten().flatten().collect(),
            are_all_known && (related.is_complete || asked.is_some()),
        ))
    }
}

/// What the tickets are synced with: they stay so while one has them.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum SyncScope {
    Chantier { id: String },
    Sprint { id: String },
}

impl SyncScope {
    pub(super) fn id(&self) -> &str {
        match self {
            Self::Chantier { id } | Self::Sprint { id } => id,
        }
    }

    pub(super) fn table(&self) -> &'static str {
        match self {
            Self::Chantier { .. } => "chantiers",
            Self::Sprint { .. } => "sprints",
        }
    }

    /// The table of the times of its checks, by page.
    pub(super) fn checks(&self) -> &'static str {
        match self {
            Self::Chantier { .. } => "chantier_ticket_checks",
            Self::Sprint { .. } => "sprint_ticket_checks",
        }
    }

    /// Whether Notion has the synced ticket of a row of `tickets` in it, as SQL where `?1` is its ID. For a sprint, as
    /// last told by the page of the ticket, which can be in another sprint in todai, without those that its teams leave out.
    pub(super) fn has_ticket(&self) -> &'static str {
        match self {
            Self::Chantier { .. } => "chantier_id = ?1",
            Self::Sprint { .. } => {
                "COALESCE((
                     SELECT EXISTS (
                         SELECT 1 FROM json_each(snapshot, '$.data.relatedPageIds')
                         WHERE value = (SELECT notion_page_id FROM sprints WHERE id = ?1)
                             AND value NOT IN (SELECT sprint_page_id FROM sprint_outsiders WHERE page_id = tickets.notion_page_id)
                     )
                     FROM ticket_links
                     WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id AND snapshot IS NOT NULL
                 ), sprint_id = ?1)"
            }
        }
    }

    /// Notes that its tickets are synced, which makes a chantier one of the user.
    pub(super) fn turn_on(&self, db: &Connection, now: DbTimestamp) -> Result<()> {
        let kept = match self {
            Self::Chantier { .. } => ", from_sprint = 0, dismissed_at = NULL",
            Self::Sprint { .. } => "",
        };
        let query = format!(
            "UPDATE {} SET sync_tickets = 1{kept}, updated_at = ?2, updated_by = NULL WHERE id = ?1",
            self.table()
        );
        db.prepare_cached(&query)?.execute((self.id(), now))?;
        Ok(())
    }
}

/// All that tickets are synced with.
pub(super) fn synced_scopes(db: &Connection) -> Result<Vec<SyncScope>> {
    let mut scopes: Vec<SyncScope> = synced_chantiers(db)?
        .into_values()
        .map(|id| SyncScope::Chantier { id })
        .collect();
    scopes.extend(synced_sprints(db)?);
    Ok(scopes)
}

pub(super) fn synced_sprints(db: &Connection) -> Result<Vec<SyncScope>> {
    let mut statement = db.prepare_cached(
        "SELECT id FROM sprints
         WHERE sync_tickets AND notion_page_id IS NOT NULL AND deleted_at IS NULL",
    )?;
    let rows = statement.query_map([], |row| Ok(SyncScope::Sprint { id: row.get(0)? }))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// What gives the synced tickets what their pages tell.
pub(super) struct TicketSync<'a> {
    pub places: Places,
    pub pull_requests: &'a PullRequests,
    pub now: DbTimestamp,
}

/// The synced chantiers of `db`, by their page.
pub(super) fn synced_chantiers(db: &Connection) -> Result<HashMap<PageId, String>> {
    let mut statement = db.prepare_cached(
        "SELECT notion_page_id, id FROM chantiers
         WHERE sync_tickets AND notion_page_id IS NOT NULL AND deleted_at IS NULL
         ORDER BY created_at DESC, id DESC",
    )?;
    let rows = statement.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
    let mut chantiers = HashMap::new();
    for row in rows {
        let (page_id, id) = row?;
        chantiers.insert(page_id.try_into()?, id);
    }
    Ok(chantiers)
}

/// The tickets that went out of the synchronization.
#[derive(Serialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Departures {
    /// Those that nobody used.
    pub deleted: u32,
    /// Those that became regular tickets.
    pub kept: u32,
}

impl Departures {
    pub(super) fn count(&mut self, is_deleted: bool) {
        if is_deleted {
            self.deleted += 1;
        } else {
            self.kept += 1;
        }
    }
}

impl TicketSync<'_> {
    /// Gives to the tickets of `pages` what they tell: creates those that aren't in the workspace, but for those that the
    /// user deleted, and the chantiers that they need. Returns those that left the synced chantiers and sprints.
    pub fn apply(&mut self, db: &Connection, pages: &[FetchedTicket]) -> Result<Departures> {
        recap::save_names(db, pages.iter().flat_map(|ticket| &ticket.page.people))?;
        let mut departures = Departures::default();
        let mut position = position_after_last(db)?;
        for ticket in pages {
            let page = &ticket.page;
            match known(db, &page.page_id)? {
                Known::Live { id, current } => match self.places.place(ticket, Some(&current))? {
                    Fate::Leaves => {
                        // Before its link changes: whether it's unused depends on what its page told
                        departures.count(take_out(db, &id, &page.page_id, self.now)?);
                        self.save_link(db, &id, ticket)?;
                        save_outsider(db, &page.page_id, self.places.left_out(page))?;
                    }
                    Fate::Synced { chantier, sprint } | Fate::Unknown { chantier, sprint } => {
                        self.add_chantiers(db)?;
                        self.update(db, &id, &chantier, &sprint, page)?;
                        self.save_links(db, &id, ticket)?;
                        save_outsider(db, &page.page_id, self.places.left_out(page))?;
                    }
                },
                Known::DeletedByUser => {}
                Known::No => {
                    if let Fate::Synced { chantier, sprint } = self.places.place(ticket, None)? {
                        self.add_chantiers(db)?;
                        let to = (chantier.for_new(), sprint.for_new());
                        let id = self.create(db, to, page, &mut position)?;
                        self.save_links(db, &id, ticket)?;
                        save_outsider(db, &page.page_id, self.places.left_out(page))?;
                    }
                }
            }
        }
        Ok(departures)
    }

    /// As `apply`, but only for those that have a ticket.
    pub fn apply_known(&mut self, db: &Connection, pages: &[FetchedTicket]) -> Result<Departures> {
        let mut known_pages = Vec::new();
        for ticket in pages {
            if is_live(db, &ticket.page.page_id)? {
                known_pages.push(ticket.clone());
            }
        }
        self.apply(db, &known_pages)
    }

    /// Adds the chantiers that the last placed ticket needs.
    fn add_chantiers(&mut self, db: &Connection) -> Result<()> {
        for page in self.places.take_added() {
            chantiers::add_from_sprint(db, page, self.now)?;
        }
        Ok(())
    }

    /// Gives to the ticket `id` the values of `page`, its `chantier` and its `sprint`: a change to share with the team
    /// then, but only if something changes.
    fn update(
        &self,
        db: &Connection,
        id: &str,
        chantier: &Move,
        sprint: &Move,
        page: &TicketPage,
    ) -> Result<()> {
        let to = |to: &Move| match to {
            Move::Stay => (false, None),
            Move::To(id) => (true, id.clone()),
        };
        let (moves_chantier, chantier_id) = to(chantier);
        let (moves_sprint, sprint_id) = to(sprint);
        db.prepare_cached(
            "WITH new AS (
                 SELECT id,
                     COALESCE(:title, title) AS title,
                     CASE WHEN :moves_chantier THEN :chantier_id ELSE chantier_id END AS chantier_id,
                     CASE WHEN :moves_sprint THEN :sprint_id ELSE sprint_id END AS sprint_id,
                     CASE WHEN :finished THEN COALESCE(completed_at, :edited_at) END AS completed_at,
                     -- Kept once finished, as when the user completes one
                     CASE
                         WHEN :started IS NULL OR :finished THEN started_at
                         WHEN :started THEN COALESCE(started_at, :edited_at)
                     END AS started_at,
                     CASE
                         WHEN :weight IS NOT NULL THEN :weight
                         -- It came from the weight that the page had
                         WHEN estimate_unit = 'points' AND estimate = (
                             SELECT json_extract(snapshot, '$.data.synced.weight') FROM ticket_links
                             WHERE ticket_id = tickets.id AND notion_id = :page_id
                         ) THEN NULL
                         ELSE estimate
                     END AS estimate
                 FROM tickets WHERE id = :id
             )
             UPDATE tickets
                 SET title = new.title,
                     chantier_id = new.chantier_id,
                     sprint_id = new.sprint_id,
                     completed_at = new.completed_at,
                     started_at = new.started_at,
                     estimate = new.estimate,
                     estimate_unit = CASE
                         WHEN new.estimate IS NULL THEN NULL
                         WHEN :weight IS NOT NULL THEN 'points'
                         ELSE estimate_unit
                     END,
                     updated_at = :now,
                     updated_by = NULL
                 FROM new
                 WHERE tickets.id = new.id AND (
                     tickets.title <> new.title
                     OR tickets.chantier_id IS NOT new.chantier_id
                     OR tickets.sprint_id IS NOT new.sprint_id
                     OR tickets.completed_at IS NOT new.completed_at
                     OR tickets.started_at IS NOT new.started_at
                     OR tickets.estimate IS NOT new.estimate
                     OR (:weight IS NOT NULL AND tickets.estimate_unit <> 'points')
                 )",
        )?
        .execute(named_params! {
            ":id": id,
            ":page_id": page.page_id.as_str(),
            ":title": title(page),
            ":moves_chantier": moves_chantier,
            ":chantier_id": chantier_id,
            ":moves_sprint": moves_sprint,
            ":sprint_id": sprint_id,
            ":finished": page.is_finished,
            ":started": page.is_started,
            ":weight": page.weight,
            ":edited_at": page.last_edited_at.as_second(),
            ":now": self.now,
        })?;
        Ok(())
    }

    /// Creates the ticket of `page` in this chantier and in this sprint, after `position`, or restores the one that the
    /// synchronization deleted. Returns its ID.
    fn create(
        &self,
        db: &Connection,
        (chantier_id, sprint_id): (Option<String>, Option<String>),
        page: &TicketPage,
        position: &mut FractionalIndex,
    ) -> Result<String> {
        let (id, is_deleted) = new_ticket_id(db, page)?;
        if is_deleted {
            db.prepare_cached(
                "UPDATE tickets
                     SET deleted_at = NULL, notion_page_id = :page_id, chantier_id = :chantier_id,
                         sprint_id = :sprint_id, updated_at = :now, updated_by = NULL
                     WHERE id = :id",
            )?
            .execute(named_params! {
                ":id": id.as_str(),
                ":page_id": page.page_id.as_str(),
                ":chantier_id": chantier_id,
                ":sprint_id": sprint_id,
                ":now": self.now,
            })?;
            self.update(db, id.as_str(), &Move::Stay, &Move::Stay, page)?;
            return Ok(id.as_str().into());
        }
        let edited_at = page.last_edited_at.as_second();
        let (estimate, estimate_unit) = page
            .weight
            .map(|points| Estimate::Points(points).to_db())
            .unzip();
        db.prepare_cached(
            "INSERT INTO tickets
                 (id, chantier_id, sprint_id, title, position, estimate, estimate_unit, started_at, completed_at,
                  notion_page_id, created_at, updated_at)
             VALUES
                 (:id, :chantier_id, :sprint_id, :title, :position, :estimate, :estimate_unit, :started_at, :completed_at,
                  :page_id, :created_at, :now)",
        )?
        .execute(named_params! {
            ":id": id.as_str(),
            ":chantier_id": chantier_id,
            ":sprint_id": sprint_id,
            ":title": title(page).unwrap_or(UNTITLED),
            ":position": position.to_string(),
            ":estimate": estimate,
            ":estimate_unit": estimate_unit,
            ":started_at": page.is_started.unwrap_or_default().then_some(edited_at),
            ":completed_at": page.is_finished.then_some(edited_at),
            ":page_id": page.page_id.as_str(),
            ":created_at": page.created_at.as_second(),
            ":now": self.now,
        })?;
        *position = position_after(position);
        Ok(id.as_str().into())
    }

    /// Gives to the ticket `id` the link to its page, and those to the pull requests that this page has.
    fn save_links(&self, db: &Connection, id: &str, ticket: &FetchedTicket) -> Result<()> {
        self.save_link(db, id, ticket)?;
        let page = &ticket.page;
        let Some((pull_requests, are_all)) = self.pull_requests.of(page) else {
            return Ok(());
        };
        let mut is_changed = false;
        for pull_request in &pull_requests {
            let has_it: bool = db
                .prepare_cached(
                    "SELECT EXISTS (SELECT 1 FROM ticket_links WHERE ticket_id = ?1 AND ?2 IN (url, current_url))",
                )?
                .query_row([id, &pull_request.url], |row| row.get(0))?;
            if has_it {
                continue;
            }
            let link_id = new_link_id(db, pull_request.created_at, |created_at| {
                ItemId::of_notion_link(&page.page_id, &pull_request.url, created_at)
            })?;
            let link = links::parse(&pull_request.url)?;
            insert_link(db, &link_id, id, &link, pull_request.created_at)?;
            is_changed = true;
        }
        if are_all {
            let mut statement = db.prepare_cached(
                "SELECT id, url FROM ticket_links WHERE ticket_id = ?1 AND kind = 'github_pull'",
            )?;
            let links = statement
                .query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
            for (link_id, url) in links {
                let is_there = pull_requests.iter().any(|it| it.url == url);
                if !is_there && is_from_notion(&link_id, &page.page_id, &url) {
                    db.prepare_cached("DELETE FROM ticket_links WHERE id = ?1")?
                        .execute([&link_id])?;
                    is_changed = true;
                }
            }
        }
        if is_changed {
            self.touch(db, id)?;
        }
        Ok(())
    }

    /// Gives to the ticket `id` the link to its page, or what it shows if it has it.
    fn save_link(&self, db: &Connection, id: &str, ticket: &FetchedTicket) -> Result<()> {
        let page = &ticket.page;
        let known: Option<String> = db
            .prepare_cached("SELECT id FROM ticket_links WHERE ticket_id = ?1 AND notion_id = ?2")?
            .query_row([id, page.page_id.as_str()], |row| row.get(0))
            .optional()?;
        let link_id = match known {
            Some(link_id) => link_id,
            None => {
                let link_id = new_link_id(db, page.created_at, |created_at| {
                    ItemId::of_notion_page(&page.page_id, created_at)
                })?;
                insert_link(db, &link_id, id, &ticket.item.link, page.created_at)?;
                self.touch(db, id)?;
                link_id.as_str().into()
            }
        };
        save_item(db, &link_id, &ticket.item, self.now)?;
        Ok(())
    }

    /// Like its tags, its links are part of a ticket.
    fn touch(&self, db: &Connection, id: &str) -> Result<()> {
        db.prepare_cached("UPDATE tickets SET updated_at = ?2, updated_by = NULL WHERE id = ?1")?
            .execute((id, self.now))?;
        Ok(())
    }
}

/// The title of a ticket, unless its page has none.
fn title(page: &TicketPage) -> Option<&str> {
    Some(page.title.trim()).filter(|title| !title.is_empty())
}

/// The ticket that a page has in the workspace.
pub(super) enum Known {
    Live {
        id: String,
        current: Current,
    },
    /// Not to be created again.
    DeletedByUser,
    No,
}

/// Whether the page `page_id` has a ticket that isn't deleted.
pub(super) fn is_live(db: &Connection, page_id: &PageId) -> Result<bool> {
    Ok(matches!(known(db, page_id)?, Known::Live { .. }))
}

pub(super) fn known(db: &Connection, page_id: &PageId) -> Result<Known> {
    let ticket = db
        .prepare_cached(&format!(
            "SELECT id, chantier_id, sprint_id, EXISTS ({PLACED_SPRINT}) AS is_placed, deleted_at IS NOT NULL AS deleted
             FROM tickets
             WHERE notion_page_id = ?1
             ORDER BY deleted, created_at, id LIMIT 1"
        ))?
        .query_row([page_id.as_str()], |row| {
            Ok(if row.get("deleted")? {
                Known::DeletedByUser
            } else {
                Known::Live {
                    id: row.get("id")?,
                    current: Current {
                        chantier_id: row.get("chantier_id")?,
                        sprint_id: row.get("sprint_id")?,
                        is_placed: row.get("is_placed")?,
                    },
                }
            })
        })
        .optional()?;
    Ok(ticket.unwrap_or(Known::No))
}

/// Later by this much, a page gives another ID, still recognized as its own.
const NEXT_ID: SignedDuration = SignedDuration::from_millis(1);

/// The ID of the ticket to create for `page`, which teammates also get, or of the one to restore, with whether it's
/// that. A regular ticket can already have this ID, once its chantier was synced: it then gets the next one.
fn new_ticket_id(db: &Connection, page: &TicketPage) -> Result<(ItemId, bool)> {
    let mut created_at = page.created_at;
    loop {
        let id = ItemId::of_notion_page(&page.page_id, created_at)?;
        let is_deleted: Option<bool> = db
            .prepare_cached(
                "SELECT deleted_at IS NOT NULL AND notion_page_id IS NULL FROM tickets WHERE id = ?1",
            )?
            .query_row([id.as_str()], |row| row.get(0))
            .optional()?;
        match is_deleted {
            None => return Ok((id, false)),
            Some(true) => return Ok((id, true)),
            Some(false) => created_at = created_at.checked_add(NEXT_ID)?,
        }
    }
}

/// The ID that `id_at` gives to a link created at `created_at`, or later if another one already has it.
fn new_link_id(
    db: &Connection,
    mut created_at: Timestamp,
    id_at: impl Fn(Timestamp) -> Result<ItemId>,
) -> Result<ItemId> {
    loop {
        let id = id_at(created_at)?;
        let is_taken: bool = db
            .prepare_cached("SELECT EXISTS (SELECT 1 FROM ticket_links WHERE id = ?1)")?
            .query_row([id.as_str()], |row| row.get(0))?;
        if !is_taken {
            return Ok(id);
        }
        created_at = created_at.checked_add(NEXT_ID)?;
    }
}

fn insert_link(
    db: &Connection,
    id: &ItemId,
    ticket_id: &str,
    link: &ParsedLink,
    created_at: Timestamp,
) -> Result<()> {
    let github = link.github.as_ref();
    db.prepare_cached(
        "INSERT INTO ticket_links
         (id, ticket_id, kind, url, github_owner, github_repo, github_number, notion_id, created_at)
         VALUES (:id, :ticket_id, :kind, :url, :github_owner, :github_repo, :github_number, :notion_id, :created_at)",
    )?
    .execute(named_params! {
        ":id": id.as_str(),
        ":ticket_id": ticket_id,
        ":kind": link.kind.to_db(),
        ":url": link.url,
        ":github_owner": github.map(|github| &github.owner),
        ":github_repo": github.map(|github| &github.repo),
        ":github_number": github.map(|github| github.number),
        ":notion_id": link.notion.as_ref().map(|notion| &notion.id),
        ":created_at": created_at.as_second(),
    })?;
    Ok(())
}

/// Whether the link `id` to the pull request at `url`, of the synced ticket of the page `page_id`, comes from this page
/// rather than from a user.
pub(super) fn is_from_notion(id: &str, page_id: &PageId, url: &str) -> bool {
    ItemId::try_from(id.to_string()).is_ok_and(|id| id.is_of_notion_link(page_id, url))
}

/// What Notion decides of the ticket `id`: `None` for a regular one.
pub(super) fn notion_values(db: &Connection, id: &str) -> Result<Option<NotionValues>> {
    let values = db
        .prepare_cached(
            "SELECT json_extract(snapshot, '$.data.synced') AS synced,
                 COALESCE(estimate_unit = 'points', 0) AS has_points
             FROM tickets
             LEFT JOIN ticket_links ON ticket_id = tickets.id AND notion_id = notion_page_id
             WHERE tickets.id = ?1 AND notion_page_id IS NOT NULL",
        )?
        .query_row([id], |row| {
            Ok((
                row.get::<_, Option<String>>("synced")?,
                row.get("has_points")?,
            ))
        })
        .optional()?;
    let Some((synced, has_points)) = values else {
        return Ok(None);
    };
    // As if unknown if it's in another format, as for the snapshot
    let synced: Option<SyncedValues> = synced.and_then(|json| serde_json::from_str(&json).ok());
    Ok(Some(NotionValues::new(synced.as_ref(), has_points)))
}

/// Whether the sprint of the ticket `id` comes from Notion, and isn't over on the day `today`: it can't be changed then.
pub(super) fn is_sprint_locked(db: &Connection, id: &str, today: &Day) -> Result<bool> {
    let is_locked = db
        .prepare_cached(&format!(
            "SELECT EXISTS ({PLACED_SPRINT} AND sprints.end_day >= ?2) FROM tickets WHERE id = ?1"
        ))?
        .query_row([id, &today.raw], |row| row.get(0))
        .optional()?;
    Ok(is_locked.unwrap_or_default())
}

/// Whether the link `id` to `url` comes from the page `page_id` of its synced ticket, or is the one to this page: it's to
/// the page `notion_id`, if any.
pub(super) fn is_of_notion(
    id: &str,
    page_id: &str,
    url: &str,
    notion_id: Option<&str>,
) -> Result<bool> {
    Ok(notion_id == Some(page_id) || is_from_notion(id, &page_id.to_string().try_into()?, url))
}

/// Refuses to change the `name` of a synced ticket, which comes from Notion.
pub(super) fn from_notion(name: &str) -> TodaiError {
    TodaiError::CommandError(format!(
        "The {name} of this ticket comes from Notion: change it there"
    ))
}

/// Refuses to remove the link `id` if it comes from Notion, with its synced ticket.
pub(super) fn check_removal(db: &Connection, id: &str) -> Result<()> {
    let link: Option<(String, String, Option<String>)> = db
        .prepare_cached(
            "SELECT notion_page_id, url, notion_id FROM ticket_links
             JOIN tickets ON tickets.id = ticket_id
             WHERE ticket_links.id = ?1 AND notion_page_id IS NOT NULL",
        )?
        .query_row([id], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .optional()?;
    let Some((page_id, url, notion_id)) = link else {
        return Ok(());
    };
    if is_of_notion(id, &page_id, &url, notion_id.as_deref())? {
        return Err(TodaiError::CommandError(
            "This link comes from Notion: remove it there".into(),
        ));
    }
    Ok(())
}

/// Takes the synced ticket `id` out of the synchronization, as its page left: returns whether it's deleted, as nobody used
/// it. Else it becomes a regular one, out of its chantier, and of its sprint if Notion put it there.
pub(super) fn take_out(
    db: &Connection,
    id: &str,
    page_id: &PageId,
    now: DbTimestamp,
) -> Result<bool> {
    let is_deleted = is_unused(db, id, page_id)?;
    release(db, id, is_deleted, true, now)?;
    Ok(is_deleted)
}

/// Makes the synced ticket `id` a deleted one, or a regular one: out of where Notion put it if `leaves`.
fn release(
    db: &Connection,
    id: &str,
    is_deleted: bool,
    leaves: bool,
    now: DbTimestamp,
) -> Result<()> {
    db.prepare_cached(&format!(
        "UPDATE tickets
             SET notion_page_id = NULL,
                 deleted_at = CASE WHEN :is_deleted THEN :now END,
                 chantier_id = CASE WHEN :leaves AND NOT :is_deleted THEN NULL ELSE chantier_id END,
                 sprint_id = CASE
                     WHEN :leaves AND NOT :is_deleted AND EXISTS ({PLACED_SPRINT}) THEN NULL
                     ELSE sprint_id
                 END,
                 updated_at = :now,
                 updated_by = NULL
             WHERE id = :id"
    ))?
    .execute(named_params! {
        ":id": id,
        ":is_deleted": is_deleted,
        ":leaves": leaves,
        ":now": now,
    })?;
    Ok(())
}

/// Whether the synced ticket `id` of the page `page_id` only has what this page tells: todai can delete it, and create
/// it again.
pub(super) fn is_unused(db: &Connection, id: &str, page_id: &PageId) -> Result<bool> {
    // One that the user created, then synced, is theirs
    if !ItemId::try_from(id.to_string()).is_ok_and(|id| id.is_of_notion_page(page_id)) {
        return Ok(false);
    }
    let has_nothing: bool = db
        .prepare_cached(&format!(
            "SELECT day IS NULL AND description IS NULL AND assignee IS NULL AND NOT urgent
                 AND (sprint_id IS NULL OR EXISTS ({PLACED_SPRINT}))
                 AND (estimate IS NULL OR (estimate_unit = 'points' AND estimate IS (
                     SELECT json_extract(snapshot, '$.data.synced.weight') FROM ticket_links
                     WHERE ticket_id = tickets.id AND notion_id = ?2
                 )))
                 AND NOT EXISTS (
                     SELECT 1 FROM ticket_tags
                     JOIN tags ON tags.id = ticket_tags.tag_id AND tags.deleted_at IS NULL
                     WHERE ticket_id = tickets.id
                 )
             FROM tickets WHERE id = ?1"
        ))?
        .query_row([id, page_id.as_str()], |row| row.get(0))?;
    if !has_nothing {
        return Ok(false);
    }
    let mut statement = db.prepare_cached(
        "SELECT id, url FROM ticket_links WHERE ticket_id = ?1 AND notion_id IS NOT ?2",
    )?;
    let mut links = statement.query([id, page_id.as_str()])?;
    while let Some(link) = links.next()? {
        let (link_id, url): (String, String) = (link.get(0)?, link.get(1)?);
        if !is_from_notion(&link_id, page_id, &url) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The synced tickets that `scope` has in Notion, with their page.
pub(super) fn synced_tickets(db: &Connection, scope: &SyncScope) -> Result<Vec<(String, PageId)>> {
    let mut statement = db.prepare_cached(&format!(
        "SELECT id, notion_page_id FROM tickets
         WHERE {} AND notion_page_id IS NOT NULL AND deleted_at IS NULL
         ORDER BY created_at, id",
        scope.has_ticket()
    ))?;
    let rows = statement.query_map([scope.id()], |row| {
        Ok((row.get(0)?, row.get::<_, String>(1)?))
    })?;
    rows.map(|row| {
        let (id, page_id) = row?;
        Ok((id, page_id.try_into()?))
    })
    .collect()
}

/// What a stop does to the synced tickets.
#[derive(Serialize, Debug, Default, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncStop {
    #[serde(flatten)]
    pub departures: Departures,
    /// Those that another synced chantier or sprint has: they stay synced.
    pub synced: u32,
}

/// What `stop` would do.
pub(super) fn count_stop(db: &Connection, scope: &SyncScope) -> Result<SyncStop> {
    // Dropped, so rolled back
    let transaction = db.unchecked_transaction()?;
    stop(&transaction, std::slice::from_ref(scope), 0)
}

/// Stops the synchronization of `scopes`, those that are synced: the tickets that nobody used are deleted, and the others
/// stay where they are. Those that another synced chantier or sprint has stay synced. To call before they lose their page.
pub(super) fn stop(db: &Connection, scopes: &[SyncScope], now: DbTimestamp) -> Result<SyncStop> {
    // Before anything changes: whether they're unused depends on what is synced
    let mut tickets = Vec::new();
    let mut found = HashSet::new();
    let mut synced = Vec::new();
    for scope in scopes {
        let page_id: Option<String> = db
            .prepare_cached(&format!(
                "SELECT notion_page_id FROM {} WHERE id = ?1 AND sync_tickets",
                scope.table()
            ))?
            .query_row([scope.id()], |row| row.get(0))
            .optional()?
            .flatten();
        let Some(page_id) = page_id else {
            continue;
        };
        synced.push((scope, page_id));
        for (id, page_id) in synced_tickets(db, scope)? {
            if found.insert(id.clone()) {
                let is_unused = is_unused(db, &id, &page_id)?;
                tickets.push((id, is_unused));
            }
        }
    }
    if synced.is_empty() {
        return Ok(SyncStop::default());
    }
    for (scope, page_id) in synced {
        db.prepare_cached(&format!(
            "UPDATE {} SET sync_tickets = 0, updated_at = ?2, updated_by = NULL WHERE id = ?1",
            scope.table()
        ))?
        .execute((scope.id(), now))?;
        db.prepare_cached(&format!(
            "DELETE FROM {} WHERE page_id = ?1",
            scope.checks()
        ))?
        .execute([&page_id])?;
        db.prepare_cached("DELETE FROM sprint_outsiders WHERE sprint_page_id = ?1")?
            .execute([page_id])?;
    }
    let mut stopped = SyncStop::default();
    let mut is_still_synced = db.prepare_cached(&format!(
        "SELECT {} FROM tickets WHERE id = ?1",
        is_covered()
    ))?;
    for (id, is_unused) in tickets {
        if is_still_synced.query_row([&id], |row| row.get(0))? {
            stopped.synced += 1;
        } else {
            release(db, &id, is_unused, false, now)?;
            stopped.departures.count(is_unused);
        }
    }
    chantiers::delete_empty_added(db, now)?;
    Ok(stopped)
}

/// Stops the synchronization of all the chantiers and sprints, as `stop`.
pub(super) fn stop_all(db: &Connection, now: DbTimestamp) -> Result<()> {
    stop(db, &synced_scopes(db)?, now)?;
    Ok(())
}
