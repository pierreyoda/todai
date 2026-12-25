use jiff::{civil::Date, tz::TimeZone, Timestamp};
use serde::{Deserialize, Serialize};

use crate::{
    database::models::{DbChantier, DbColor, DbDay, DbNote, DbSprint, DbTag, DbTeamNote, DbTicket},
    errors::{Result, TodaiError},
    links::notion,
    models::integrations::TicketLink,
    notion::{chantiers::ChantierPage, snapshot::SyncedValues},
};

/// A ticket's day.
///
/// (De)serialized as a strict `YYYY-MM-DD` string, matching the frontend's `Day`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
#[serde(try_from = "DbDay", into = "DbDay")]
pub struct Day {
    /// Format: YYYY-MM-DD
    pub raw: DbDay,
    /// Midnight UTC of `raw`.
    pub timestamp: Timestamp,
}

impl TryFrom<DbDay> for Day {
    type Error = TodaiError;

    fn try_from(raw: DbDay) -> std::result::Result<Self, Self::Error> {
        let date: Date = raw.parse()?;
        // jiff also accepts e.g. `20261001` or `2026-10-01T10:00`: only keep the canonical form.
        if date.to_string() != raw {
            return Err(TodaiError::InvalidDay(raw));
        }
        let timestamp = date.to_zoned_datetime(TimeZone::UTC)?.timestamp();
        Ok(Self { raw, timestamp })
    }
}

impl From<Day> for DbDay {
    fn from(day: Day) -> Self {
        day.raw
    }
}

/// Which tickets a view shows, all in the order of the workspace.
#[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TicketScope {
    Day {
        day: Day,
    },
    /// The incomplete tickets having neither a day nor a sprint.
    Backlog,
    Sprint {
        id: String,
    },
    Chantier {
        id: String,
    },
}

/// Where a new ticket is planned: nowhere (in the backlog) by default.
#[derive(Deserialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct Planning {
    pub day: Option<Day>,
    pub sprint_id: Option<String>,
    pub chantier_id: Option<String>,
}

/// A ticket's estimate: either a duration or story points.
///
/// (De)serialized as `{ "unit": "minutes" | "points", "value": <positive integer> }`, matching the frontend's `Estimate`.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(
    tag = "unit",
    content = "value",
    rename_all = "lowercase",
    deny_unknown_fields
)]
pub enum Estimate {
    Minutes(u32),
    Points(u32),
}

impl Estimate {
    /// A day.
    pub const MAX_MINUTES: u32 = 24 * 60;
    pub const MAX_POINTS: u32 = 100;

    const DB_MINUTES: &str = "minutes";
    const DB_POINTS: &str = "points";

    /// Checks that the value is positive and within its unit's maximum.
    ///
    /// Not enforced when reading from the database, so that lowering a maximum never makes tickets unreadable.
    pub fn validate(self) -> Result<Self> {
        let (value, max) = match self {
            Self::Minutes(minutes) => (minutes, Self::MAX_MINUTES),
            Self::Points(points) => (points, Self::MAX_POINTS),
        };
        if value == 0 || value > max {
            return Err(TodaiError::InvalidEstimate(format!(
                "{self:?} is not between 1 and {max}"
            )));
        }
        Ok(self)
    }

    /// The `estimate` and `estimate_unit` columns.
    pub fn to_db(self) -> (u32, &'static str) {
        match self {
            Self::Minutes(minutes) => (minutes, Self::DB_MINUTES),
            Self::Points(points) => (points, Self::DB_POINTS),
        }
    }
}

/// From the `estimate` and `estimate_unit` columns, when set.
impl TryFrom<(u32, &str)> for Estimate {
    type Error = TodaiError;

