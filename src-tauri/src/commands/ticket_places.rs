//! Where the synced tickets go: the sprint and the chantier that their Notion page tells, among those of the workspace.
//! No network.

use std::collections::{HashMap, HashSet};

use rusqlite::Connection;

use crate::{
    commands::sprint_teams::TeamChoice,
    errors::Result,
    models::core::Day,
    notion::{
        chantiers::ChantierPage,
        setup,
        tickets::{FetchedTicket, RelatedPages, TicketPage},
    },
    team::files::{DataSourceId, ItemId, PageId},
};

/// The sprint of a row of `tickets`, if Notion put this ticket in it, as SQL: its tickets are synced, and the page of the
/// ticket was in it when last read, without its teams leaving it out. Also when it wasn't read here, e.g. as a teammate did.
///
/// A sprint that a user picked for a synced ticket isn't given, whether it's synced or not.
pub(super) const PLACED_SPRINT: &str = "SELECT 1 FROM sprints
    WHERE sprints.id = tickets.sprint_id AND sprints.sync_tickets AND sprints.deleted_at IS NULL
        AND tickets.notion_page_id IS NOT NULL
        AND COALESCE((
            SELECT EXISTS (
                SELECT 1 FROM json_each(snapshot, '$.data.relatedPageIds')
                WHERE value = sprints.notion_page_id
                    AND value NOT IN (SELECT sprint_page_id FROM sprint_outsiders WHERE page_id = tickets.notion_page_id)
            )
            FROM ticket_links
            WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id AND snapshot IS NOT NULL
        ), 1)";

/// Whether the page of a row of `tickets`, synced or deleted since, is in a synced sprint that takes it, as SQL: maybe not the one that
/// the ticket is in, e.g. once the user moved it out of one that ended.
const IS_IN_SYNCED_SPRINT: &str = "EXISTS (
        SELECT 1 FROM ticket_links
        JOIN json_each(ticket_links.snapshot, '$.data.relatedPageIds') AS related
        JOIN sprints ON sprints.notion_page_id = related.value
        WHERE ticket_id = tickets.id AND notion_id = tickets.notion_page_id
            AND sprints.sync_tickets AND sprints.deleted_at IS NULL
            AND related.value NOT IN (SELECT sprint_page_id FROM sprint_outsiders WHERE page_id = tickets.notion_page_id)
    )";

/// Whether a synced chantier or a synced sprint has a row of `tickets`, as SQL: it stays synced then.
pub(super) fn is_covered() -> String {
    format!(
        "(
             EXISTS (
                 SELECT 1 FROM chantiers
                 WHERE chantiers.id = tickets.chantier_id AND chantiers.sync_tickets AND chantiers.deleted_at IS NULL
             )
             OR EXISTS ({PLACED_SPRINT})
             OR {IS_IN_SYNCED_SPRINT}
         )"
    )
}

/// Why the workspace has the chantier of a page: a ticket in several of them goes to the first kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ChantierKind {
    /// Its tickets are synced.
    Synced,
    /// The user has it.
    Linked,
    /// A synced sprint added it.
    Added,
}

#[derive(Debug, Clone)]
struct KnownChantier {
    id: String,
    kind: ChantierKind,
}

/// A sprint whose tickets are synced.
#[derive(Debug, Clone)]
struct SyncedSprint {
    id: String,
    page_id: PageId,
    start_day: String,
    end_day: String,
    /// `None` if it takes all its tickets.
    teams: Option<TeamChoice>,
}

impl SyncedSprint {
    /// Whether it takes the ticket of `page`, which Notion has in it. `None` if this page doesn't tell enough.
    fn takes(&self, page: &TicketPage) -> Option<bool> {
        match &self.teams {
            Some(teams) => teams.takes(page),
            None => Some(true),
        }
    }
}

/// The chantiers that a page of a ticket needs, as Notion gave them: `None` for one that the token can't read.
pub(super) type ReadChantiers = HashMap<PageId, Option<ChantierPage>>;

/// The chantiers and the sprints of a workspace that tickets can go to on a given day.
#[derive(Debug, Clone)]
pub(super) struct Places {
    chantiers: HashMap<PageId, KnownChantier>,
    /// The pages whose chantier the user deleted, or doesn't want linked anymore.
    refused: HashSet<PageId>,
    /// The end of the IDs of the chantiers, but for those that todai deleted on its own: one that came from a page, then
    /// lost its link, still tells this page.
    taken: HashSet<String>,
    /// The soonest first.
    sprints: Vec<SyncedSprint>,
    /// The database of the sprints.
    sprint_source: Option<DataSourceId>,
    today: Day,
    read: ReadChantiers,
    /// Whether the synchronization of a sprint is starting.
    is_starting: bool,
    /// The chantiers to add for the tickets placed until now.
    to_add: Vec<ChantierPage>,
}