    fn try_from((value, unit): (u32, &str)) -> std::result::Result<Self, Self::Error> {
        match unit {
            Self::DB_MINUTES => Ok(Self::Minutes(value)),
            Self::DB_POINTS => Ok(Self::Points(value)),
            _ => Err(TodaiError::InvalidEstimate(format!(
                "unknown unit {unit:?}"
            ))),
        }
    }
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Ticket {
    pub id: String,
    /// `None` while it's not planned on a day.
    pub day: Option<Day>,
    /// To resolve against the sprints, as `chantier_id` against the chantiers: one deleted or unknown is ignored.
    pub sprint_id: Option<String>,
    pub chantier_id: Option<String>,
    /// A GitHub username, in lowercase.
    pub assignee: Option<String>,
    pub title: String,
    pub description: Option<String>,
    pub completed: bool,
    pub position: String,
    pub estimate: Option<Estimate>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub completed_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    /// Shown as such, and in the board's "Urgent" column until started.
    pub urgent: bool,
    /// When it was started, i.e. put in the board's "Doing" column. Kept once completed, so that reopened, it's back
    /// there.
    pub started_at: Option<Timestamp>,
    /// IDs of its non-deleted tags, to resolve against `list_tags`: tags have a single source of truth on the
    /// frontend, so that renaming one doesn't require refetching tickets.
    pub tag_ids: Vec<String>,
    /// Its links, in the order they were added: unlike tags, each belongs to this ticket only.
    pub links: Vec<TicketLink>,
    /// Set if it's synced: its title, its completion and its chantier then come from this page.
    pub notion: Option<SyncedPage>,
}

/// The page in Notion of a synced ticket.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SyncedPage {
    pub page_id: String,
    /// What else comes from it.
    pub decides: NotionValues,
    /// Whether its sprint comes from it too: it can't be changed until this sprint ends.
    pub is_placed: bool,
}

/// What Notion decides of a synced ticket, besides its title, its completion and its chantier.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotionValues {
    /// Whether it's started. As for a page that Notion didn't tell about yet, e.g. added by a teammate.
    pub progress: bool,
    pub estimate: bool,
}

impl NotionValues {
    /// Those of a ticket whose page has the values `synced`, if Notion told about it: else, `has_points` tells whether
    /// it's estimated in points, which can only come from Notion then.
    pub fn new(synced: Option<&SyncedValues>, has_points: bool) -> Self {
        synced.map_or(
            Self {
                progress: true,
                estimate: has_points,
            },
            |synced| Self {
                progress: synced.has_progress,
                estimate: synced.weight.is_some(),
            },
        )
    }
}

impl TryFrom<DbTicket> for Ticket {
    type Error = TodaiError;

    fn try_from(ticket: DbTicket) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            id: ticket.id,
            day: ticket.day.map(Day::try_from).transpose()?,
            sprint_id: ticket.sprint_id,
            chantier_id: ticket.chantier_id,
            assignee: ticket.assignee,
            title: ticket.title,
            description: ticket.description,
            completed: ticket.completed_at.is_some(),
            // The columns are either both set, or both `NULL` for no estimate.
            estimate: match (ticket.estimate, ticket.estimate_unit.as_deref()) {
                (None, None) => None,
                (Some(value), Some(unit)) => Some((value, unit).try_into()?),
                (value, unit) => {
                    return Err(TodaiError::InvalidEstimate(format!(
                        "unexpected value {value:?} with unit {unit:?}"
                    )))
                }
            },
            position: ticket.position,
            created_at: Timestamp::from_second(ticket.created_at)?,
            updated_at: Timestamp::from_second(ticket.updated_at)?,
            completed_at: ticket
                .completed_at
                .map(Timestamp::from_second)
                .transpose()?,
            deleted_at: ticket.deleted_at.map(Timestamp::from_second).transpose()?,
            urgent: ticket.urgent == 1,
            started_at: ticket.started_at.map(Timestamp::from_second).transpose()?,
            tag_ids: Vec::new(),
            links: Vec::new(),
            // Known from its links
            notion: None,
        })
    }
}

/// A month's statistics about its non-deleted tickets.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TicketMonth {
    /// Format: YYYY-MM
    pub month: String,
    pub count: u32,
    pub completed_count: u32,
    /// Sum of the estimates in minutes.
    pub estimated_minutes: u32,
    /// Sum of the estimates in story points.
    pub estimated_points: u32,
}

/// A tag's color.
///
/// (De)serialized as a `#RRGGBB` string, matching the frontend's `Tag.color`.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(try_from = "String", into = "String")]
pub struct Color {
    pub raw: DbColor,
    /// Format: #RRGGBB (uppercase).
    pub rgb: String,
}

impl TryFrom<DbColor> for Color {
    type Error = TodaiError;

    fn try_from(raw: DbColor) -> std::result::Result<Self, Self::Error> {
        if raw > 0xFFFFFF {
            return Err(TodaiError::InvalidColor(format!("{raw:#X}")));
        }
        Ok(Self {
            raw,
            rgb: format!("#{raw:06X}"),
        })
    }
}

impl From<Color> for DbColor {
    fn from(color: Color) -> Self {
        color.raw
    }
}

impl TryFrom<String> for Color {
    type Error = TodaiError;

    fn try_from(rgb: String) -> std::result::Result<Self, Self::Error> {
        let raw = rgb
            .strip_prefix('#')
            .filter(|hex| hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()))
            .and_then(|hex| DbColor::from_str_radix(hex, 16).ok())
            .ok_or(TodaiError::InvalidColor(rgb))?;
        raw.try_into()
    }
}

impl From<Color> for String {
    fn from(color: Color) -> Self {
        color.rgb
    }
}

/// A tag, categorizing tickets.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Tag {
    pub id: String,
    pub name: String,
    pub color: Color,
    /// Number of non-deleted tickets with this tag. Only set by `list_tags`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub linked_tickets_count: Option<u32>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl TryFrom<DbTag> for Tag {
    type Error = TodaiError;

    fn try_from(tag: DbTag) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            id: tag.id,
            name: tag.name,
            color: tag.color.try_into()?,
            linked_tickets_count: None,
            created_at: Timestamp::from_second(tag.created_at)?,
            updated_at: Timestamp::from_second(tag.updated_at)?,
            deleted_at: tag.deleted_at.map(Timestamp::from_second).transpose()?,
        })
    }
}

/// How far a ticket is, for the progress of its sprint and of its chantier.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum ProgressState {
    Completed,
    /// Its status in Notion tells so: see `ticket_statuses`.
    AlmostDone,
    /// In progress: started, and neither completed nor almost done.
    Started,
    /// Still to do.
    Left,
    /// Not to be done anymore, whether it completed the ticket or not: its status in Notion tells so, as for `AlmostDone`.
    Cancelled,
}

/// How many tickets are as far, and weigh the same.
#[derive(Serialize, Debug, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WeightCount {
    pub state: ProgressState,
    /// Their estimate in points. `None` without one, or in minutes: the frontend tells what they then count as.
    pub weight: Option<u32>,
    pub count: u32,
}

/// How far a sprint or a chantier is: about its non-deleted tickets. Those that are only in `count` are still to do, and
/// the cancelled ones aren't in it.
#[derive(Serialize, Debug, Clone, Default, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    pub count: u32,
    pub completed_count: u32,
    pub almost_done_count: u32,
    pub started_count: u32,
    pub cancelled_count: u32,
    /// The same tickets, by weight, and the cancelled ones.
    pub weights: Vec<WeightCount>,
}

impl Progress {
    pub fn add(&mut self, tickets: WeightCount) {
        if tickets.state == ProgressState::Cancelled {
            self.cancelled_count += tickets.count;
        } else {
            self.count += tickets.count;
        }
        match tickets.state {
            ProgressState::Completed => self.completed_count += tickets.count,
            ProgressState::AlmostDone => self.almost_done_count += tickets.count,
            ProgressState::Started => self.started_count += tickets.count,
            ProgressState::Left | ProgressState::Cancelled => {}
        }
        self.weights.push(tickets);
    }
}

/// What the user sets of a sprint.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct SprintFields {
    pub name: String,
    pub goal: Option<String>,
    /// Inclusive, as is `end_day`.
    pub start_day: Day,
    pub end_day: Day,
}

/// A period that tickets are planned in, whether on one of its days or not.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Sprint {
    pub id: String,
    pub name: String,
    pub goal: Option<String>,
    /// Inclusive, as is `end_day`: which is before it in the rare case that a synchronization merged both so.
    pub start_day: Day,
    pub end_day: Day,
    #[serde(flatten)]
    pub progress: Progress,
    /// Once it ended, the tickets that the user is still to move or to complete.
    pub left_count: u32,
    /// Whether the tickets of its page in Notion are kept in it.
    pub sync_tickets: bool,
    /// Its page in Notion, which its name and its days then come from.
    pub notion: Option<SprintLink>,
}

/// The Notion page of a sprint.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SprintLink {
    pub url: String,
    /// Whether Notion still gives it.
    pub is_available: bool,
}