/// Where a synced ticket is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Current {
    pub chantier_id: Option<String>,
    pub sprint_id: Option<String>,
    /// Whether Notion put it in this sprint.
    pub is_placed: bool,
}

/// What to do of the chantier or of the sprint of a ticket.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Move {
    /// It's where Notion tells, or the user's choice, or Notion doesn't tell.
    Stay,
    To(Option<String>),
}

impl Move {
    fn to(id: &str) -> Self {
        Self::To(Some(id.into()))
    }

    /// Where a new ticket goes.
    pub fn for_new(self) -> Option<String> {
        match self {
            Self::Stay => None,
            Self::To(id) => id,
        }
    }
}

/// What the page of a ticket tells about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Fate {
    /// Its page is in a synced chantier or in a synced sprint.
    Synced { chantier: Move, sprint: Move },
    /// Notion doesn't tell whether it still is, as its page has more relations than given: one that exists stays.
    Unknown { chantier: Move, sprint: Move },
    /// It isn't anymore.
    Leaves,
}

impl Places {
    pub fn load(db: &Connection, today: Day) -> Result<Self> {
        let mut chantiers = HashMap::new();
        let mut taken = HashSet::new();
        let mut refused = HashSet::new();
        // For a page with two chantiers, until a pull keeps one: the last row
        let mut statement = db.prepare_cached(
            "SELECT id, notion_page_id, sync_tickets, from_sprint, deleted_at IS NOT NULL AS is_deleted
             FROM chantiers
             ORDER BY sync_tickets, from_sprint DESC, created_at DESC, id DESC",
        )?;
        let mut rows = statement.query([])?;
        while let Some(row) = rows.next()? {
            let id: String = row.get("id")?;
            let page_id: Option<String> = row.get("notion_page_id")?;
            let (is_deleted, is_added): (bool, bool) =
                (row.get("is_deleted")?, row.get("from_sprint")?);
            // The one of a sprint loses its page when todai deletes it
            if !(is_deleted && is_added && page_id.is_none()) {
                taken.extend(ItemId::try_from(&*id).ok().map(|id| id.end().to_string()));
            }
            let Some(page_id) = page_id else {
                continue;
            };
            let page_id: PageId = page_id.try_into()?;
            if is_deleted {
                refused.insert(page_id);
                continue;
            }
            let kind = if row.get("sync_tickets")? {
                ChantierKind::Synced
            } else if is_added {
                ChantierKind::Added
            } else {
                ChantierKind::Linked
            };
            chantiers.insert(page_id, KnownChantier { id, kind });
        }
        let mut statement = db.prepare_cached(
            "SELECT page_id FROM notion_seen_pages WHERE unlinked_at IS NOT NULL",
        )?;
        for page_id in statement.query_map([], |row| row.get::<_, String>(0))? {
            refused.insert(page_id?.try_into()?);
        }

        let mut statement = db.prepare_cached(
            "SELECT id, notion_page_id, start_day, end_day, teams, team_people FROM sprints
             WHERE sync_tickets AND notion_page_id IS NOT NULL AND deleted_at IS NULL
             ORDER BY start_day, end_day, id",
        )?;
        let rows = statement.query_and_then([], |row| -> Result<_> {
            Ok(SyncedSprint {
                id: row.get("id")?,
                page_id: row.get::<_, String>("notion_page_id")?.try_into()?,
                start_day: row.get("start_day")?,
                end_day: row.get("end_day")?,
                teams: TeamChoice::read(row)?,
            })
        })?;
        let sprints = rows.collect::<Result<_>>()?;
        let sprint_source = setup::load_sprints(db)?.map(|sprints| sprints.data_source_id);
        Ok(Self {
            chantiers,
            refused,
            taken,
            sprints,
            sprint_source,
            today,
            read: HashMap::new(),
            is_starting: false,
            to_add: Vec::new(),
        })
    }

    /// With the chantiers that `chantiers_to_read` gave, once read.
    pub fn with_read(mut self, read: ReadChantiers) -> Self {
        self.read = read;
        self
    }