impl Sprint {
    /// `is_from_notion` tells whether the page that it has, if any, is available.
    pub fn new(
        sprint: DbSprint,
        progress: Progress,
        left_count: u32,
        is_from_notion: bool,
    ) -> Result<Self> {
        Ok(Self {
            id: sprint.id,
            name: sprint.name,
            goal: sprint.goal,
            start_day: sprint.start_day.try_into()?,
            end_day: sprint.end_day.try_into()?,
            progress,
            left_count,
            sync_tickets: sprint.sync_tickets,
            notion: sprint.notion_page_id.map(|page_id| SprintLink {
                url: notion::url(&page_id, None),
                is_available: is_from_notion,
            }),
        })
    }
}

/// What the user sets of a chantier.
#[derive(Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ChantierFields {
    pub name: String,
    /// Markdown.
    pub description: Option<String>,
    pub color: Color,
}

/// A body of work that tickets are part of, whenever they're planned.
#[derive(Serialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Chantier {
    pub id: String,
    pub name: String,
    /// Markdown.
    pub description: Option<String>,
    pub color: Color,
    pub completed_at: Option<Timestamp>,
    #[serde(flatten)]
    pub progress: Progress,
    /// Its page in Notion, which its name and its completion then come from.
    pub notion: Option<LinkedPage>,
    /// Whether it's only there for the tickets of a synced sprint: it's listed apart from those of the user.
    pub from_sprint: bool,
    /// Whether the user dismissed it once a synced sprint added it: it's out of their lists, but its tickets keep it.
    pub is_dismissed: bool,
}

/// The Notion page of a chantier, as last told by Notion.
#[derive(Serialize, Debug, Clone, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LinkedPage {
    pub page_id: String,
    pub url: String,
    /// Its last known values. `None` until Notion is asked, e.g. when a teammate added it.
    pub page: Option<ChantierPage>,
    /// Whether Notion still gives it.
    pub is_available: bool,
}

impl LinkedPage {
    /// `snapshot` and `fetch_error` as in `chantier_pages`.
    pub fn new(page_id: String, snapshot: Option<&str>, fetch_error: Option<&str>) -> Result<Self> {
        Ok(Self {
            url: notion::url(&page_id, None),
            page_id,
            page: snapshot.map(serde_json::from_str).transpose()?,
            is_available: fetch_error.is_none(),
        })
    }
}

impl Chantier {
    pub fn new(
        chantier: DbChantier,
        progress: Progress,
        notion: Option<LinkedPage>,
    ) -> Result<Self> {
        Ok(Self {
            id: chantier.id,
            name: chantier.name,
            description: chantier.description,
            color: chantier.color.try_into()?,
            completed_at: chantier
                .completed_at
                .map(Timestamp::from_second)
                .transpose()?,
            progress,
            notion,
            from_sprint: chantier.from_sprint,
            is_dismissed: chantier.dismissed_at.is_some(),
        })
    }
}

/// A day's note, in Markdown.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    pub day: Day,
    /// Never blank: a note emptied is deleted.
    pub content: String,
    /// Whether the user shares it with the team, if the workspace has one: published by the next push.
    pub shared: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<DbNote> for Note {
    type Error = TodaiError;

    fn try_from(note: DbNote) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            day: note.day.try_into()?,
            content: note.content,
            shared: note.shared,
            created_at: Timestamp::from_second(note.created_at)?,
            updated_at: Timestamp::from_second(note.updated_at)?,
        })
    }
}