    /// As the synchronization of a sprint starts: even if it ended, it gets the tickets that have no sprint.
    pub fn starting(mut self) -> Self {
        self.is_starting = true;
        self
    }

    /// The chantiers to add for the tickets placed since the last time, with the ID that `place` gave.
    pub fn take_added(&mut self) -> Vec<ChantierPage> {
        std::mem::take(&mut self.to_add)
    }

    /// Where the ticket of `ticket`'s page goes, from `current` if it already exists.
    pub fn place(&mut self, ticket: &FetchedTicket, current: Option<&Current>) -> Result<Fate> {
        let page = &ticket.page;
        if ticket.is_in_trash() {
            return Ok(Fate::Leaves);
        }
        let is_in_sprint = self.sprints_of(page).next().is_some();
        let is_in_chantier = self
            .chantiers_of(page)
            .any(|chantier| chantier.kind == ChantierKind::Synced);
        if !is_in_sprint && !is_in_chantier && self.tells_all(page, current) {
            return Ok(Fate::Leaves);
        }
        let sprint = self.sprint(page, current);
        let chantier = if is_in_sprint {
            self.chantier(page, current)?
        } else {
            self.synced_chantier(page, current)
        };
        Ok(if is_in_sprint || is_in_chantier {
            Fate::Synced { chantier, sprint }
        } else {
            Fate::Unknown { chantier, sprint }
        })
    }