/// The note that a teammate wrote for a day and shares, as of the last pull. Read-only.
#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct TeamNote {
    /// GitHub username, in lowercase.
    pub author: String,
    pub day: Day,
    /// Never blank.
    pub content: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl TryFrom<DbTeamNote> for TeamNote {
    type Error = TodaiError;

    fn try_from(note: DbTeamNote) -> std::result::Result<Self, Self::Error> {
        Ok(Self {
            author: note.author,
            day: note.day.try_into()?,
            content: note.content,
            created_at: Timestamp::from_second(note.created_at)?,
            updated_at: Timestamp::from_second(note.updated_at)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        database::models::DbTicket,
        models::core::{Estimate, Ticket},
    };

    #[test]
    fn estimate_serializes_with_its_unit() {
        let json = |estimate: Estimate| serde_json::to_value(estimate).unwrap();
        assert_eq!(
            json(Estimate::Minutes(90)),
            serde_json::json!({ "unit": "minutes", "value": 90 })
        );
        assert_eq!(
            json(Estimate::Points(3)),
            serde_json::json!({ "unit": "points", "value": 3 })
        );
    }

    #[test]
    fn estimate_deserializes_known_units_only() {
        let parse = |json: &str| serde_json::from_str::<Estimate>(json);
        assert_eq!(
            parse(r#"{ "unit": "minutes", "value": 30 }"#).unwrap(),
            Estimate::Minutes(30)
        );
        assert_eq!(
            parse(r#"{ "unit": "points", "value": 5 }"#).unwrap(),
            Estimate::Points(5)
        );
        assert!(parse(r#"{ "unit": "hours", "value": 1 }"#).is_err());
        assert!(parse(r#"{ "unit": "points", "value": -1 }"#).is_err());
        assert!(parse(r#"{ "unit": "points", "value": 1.5 }"#).is_err());
        assert!(parse(r#"{ "value": 1 }"#).is_err());
    }

    #[test]
    fn estimate_validates_its_bounds() {
        for valid in [
            Estimate::Minutes(1),
            Estimate::Minutes(Estimate::MAX_MINUTES),
            Estimate::Points(1),
            Estimate::Points(Estimate::MAX_POINTS),
        ] {
            assert_eq!(valid.validate().unwrap(), valid);
        }
        for invalid in [
            Estimate::Minutes(0),
            Estimate::Minutes(Estimate::MAX_MINUTES + 1),
            Estimate::Points(0),
            Estimate::Points(Estimate::MAX_POINTS + 1),
        ] {
            assert!(invalid.validate().is_err(), "{invalid:?}");
        }
    }

    #[test]
    fn estimate_round_trips_through_the_database_columns() {
        for estimate in [Estimate::Minutes(45), Estimate::Points(8)] {
            assert_eq!(Estimate::try_from(estimate.to_db()).unwrap(), estimate);
        }
    }

    #[test]
    fn estimate_rejects_unknown_database_units() {
        assert!(Estimate::try_from((3, "hours")).is_err());
        assert!(Estimate::try_from((3, "Minutes")).is_err());
    }

    fn db_ticket(estimate: Option<u32>, estimate_unit: Option<&str>) -> DbTicket {
        DbTicket {
            id: "019a0000-0000-7000-8000-000000000000".into(),
            day: Some("2026-10-04".into()),
            sprint_id: None,
            chantier_id: None,
            assignee: None,
            title: "Title".into(),
            description: None,
            position: "80".into(),
            estimate,
            estimate_unit: estimate_unit.map(Into::into),
            created_at: 0,
            updated_at: 0,
            completed_at: None,
            deleted_at: None,
            urgent: 0,
            started_at: None,
            notion_page_id: None,
        }
    }

    #[test]
    fn ticket_tells_whether_it_is_urgent_and_when_it_was_started() {
        let ticket = Ticket::try_from(DbTicket {
            urgent: 1,
            started_at: Some(60),
            ..db_ticket(None, None)
        })
        .unwrap();
        let json = serde_json::to_value(ticket).unwrap();
        assert_eq!(json["urgent"], true);
        // Ending with "At", so that the frontend reads it as a date (see `parseResponse`).
        assert_eq!(json["startedAt"], "1970-01-01T00:01:00Z");
        let not_started = Ticket::try_from(db_ticket(None, None)).unwrap();
        assert_eq!((not_started.urgent, not_started.started_at), (false, None));
    }

    #[test]
    fn ticket_reads_its_estimate_from_both_columns() {
        let estimate = |db_ticket| Ticket::try_from(db_ticket).unwrap().estimate;
        assert_eq!(estimate(db_ticket(None, None)), None);
        assert_eq!(
            estimate(db_ticket(Some(30), Some("minutes"))),
            Some(Estimate::Minutes(30))
        );
        assert_eq!(
            estimate(db_ticket(Some(3), Some("points"))),
            Some(Estimate::Points(3))
        );
    }

    #[test]
    fn ticket_rejects_inconsistent_estimate_columns() {
        assert!(Ticket::try_from(db_ticket(Some(3), None)).is_err());
        assert!(Ticket::try_from(db_ticket(None, Some("points"))).is_err());
        assert!(Ticket::try_from(db_ticket(Some(3), Some("hours"))).is_err());
    }
}