    /// The pages of the chantiers that `place` would need for `tickets`, but doesn't have: in the order of the tickets,
    /// once each.
    pub fn chantiers_to_read<'a>(
        &self,
        tickets: impl Iterator<Item = &'a FetchedTicket>,
    ) -> Vec<PageId> {
        let mut to_read = Vec::new();
        let mut found = HashSet::new();
        for ticket in tickets {
            let page = &ticket.page;
            if ticket.is_in_trash()
                || self.sprints_of(page).next().is_none()
                || self.chantiers_of(page).next().is_some()
            {
                continue;
            }
            for id in self.unknown_chantiers_of(page) {
                if !self.read.contains_key(id) && found.insert(id.clone()) {
                    to_read.push(id.clone());
                }
            }
        }
        to_read
    }

    /// Those that Notion has the ticket of `page` in, and that take it.
    fn sprints_of<'a>(&'a self, page: &'a TicketPage) -> impl Iterator<Item = &'a SyncedSprint> {
        self.told_synced(page)
            .filter(|sprint| sprint.takes(page) == Some(true))
    }

    fn told_synced<'a>(&'a self, page: &'a TicketPage) -> impl Iterator<Item = &'a SyncedSprint> {
        self.sprints
            .iter()
            .filter(|sprint| page.is_related_to(&sprint.page_id))
    }

    /// The pages of the synced sprints that Notion has the ticket of `page` in, with whether their teams leave it out:
    /// only those for which it's known.
    pub fn left_out<'a>(
        &'a self,
        page: &'a TicketPage,
    ) -> impl Iterator<Item = (&'a PageId, bool)> {
        self.told_synced(page)
            .filter_map(|sprint| Some((&sprint.page_id, !sprint.takes(page)?)))
    }

    /// Whether it's unknown if one of the synced sprints takes the ticket of `page`.
    fn is_unsure(&self, page: &TicketPage) -> bool {
        self.told_synced(page)
            .any(|sprint| sprint.takes(page).is_none())
    }

    /// Those of the workspace, in the order of Notion.
    fn chantiers_of<'a>(
        &'a self,
        page: &'a TicketPage,
    ) -> impl Iterator<Item = &'a KnownChantier> + Clone {
        let ids = page.chantiers.ids.iter();
        ids.filter_map(|id| self.chantiers.get(id))
    }

    /// Those that a synced sprint could add, in the order of Notion.
    fn unknown_chantiers_of<'a>(
        &'a self,
        page: &'a TicketPage,
    ) -> impl Iterator<Item = &'a PageId> {
        page.chantiers.ids.iter().filter(|id| {
            !self.chantiers.contains_key(*id)
                && !self.refused.contains(*id)
                && ItemId::end_of_notion_page(id).is_ok_and(|end| !self.taken.contains(&end))
        })
    }

    /// Whether `page`, which is in no synced chantier and in no synced sprint as far as it tells, is in none for sure.
    fn tells_all(&self, page: &TicketPage, current: Option<&Current>) -> bool {
        if !page.chantiers.is_complete || self.is_unsure(page) {
            return false;
        }
        if self.sprints.is_empty() {
            return true;
        }
        match self.told_sprints(page) {
            Some(sprints) => sprints.is_complete,
            // Without a relation to the sprints anymore, all their tickets would leave at once
            None => !current.is_some_and(|current| current.is_placed),
        }
    }

    /// The sprints that `page` tells, synced or not. `None` if no column does.
    fn told_sprints(&self, page: &TicketPage) -> Option<RelatedPages> {
        page.related_in(self.sprint_source.as_ref()?)
    }

    fn sprint(&self, page: &TicketPage, current: Option<&Current>) -> Move {
        let current_id = current.and_then(|current| current.sprint_id.as_deref());
        let is_placed = current.is_some_and(|current| current.is_placed);
        let mut of_page = self.sprints_of(page).peekable();
        if of_page.peek().is_none() {
            // What the user picked stays
            let is_out = is_placed
                && !self.is_unsure(page)
                && self.told_sprints(page).is_some_and(|it| it.is_complete);
            return if is_out { Move::To(None) } else { Move::Stay };
        }
        let of_page: Vec<_> = of_page.collect();
        let is_current = |sprint: &&&SyncedSprint| Some(&*sprint.id) == current_id;
        let is_in_one = of_page.iter().any(|sprint| is_current(&sprint));
        if page.is_finished && is_in_one {
            return Move::Stay;
        }
        let today = &self.today.raw;
        let is_open =
            |sprint: &&&SyncedSprint| sprint.start_day <= *today && *today <= sprint.end_day;
        let open = of_page.iter().filter(is_open);
        if let Some(sprint) = open.clone().find(is_current).or(open.clone().next()) {
            return Move::to(&sprint.id);
        }
        if let Some(sprint) = of_page.iter().find(|sprint| sprint.start_day > *today) {
            return Move::to(&sprint.id);
        }
        // One that ended only takes the tickets that nobody put elsewhere
        let is_free = match current {
            None => true,
            Some(_) if is_in_one => false,
            Some(_) => is_placed || (self.is_starting && current_id.is_none()),
        };
        match of_page.iter().max_by_key(|sprint| &sprint.end_day) {
            Some(sprint) if is_free => Move::to(&sprint.id),
            _ => Move::Stay,
        }
    }

    /// The chantier of a ticket that's only in synced chantiers.
    fn synced_chantier(&self, page: &TicketPage, current: Option<&Current>) -> Move {
        self.best_chantier(page, current, ChantierKind::Synced)
            .map_or(Move::Stay, |id| Move::to(&id))
    }

    /// The best chantier of `page` up to the kind `last`: the current one if it's as good.
    fn best_chantier(
        &self,
        page: &TicketPage,
        current: Option<&Current>,
        last: ChantierKind,
    ) -> Option<String> {
        let current = current.and_then(|current| current.chantier_id.as_deref());
        let kind = self.chantiers_of(page).map(|it| it.kind).min()?;
        if kind > last {
            return None;
        }
        let mut as_good = self.chantiers_of(page).filter(|it| it.kind == kind);
        let first = as_good.clone().next()?;
        let same = as_good.find(|it| Some(&*it.id) == current);
        Some(same.unwrap_or(first).id.clone())
    }

    /// The chantier of a ticket in a synced sprint: a new one if the workspace has none of those of `page`.
    fn chantier(&mut self, page: &TicketPage, current: Option<&Current>) -> Result<Move> {
        if let Some(id) = self.best_chantier(page, current, ChantierKind::Added) {
            return Ok(Move::to(&id));
        }
        let mut is_known = page.chantiers.is_complete;
        let mut added = None;
        for page_id in self.unknown_chantiers_of(page) {
            match self.read.get(page_id) {
                Some(Some(chantier)) => {
                    added = Some(chantier.clone());
                    break;
                }
                Some(None) => {}
                None => is_known = false,
            }
        }
        if let Some(chantier) = added {
            let id = ItemId::of_notion_page(&chantier.page_id, chantier.created_at)?;
            let known = KnownChantier {
                id: id.as_str().into(),
                kind: ChantierKind::Added,
            };
            self.chantiers.insert(chantier.page_id.clone(), known);
            self.to_add.push(chantier);
            return Ok(Move::to(id.as_str()));
        }
        Ok(if is_known { Move::To(None) } else { Move::Stay })
    }
}

#[cfg(test)]
#[path = "ticket_places_tests.rs"]
pub(super) mod tests;
