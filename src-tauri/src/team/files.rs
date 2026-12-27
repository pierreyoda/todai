//! The files of a team folder: their types, their validation, and their paths.
//!
//! They're strict, as they come from a storage where anyone in the team can write anything: a file with a missing,
//! unknown or incorrect field is refused as a whole, rather than read in part then written back without the rest. A new
//! field thus needs a new `FORMAT_VERSION`, once teams have files without it.

use std::{
    collections::{BTreeMap, HashSet},
    fmt,
    str::FromStr,
};

use fractional_index::FractionalIndex;
use jiff::Timestamp;
use serde::{
    de::{Error as _, MapAccess, Visitor},
    Deserialize, Deserializer, Serialize,
};
use serde_json::{Map, Value};
use url::Url;
use uuid::Uuid;

use crate::{
    errors::{Result, TodaiError},
    links,
    models::core::{Color, Day, Estimate},
};

/// The version of the format this version of todai writes, and the newest one it reads.
pub const FORMAT_VERSION: u32 = 1;

fn invalid(reason: impl Into<String>) -> TodaiError {
    TodaiError::InvalidTeamData(reason.into())
}

/// A text that's always valid, however it was made: (de)serialized as a string, refused if `$is_valid` refuses it.
macro_rules! checked_text {
    ($(#[$meta:meta])* $name:ident, $expected:literal, $is_valid:expr) => {
        $(#[$meta])*
        #[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
        #[serde(try_from = "String", into = "String")]
        pub struct $name(String);

        impl $name {
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl TryFrom<String> for $name {
            type Error = TodaiError;

            fn try_from(text: String) -> Result<Self> {
                let is_valid: fn(&str) -> bool = $is_valid;
                if is_valid(&text) {
                    Ok(Self(text))
                } else {
                    Err(invalid(format!("{text:?} is not {}", $expected)))
                }
            }
        }

        impl TryFrom<&str> for $name {
            type Error = TodaiError;

            fn try_from(text: &str) -> Result<Self> {
                text.to_string().try_into()
            }
        }

        impl std::str::FromStr for $name {
            type Err = TodaiError;

            fn from_str(text: &str) -> std::result::Result<Self, Self::Err> {
                Self::try_from(text)
            }
        }

        impl From<$name> for String {
            fn from(text: $name) -> Self {
                text.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

checked_text!(
    /// The ID of an item: a UUIDv7, in lowercase and with its hyphens, as it's also a file name.
    ItemId,
    "a UUIDv7 in lowercase",
    |text| Uuid::try_parse(text)
        .is_ok_and(|id| id.get_version_num() == 7 && id.hyphenated().to_string() == text)
);

impl ItemId {
    /// The ID of the chantier, of the ticket or of the sprint that comes from the Notion page `page`, created at `created_at`, and of
    /// the link of this ticket: always the same one, for two members who get this page to have one item, not two.
    pub fn of_notion_page(page: &PageId, created_at: Timestamp) -> Result<Self> {
        let page = Uuid::try_parse(page.as_str()).map_err(|error| invalid(error.to_string()))?;
        let mut end = [0; 10];
        end.copy_from_slice(&page.as_bytes()[6..]);
        Self::of_notion(created_at, end)
    }

    /// What all the IDs that `of_notion_page` gives for `page` have in common, as `end` tells.
    pub fn end_of_notion_page(page: &PageId) -> Result<String> {
        Ok(Self::of_notion_page(page, Timestamp::UNIX_EPOCH)?
            .end()
            .into())
    }

    /// Whether it's an ID that `of_notion_page` gives, rather than the one of an item that a user added.
    pub fn is_of_notion_page(&self, page: &PageId) -> bool {
        Self::of_notion_page(page, Timestamp::UNIX_EPOCH).is_ok_and(|id| id.end() == self.end())
    }

    /// The ID of the link to `url` that the ticket of the Notion page `page` gets from this page, for something created
    /// at `created_at`: always the same one too.
    pub fn of_notion_link(page: &PageId, url: &str, created_at: Timestamp) -> Result<Self> {
        Self::of_notion(created_at, Self::end_of_notion_link(page, url))
    }

    /// Whether it's the ID that `of_notion_link` gives, rather than the one of a link that a user added.
    pub fn is_of_notion_link(&self, page: &PageId, url: &str) -> bool {
        Self::of_notion(Timestamp::UNIX_EPOCH, Self::end_of_notion_link(page, url))
            .is_ok_and(|id| id.end() == self.end())
    }

    /// What follows its time, on 48 bits.
    pub fn end(&self) -> &str {
        &self.as_str()["00000000-0000-".len()..]
    }

    /// A FNV-1a hash: it only has to spread, and to never change.
    fn end_of_notion_link(page: &PageId, url: &str) -> [u8; 10] {
        const OFFSET: u128 = 0x6c62_272e_07bb_0142_62b8_2175_6295_c58d;
        const PRIME: u128 = 0x0000_0000_0100_0000_0000_0000_0000_013b;
        let bytes = page.as_str().bytes().chain(*b" ").chain(url.bytes());
        let hash = bytes.fold(OFFSET, |hash, byte| {
            (hash ^ u128::from(byte)).wrapping_mul(PRIME)
        });
        let mut end = [0; 10];
        end.copy_from_slice(&hash.to_be_bytes()[6..]);
        end
    }

    fn of_notion(created_at: Timestamp, end: [u8; 10]) -> Result<Self> {
        let millis = u64::try_from(created_at.as_millisecond()).map_err(|_| {
            invalid(format!(
                "{created_at} is not when a Notion page was created"
            ))
        })?;
        let id = uuid::Builder::from_unix_timestamp_millis(millis, &end).into_uuid();
        id.hyphenated().to_string().try_into()
    }
}

checked_text!(
    /// The ID of a Notion page: 32 lowercase hexadecimal digits, as in the links of tickets.
    PageId,
    "the ID of a Notion page",
    |text| is_uuid(text) && text.len() == 32
);

checked_text!(
    /// The ID of a Notion database (of its data source, in Notion's terms): a UUID, as Notion writes it.
    DataSourceId,
    "the ID of a Notion database",
    |text| is_uuid(text) && text.len() == 36
);

checked_text!(
    /// The ID of someone in Notion: a UUID, as Notion writes it.
    PersonId,
    "the ID of a Notion user",
    |text| is_uuid(text) && text.len() == 36
);

/// Whether `text` is a UUID in lowercase, with its hyphens or without them.
fn is_uuid(text: &str) -> bool {
    Uuid::try_parse(text)
        .is_ok_and(|id| id.simple().to_string() == text || id.hyphenated().to_string() == text)
}

checked_text!(
    /// A GitHub username, in lowercase, as it's also a file name and a folder name.
    ///
    /// Slightly more than what GitHub accepts today: its older usernames can end with a hyphen or have several in a
    /// row, and those that companies manage have an underscore (`octocat_acme`).
    Login,
    "a GitHub username in lowercase",
    |text| {
        (1..=39).contains(&text.len())
            && text.starts_with(|c: char| c.is_ascii_lowercase() || c.is_ascii_digit())
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
    }
);

checked_text!(
    /// Format: YYYY-MM
    Month,
    "a month (YYYY-MM)",
    |text| {
        text.len() == 7
            && text.bytes().enumerate().all(|(i, b)| match i {
                4 => b == b'-',
                _ => b.is_ascii_digit(),
            })
            && ("01"..="12").contains(&&text[5..])
    }
);

checked_text!(
    /// A ticket's place in the order of the workspace: a fractional index key.
    Position,
    "a position",
    // Its digits first: `from_string` panics on some other characters, and ignores the last one of an odd number.
    |text| {
        text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
            && text.len() % 2 == 0
            && FractionalIndex::from_string(text).is_ok()
    }
);

checked_text!(
    /// The address of a link, as the user added it: http(s) only, so that opening it never runs anything.
    LinkUrl,
    "a web address",
    // With its scheme, which `links::parse` can do without
    |text| {
        Url::parse(text).is_ok_and(|url| matches!(url.scheme(), "http" | "https"))
            && text.trim() == text
            && links::parse(text).is_ok()
    }
);

/// A moment in UTC, with a precision of one second.
///
/// (De)serialized as a strict `YYYY-MM-DDTHH:MM:SSZ` string.
#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(try_from = "String", into = "String")]
pub struct Moment(Timestamp);

impl Moment {
    /// The length of `YYYY-MM-DDTHH:MM:SSZ`: years with more digits, or negative, are refused.
    const LENGTH: usize = 20;

    /// From a Unix timestamp in seconds, as in the database.
    pub fn from_second(second: i64) -> Result<Self> {
        let timestamp = Timestamp::from_second(second)?;
        if timestamp.to_string().len() != Self::LENGTH {
            return Err(invalid(format!("{timestamp} is not a date after year 0")));
        }
        Ok(Self(timestamp))
    }

    pub fn as_second(self) -> i64 {
        self.0.as_second()
    }

    /// Its month, in UTC.
    pub fn month(self) -> Month {
        Month(self.0.to_string()[..7].to_string())
    }
}

impl TryFrom<String> for Moment {
    type Error = TodaiError;

    fn try_from(text: String) -> Result<Self> {
        text.parse::<Timestamp>()
            .ok()
            .filter(|timestamp| text.len() == Self::LENGTH && timestamp.to_string() == text)
            .map(Self)
            .ok_or_else(|| {
                invalid(format!(
                    "{text:?} is not a UTC date and time (YYYY-MM-DDTHH:MM:SSZ)"
                ))
            })
    }
}

impl From<Moment> for String {
    fn from(moment: Moment) -> Self {
        moment.0.to_string()
    }
}

/// Reads a field that can be `null`, but must be there: serde otherwise reads a missing one as `None`.
fn nullable<'de, D, T>(deserializer: D) -> std::result::Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::deserialize(deserializer)
}

/// `team.json`: the team itself.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TeamInfo {
    pub format_version: u32,
    pub id: ItemId,
    pub name: String,
    pub created_at: Moment,
}

/// `members/<login>.json`: only written by this member.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Member {
    pub login: Login,
    /// GitHub's ID of the user, which stays the same when they change their username.
    pub github_id: i64,
    #[serde(deserialize_with = "nullable")]
    pub name: Option<String>,
}

/// `tags/<id>.json`
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TagFile {
    pub id: ItemId,
    pub name: String,
    pub color: Color,
    pub created_at: Moment,
    pub updated_at: Moment,
    pub updated_by: Login,
    #[serde(deserialize_with = "nullable")]
    pub deleted_at: Option<Moment>,
}

/// `sprints/<id>.json`
///
/// That it ends before it starts isn't an error: merging one changed by each side can lead there.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SprintFile {
    pub id: ItemId,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub goal: Option<String>,
    /// The page it comes from, if it's from Notion.
    #[serde(deserialize_with = "nullable")]
    pub notion_page_id: Option<PageId>,
    /// Whether it has the tickets of its page: only if it has one.
    pub sync_tickets: bool,
    /// Those that it has of them, only if it has a page. `None` for all of them: the field isn't written then, as before
    /// there was one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teams: Option<SprintTeams>,
    /// The people whose own tickets it has whatever their teams, sorted. Only with `teams`, and not written if empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub team_people: Vec<PersonId>,
    /// Inclusive, as is `end_day`.
    pub start_day: Day,
    pub end_day: Day,
    pub created_at: Moment,
    pub updated_at: Moment,
    pub updated_by: Login,
    #[serde(deserialize_with = "nullable")]
    pub deleted_at: Option<Moment>,
}

/// The teams whose tickets a sprint has, as a column of the tickets relates them to the pages of the teams.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SprintTeams {
    pub column: NotionName,
    /// Sorted by ID. `None` for all of them, even those that Notion gets later.
    #[serde(deserialize_with = "nullable")]
    pub picked: Option<Vec<PickedTeam>>,
    /// Whether it also has the tickets that have no team.
    pub without_team: bool,
}

impl SprintTeams {
    /// Whether no ticket is left out.
    pub fn are_all(&self) -> bool {
        self.picked.is_none() && self.without_team
    }

    /// Puts its teams in their order, once each.
    pub fn sort(&mut self) {
        if let Some(picked) = &mut self.picked {
            picked.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
            picked.dedup_by(|a, b| a.id == b.id);
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PickedTeam {
    /// Its page in Notion.
    pub id: PageId,
    /// When it was picked. Can be empty, as in Notion.
    pub name: String,
}

/// `chantiers/<id>.json`
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ChantierFile {
    pub id: ItemId,
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub description: Option<String>,
    /// The page it comes from, if it's from Notion: kept once deleted.
    #[serde(deserialize_with = "nullable")]
    pub notion_page_id: Option<PageId>,
    /// Whether it has the tickets of its page: only if it has one.
    pub sync_tickets: bool,
    /// Whether it's only there for the tickets of a synced sprint: only if it has a page whose tickets aren't synced.
    pub from_sprint: bool,
    pub color: Color,
    #[serde(deserialize_with = "nullable")]
    pub completed_at: Option<Moment>,
    pub created_at: Moment,
    pub updated_at: Moment,
    pub updated_by: Login,
    #[serde(deserialize_with = "nullable")]
    pub deleted_at: Option<Moment>,
}

/// `notion.json`: the Notion databases that the chantiers, the tickets and the sprints of the team come from. There's
/// none until a member picks one.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotionFile {
    /// One field, for the columns of two databases to never be mixed by a merge. `None` once it's not used anymore.
    #[serde(deserialize_with = "nullable")]
    pub database: Option<NotionDatabase>,
    /// One field too. `None` until the tickets of a chantier are synced.
    #[serde(deserialize_with = "nullable")]
    pub tickets: Option<NotionTickets>,
    /// One field too. `None` until a member picks it.
    #[serde(deserialize_with = "nullable")]
    pub sprints: Option<NotionSprints>,
    pub created_at: Moment,
    pub updated_at: Moment,
    pub updated_by: Login,
}

/// A Notion database, and which of its columns tell what of a chantier.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotionDatabase {
    pub data_source_id: DataSourceId,
    /// Can be empty, as in Notion.
    pub title: String,
    pub status_column: NotionName,
    #[serde(deserialize_with = "nullable")]
    pub type_column: Option<NotionName>,
    #[serde(deserialize_with = "nullable")]
    pub lead_column: Option<NotionName>,
    #[serde(deserialize_with = "nullable")]
    pub due_column: Option<NotionName>,
    #[serde(deserialize_with = "nullable")]
    pub ticket_count_column: Option<NotionName>,
    /// The options of the status column for the chantiers that are complete: at least one, sorted by ID.
    pub finished_options: Vec<NotionName>,
}

/// The Notion database of the tickets, and which of its columns tell what of a ticket.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotionTickets {
    pub data_source_id: DataSourceId,
    /// Can be empty, as in Notion.
    pub title: String,
    /// The relation to the chantiers of a ticket.
    pub chantier_column: NotionName,
    pub status_column: NotionName,
    #[serde(deserialize_with = "nullable")]
    pub people_column: Option<NotionName>,
    #[serde(deserialize_with = "nullable")]
    pub weight_column: Option<NotionName>,
    /// The relation to the GitHub pull requests of a ticket.
    #[serde(deserialize_with = "nullable")]
    pub pull_request_column: Option<NotionName>,
    /// The options of the status column for the tickets that are complete: at least one, sorted by ID.
    pub finished_options: Vec<NotionName>,
}

/// The Notion database of the sprints, and which of its columns tell when they are.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotionSprints {
    pub data_source_id: DataSourceId,
    /// Can be empty, as in Notion.
    pub title: String,
    pub start_column: NotionName,
    /// `None` if the start column has both days.
    #[serde(deserialize_with = "nullable")]
    pub end_column: Option<NotionName>,
}

/// A column of a Notion database, or an option of one: by its ID, which stays the same when it's renamed, with its name
/// when it was picked.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotionName {
    pub id: String,
    pub name: String,
}

/// How many people Team Recap can have.
pub const MAX_RECAP_PEOPLE: usize = 100;

/// `recap.json`: the people of Team Recap. There's none until a member picks someone.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecapFile {
    /// In the order of their columns.
    pub people: Vec<RecapFilePerson>,
    pub created_at: Moment,
    pub updated_at: Moment,
    pub updated_by: Login,
}

/// Someone of Team Recap, who may not be in the team, nor on GitHub.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RecapFilePerson {
    pub id: PersonId,
    /// As in Notion when a member last changed the people.
    pub name: String,
    #[serde(deserialize_with = "nullable")]
    pub github_login: Option<Login>,
}

/// `tickets/<YYYY-MM>/<id>.json`, in the month of `created_at`.
///
/// Its sprint, its chantier and its tags may be deleted, or unknown: they're kept as they are.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TicketFile {
    pub id: ItemId,
    pub title: String,
    #[serde(deserialize_with = "nullable")]
    pub description: Option<String>,
    #[serde(deserialize_with = "nullable")]
    pub day: Option<Day>,
    #[serde(deserialize_with = "nullable")]
    pub sprint_id: Option<ItemId>,
    #[serde(deserialize_with = "nullable")]
    pub chantier_id: Option<ItemId>,
    #[serde(deserialize_with = "nullable")]
    pub assignee: Option<Login>,
    /// Sorted, as they have no order.
    pub tag_ids: Vec<ItemId>,
    /// In the order they were added.
    pub links: Vec<LinkFile>,
    /// The page it comes from, if it's synced with Notion. A link to a page isn't enough.
    #[serde(deserialize_with = "nullable")]
    pub notion_page_id: Option<PageId>,
    #[serde(deserialize_with = "nullable")]
    pub estimate: Option<Estimate>,
    pub urgent: bool,
    pub position: Position,
    #[serde(deserialize_with = "nullable")]
    pub started_at: Option<Moment>,
    #[serde(deserialize_with = "nullable")]
    pub completed_at: Option<Moment>,
    pub created_at: Moment,
    pub created_by: Login,
    pub updated_at: Moment,
    pub updated_by: Login,
    #[serde(deserialize_with = "nullable")]
    pub deleted_at: Option<Moment>,
}

/// A link of a ticket. What it points to comes from its address.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LinkFile {
    pub id: ItemId,
    pub url: LinkUrl,
    pub created_at: Moment,
}

/// `notes/<login>/<YYYY-MM>.json`: the notes of a month that their author shares, and only those.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NotesFile {
    pub author: Login,
    pub month: Month,
    #[serde(deserialize_with = "one_note_per_day")]
    pub notes: BTreeMap<Day, SharedNote>,
}

impl NotesFile {
    pub fn empty(author: Login, month: Month) -> Self {
        Self {
            author,
            month,
            notes: BTreeMap::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SharedNote {
    /// Markdown, never blank.
    pub content: String,
    pub created_at: Moment,
    pub updated_at: Moment,
}

/// Refuses two notes for the same day (e.g. left by someone resolving a merge by hand), of which serde would silently
/// drop the first one.
fn one_note_per_day<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<BTreeMap<Day, SharedNote>, D::Error> {
    struct Notes;

    impl<'de> Visitor<'de> for Notes {
        type Value = BTreeMap<Day, SharedNote>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("notes by day")
        }

        fn visit_map<A: MapAccess<'de>>(
            self,
            mut map: A,
        ) -> std::result::Result<Self::Value, A::Error> {
            let mut notes = BTreeMap::new();
            while let Some((day, note)) = map.next_entry::<Day, SharedNote>()? {
                let raw = day.raw.clone();
                if notes.insert(day, note).is_some() {
                    return Err(A::Error::custom(format!("it has two notes for {raw}")));
                }
            }
            Ok(notes)
        }
    }

    deserializer.deserialize_map(Notes)
}

/// Where a file is in the team folder.
///
/// It can only be made of checked parts: a path read from a storage never leads out of the folder.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TeamPath {
    Team,
    Member(Login),
    Tag(ItemId),
    Sprint(ItemId),
    Chantier(ItemId),
    /// The month is that of its creation, in UTC.
    Ticket(Month, ItemId),
    Notes(Login, Month),
    Notion,
    Recap,
}

impl fmt::Display for TeamPath {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Team => write!(f, "team.json"),
            Self::Member(login) => write!(f, "members/{login}.json"),
            Self::Tag(id) => write!(f, "tags/{id}.json"),
            Self::Sprint(id) => write!(f, "sprints/{id}.json"),
            Self::Chantier(id) => write!(f, "chantiers/{id}.json"),
            Self::Ticket(month, id) => write!(f, "tickets/{month}/{id}.json"),
            Self::Notes(author, month) => write!(f, "notes/{author}/{month}.json"),
            Self::Notion => write!(f, "notion.json"),
            Self::Recap => write!(f, "recap.json"),
        }
    }
}

impl FromStr for TeamPath {
    type Err = TodaiError;

    /// Only accepts the paths `Display` writes: anything else isn't a file of todai's.
    fn from_str(path: &str) -> Result<Self> {
        let parts: Option<Vec<&str>> = path
            .strip_suffix(".json")
            .map(|path| path.split('/').collect());
        match parts.as_deref() {
            Some(["team"]) => Ok(Self::Team),
            Some(["notion"]) => Ok(Self::Notion),
            Some(["recap"]) => Ok(Self::Recap),
            Some(["members", login]) => Ok(Self::Member((*login).try_into()?)),
            Some(["tags", id]) => Ok(Self::Tag((*id).try_into()?)),
            Some(["sprints", id]) => Ok(Self::Sprint((*id).try_into()?)),
            Some(["chantiers", id]) => Ok(Self::Chantier((*id).try_into()?)),
            Some(["tickets", month, id]) => {
                Ok(Self::Ticket((*month).try_into()?, (*id).try_into()?))
            }
            Some(["notes", author, month]) => {
                Ok(Self::Notes((*author).try_into()?, (*month).try_into()?))
            }
            _ => Err(invalid(format!("{path:?} is not a file of a team folder"))),
        }
    }
}

/// A file of a team folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TeamFile {
    Team(TeamInfo),
    Member(Member),
    Tag(TagFile),
    Sprint(SprintFile),
    Chantier(ChantierFile),
    Ticket(TicketFile),
    Notes(NotesFile),
    Notion(Box<NotionFile>),
    Recap(RecapFile),
}

impl TeamFile {
    /// Reads the file at `path`, whose content is `text`.
    pub fn parse(path: &TeamPath, text: &str) -> Result<Self> {
        if *path == TeamPath::Team {
            check_format_version(text)?;
        }
        let mut deserializer = serde_json::Deserializer::from_str(text);
        Self::decode(path, &mut deserializer)
            .and_then(|file| deserializer.end().map(|()| file))
            .map_err(TodaiError::from)
            .and_then(|file| file.checked_at(path))
            .map_err(|error| incorrect(path, &error))
    }

    /// The file at `path` with these fields, as `fields` returns them.
    pub fn from_fields(path: &TeamPath, mut fields: Map<String, Value>) -> Result<Self> {
        if matches!(path, TeamPath::Notes(..)) {
            let (notes, mut others): (Map<_, _>, Map<_, _>) =
                fields.into_iter().partition(|(field, _)| is_day(field));
            others.insert(NOTES.into(), Value::Object(notes));
            fields = others;
        }
        Self::decode(path, Value::Object(fields))
            .map_err(TodaiError::from)
            .and_then(|file| file.checked_at(path))
            .map_err(|error| incorrect(path, &error))
    }

    fn decode<'de, D: Deserializer<'de>>(
        path: &TeamPath,
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        match path {
            TeamPath::Team => TeamInfo::deserialize(deserializer).map(Self::Team),
            TeamPath::Member(_) => Member::deserialize(deserializer).map(Self::Member),
            TeamPath::Tag(_) => TagFile::deserialize(deserializer).map(Self::Tag),
            TeamPath::Sprint(_) => SprintFile::deserialize(deserializer).map(Self::Sprint),
            TeamPath::Chantier(_) => ChantierFile::deserialize(deserializer).map(Self::Chantier),
            TeamPath::Ticket(..) => TicketFile::deserialize(deserializer).map(Self::Ticket),
            TeamPath::Notes(..) => NotesFile::deserialize(deserializer).map(Self::Notes),
            TeamPath::Notion => Box::deserialize(deserializer).map(Self::Notion),
            TeamPath::Recap => RecapFile::deserialize(deserializer).map(Self::Recap),
        }
    }

    /// Its content, always the same bytes for the same data. Fails rather than writing what `parse` would refuse.
    pub fn to_text(&self) -> Result<String> {
        let file = self
            .clone()
            .checked()
            .map_err(|error| incorrect(&self.path(), &error))?;
        let mut text = match &file {
            Self::Team(file) => serde_json::to_string_pretty(file),
            Self::Member(file) => serde_json::to_string_pretty(file),
            Self::Tag(file) => serde_json::to_string_pretty(file),
            Self::Sprint(file) => serde_json::to_string_pretty(file),
            Self::Chantier(file) => serde_json::to_string_pretty(file),
            Self::Ticket(file) => serde_json::to_string_pretty(file),
            Self::Notes(file) => serde_json::to_string_pretty(file),
            Self::Notion(file) => serde_json::to_string_pretty(file),
            Self::Recap(file) => serde_json::to_string_pretty(file),
        }?;
        text.push('\n');
        Ok(text)
    }

    /// Its fields, by their name in the file. Each shared note is one, by its day, for them to be merged one by one.
    pub fn fields(&self) -> Result<Map<String, Value>> {
        let value = match self {
            Self::Team(file) => serde_json::to_value(file),
            Self::Member(file) => serde_json::to_value(file),
            Self::Tag(file) => serde_json::to_value(file),
            Self::Sprint(file) => serde_json::to_value(file),
            Self::Chantier(file) => serde_json::to_value(file),
            Self::Ticket(file) => serde_json::to_value(file),
            Self::Notes(file) => serde_json::to_value(file),
            Self::Notion(file) => serde_json::to_value(file),
            Self::Recap(file) => serde_json::to_value(file),
        }?;
        let Value::Object(mut fields) = value else {
            return Err(invalid("it has no fields"));
        };
        if let (Self::Notes(_), Some(Value::Object(notes))) = (self, fields.remove(NOTES)) {
            fields.extend(notes);
        }
        Ok(fields)
    }

    pub fn path(&self) -> TeamPath {
        match self {
            Self::Team(_) => TeamPath::Team,
            Self::Member(member) => TeamPath::Member(member.login.clone()),
            Self::Tag(tag) => TeamPath::Tag(tag.id.clone()),
            Self::Sprint(sprint) => TeamPath::Sprint(sprint.id.clone()),
            Self::Chantier(chantier) => TeamPath::Chantier(chantier.id.clone()),
            Self::Ticket(ticket) => TeamPath::Ticket(ticket.created_at.month(), ticket.id.clone()),
            Self::Notes(notes) => TeamPath::Notes(notes.author.clone(), notes.month.clone()),
            Self::Notion(_) => TeamPath::Notion,
            Self::Recap(_) => TeamPath::Recap,
        }
    }

    fn checked_at(self, path: &TeamPath) -> Result<Self> {
        let expected = self.path();
        if expected != *path {
            return Err(invalid(format!("its content is that of {expected}")));
        }
        self.checked()
    }

    /// Checks what the types of its fields don't, and puts its lists in their order.
    pub(super) fn checked(mut self) -> Result<Self> {
        match &mut self {
            Self::Team(team) => {
                if team.format_version != FORMAT_VERSION {
                    return Err(invalid(format!(
                        "unknown format version {}",
                        team.format_version
                    )));
                }
                not_blank("name", &team.name)?;
            }
            Self::Member(member) => {
                if member.github_id <= 0 {
                    return Err(invalid("its githubId is not positive"));
                }
            }
            Self::Tag(tag) => not_blank("name", &tag.name)?,
            Self::Sprint(sprint) => {
                not_blank("name", &sprint.name)?;
                // Not an error: as for a chantier
                sprint.sync_tickets &= sprint.notion_page_id.is_some();
                sprint.teams = sprint
                    .teams
                    .take()
                    .filter(|_| sprint.notion_page_id.is_some());
                match &mut sprint.teams {
                    Some(teams) => {
                        teams.sort();
                        let people = &mut sprint.team_people;
                        people.sort_by(|a, b| a.as_str().cmp(b.as_str()));
                        people.dedup();
                    }
                    None => sprint.team_people.clear(),
                }
            }
            Self::Chantier(chantier) => {
                not_blank("name", &chantier.name)?;
                // Not an error: one side can unlink it while the other one starts to sync its tickets.
                chantier.sync_tickets &= chantier.notion_page_id.is_some();
                // One that todai deleted on its own lost its page, but can come back: unlike those that a user deleted
                let can_be_added =
                    chantier.notion_page_id.is_some() || chantier.deleted_at.is_some();
                chantier.from_sprint &= can_be_added && !chantier.sync_tickets;
            }
            Self::Ticket(ticket) => {
                not_blank("title", &ticket.title)?;
                ticket.estimate.map(Estimate::validate).transpose()?;

                ticket.tag_ids.sort();
                if ticket.tag_ids.windows(2).any(|ids| ids[0] == ids[1]) {
                    return Err(invalid("it has the same tag twice"));
                }
                // By ID to find duplicates, then as they're shown
                ticket.links.sort_by(|a, b| a.id.cmp(&b.id));
                if ticket
                    .links
                    .windows(2)
                    .any(|links| links[0].id == links[1].id)
                {
                    return Err(invalid("two of its links have the same ID"));
                }
                ticket.links.sort_by_key(|link| link.created_at);
            }
            Self::Notes(notes) => {
                for (day, note) in &notes.notes {
                    if day.raw.get(..7) != Some(notes.month.as_str()) {
                        return Err(invalid(format!("{} is not in its month", day.raw)));
                    }
                    not_blank("content", &note.content)?;
                }
            }
            Self::Notion(notion) => {
                if let Some(database) = &mut notion.database {
                    database.check()?;
                }
                if let Some(tickets) = &mut notion.tickets {
                    tickets.check()?;
                }
                if let Some(sprints) = &notion.sprints {
                    sprints.check()?;
                }
            }
            Self::Recap(recap) => recap.check()?,
        }
        Ok(self)
    }
}

impl NotionDatabase {
    /// Checks what the types of its fields don't, and puts its finished statuses in their order.
    pub(crate) fn check(&mut self) -> Result<()> {
        let columns = [
            Some(&self.status_column),
            self.type_column.as_ref(),
            self.lead_column.as_ref(),
            self.due_column.as_ref(),
            self.ticket_count_column.as_ref(),
        ];
        check_setup(columns, &mut self.finished_options)
    }
}

impl NotionTickets {
    /// As `NotionDatabase::check`.
    pub(crate) fn check(&mut self) -> Result<()> {
        let columns = [
            Some(&self.chantier_column),
            Some(&self.status_column),
            self.people_column.as_ref(),
            self.weight_column.as_ref(),
            self.pull_request_column.as_ref(),
        ];
        check_setup(columns, &mut self.finished_options)
    }
}

impl NotionSprints {
    /// Checks what the types of its fields don't.
    pub(crate) fn check(&self) -> Result<()> {
        not_blank("column ID", &self.start_column.id)?;
        if let Some(end) = &self.end_column {
            not_blank("column ID", &end.id)?;
            if end.id == self.start_column.id {
                return Err(invalid("its sprints start and end in the same column"));
            }
        }
        Ok(())
    }
}

impl RecapFile {
    /// Checks what the types of its fields don't.
    fn check(&self) -> Result<()> {
        if self.people.len() > MAX_RECAP_PEOPLE {
            return Err(invalid(format!(
                "it has more than {MAX_RECAP_PEOPLE} people"
            )));
        }
        let (mut ids, mut logins) = (HashSet::new(), HashSet::new());
        for person in &self.people {
            not_blank("name of a person", &person.name)?;
            if !ids.insert(&person.id) {
                return Err(invalid("it has the same person twice"));
            }
            let is_new = |login| logins.insert(login);
            if !person.github_login.as_ref().is_none_or(is_new) {
                return Err(invalid("two of its people have the same GitHub username"));
            }
        }
        Ok(())
    }
}

/// Checks the picked `columns` of a database, and its `finished` statuses, which it sorts.
fn check_setup<const N: usize>(
    columns: [Option<&NotionName>; N],
    finished: &mut [NotionName],
) -> Result<()> {
    for column in columns.into_iter().flatten() {
        not_blank("column ID", &column.id)?;
    }
    if finished.is_empty() {
        return Err(invalid("it has no finished status"));
    }
    for option in finished.iter() {
        not_blank("option ID", &option.id)?;
    }
    finished.sort_by(|a, b| a.id.cmp(&b.id));
    if finished.windows(2).any(|pair| pair[0].id == pair[1].id) {
        return Err(invalid("it has the same finished status twice"));
    }
    Ok(())
}

/// The field of the shared notes in their file.
const NOTES: &str = "notes";

/// Whether `field`, as in `TeamFile::fields`, is a shared note: it's then named by its day.
pub(super) fn is_day(field: &str) -> bool {
    field.starts_with(|c: char| c.is_ascii_digit())
}

fn not_blank(field: &str, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        return Err(invalid(format!("its {field} is empty")));
    }
    Ok(())
}

pub(super) fn incorrect(path: &TeamPath, cause: &TodaiError) -> TodaiError {
    TodaiError::InvalidTeamFile {
        path: path.to_string(),
        cause: cause.to_string(),
    }
}

/// Checks that `team.json` isn't from a newer version of todai, before anything else in it: such a version can have
/// changed all the rest. Any other problem is left to `TeamFile::parse`.
fn check_format_version(text: &str) -> Result<()> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Version {
        format_version: u64,
    }

    match serde_json::from_str::<Version>(text) {
        Ok(Version { format_version }) if format_version > u64::from(FORMAT_VERSION) => {
            Err(TodaiError::NewerTeamFormat(format_version))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        super::testing::{
            file_with, parse, path, FILES, OTHER, PAGE, TICKET, TICKET_PAGE, TICKET_PATH,
        },
        *,
    };

    /// Reads the file at `at` of `FILES` after `change`.
    fn parse_changed(at: &str, change: impl FnOnce(&mut Map<String, Value>)) -> Result<TeamFile> {
        let (_, text) = FILES.into_iter().find(|(path, _)| *path == at).unwrap();
        let mut fields: Map<String, Value> = serde_json::from_str(text).unwrap();
        change(&mut fields);
        TeamFile::parse(&path(at), &Value::Object(fields).to_string())
    }

    fn parse_with(at: &str, field: &str, value: Value) -> Result<TeamFile> {
        parse_changed(at, |fields| {
            fields.insert(field.into(), value);
        })
    }

    #[test]
    fn every_file_is_written_as_it_was_read() {
        for (at, text) in FILES {
            let file = parse(at, text);
            assert_eq!(file.to_text().unwrap(), text, "{at}");
            assert_eq!(file.path().to_string(), at);
            assert_eq!(
                TeamFile::from_fields(&path(at), file.fields().unwrap()).unwrap(),
                file
            );
        }
    }

    #[test]
    fn the_same_data_gives_the_same_bytes_however_it_was_written() {
        for (at, text) in FILES {
            // On one line, and with its fields in another order
            let fields: BTreeMap<String, Value> = serde_json::from_str(text).unwrap();
            let rewritten = serde_json::to_string(&fields).unwrap();
            assert_ne!(rewritten, text);
            assert_eq!(parse(at, &rewritten).to_text().unwrap(), text, "{at}");
        }

        let link = |id: &str, at: &str| json!({ "id": id, "url": "https://example.org/", "createdAt": at });
        let ids = ["b", "a", "c"].map(|end| format!("0194a0c0-0000-7000-8000-00000000000{end}"));
        let [b, a, c] = &ids;
        let unordered = parse_changed(TICKET_PATH, |fields| {
            fields.insert("tagIds".into(), json!([b, a, c]));
            let (early, late) = ("2026-12-21T00:00:00Z", "2026-12-22T00:00:00Z");
            fields.insert(
                "links".into(),
                json!([link(a, late), link(c, early), link(b, early)]),
            );
        });
        let fields = unordered.unwrap().fields().unwrap();
        assert_eq!(fields["tagIds"], json!([a, b, c]));
        let links = fields["links"].as_array().unwrap().iter();
        let links: Vec<&str> = links.map(|link| link["id"].as_str().unwrap()).collect();
        assert_eq!(links, [b, c, a]);
    }

    #[test]
    fn a_missing_an_unknown_or_an_incorrect_field_is_refused() {
        for (at, text) in FILES {
            let fields: Map<String, Value> = serde_json::from_str(text).unwrap();
            for field in fields.keys() {
                let missing = parse_changed(at, |fields| {
                    fields.remove(field);
                });
                let error = missing.unwrap_err().to_string();
                assert!(
                    error.contains(&format!("missing field `{field}`")),
                    "{at}: {error}"
                );
                // No field is a list of numbers
                assert!(parse_with(at, field, json!([1])).is_err(), "{at}: {field}");
            }
            assert!(parse_with(at, "color2", json!("red")).is_err(), "{at}");
        }
    }

    #[test]
    fn an_incorrect_file_tells_its_path_and_why() {
        for text in ["", "{", "null", "[]", "<<<<<<< HEAD"] {
            for (at, _) in FILES {
                assert!(TeamFile::parse(&path(at), text).is_err(), "{at}: {text}");
            }
        }
        let (at, text) = FILES[0];
        assert!(TeamFile::parse(&path(at), &format!("{text}{text}")).is_err());

        let error = parse_with(TICKET_PATH, "urgent", json!("yes")).unwrap_err();
        let TodaiError::InvalidTeamFile { path, cause } = error else {
            panic!("Unexpected error {error:?}");
        };
        assert_eq!(path, TICKET_PATH);
        assert!(cause.contains("expected a boolean"), "{cause}");
    }

    #[test]
    fn sprints_do_not_start_and_end_in_the_same_column() {
        let start = json!({ "id": "a", "name": "Days" });
        let with_end = |end: Value| {
            let sprints = json!({
                "dataSourceId": "3c5d8e21-7a4b-4c19-9e06-1f2a3b4c5d6e", "title": "", "startColumn": start,
                "endColumn": end,
            });
            parse_with("notion.json", "sprints", sprints)
        };
        assert!(with_end(Value::Null).is_ok());
        assert!(with_end(json!({ "id": "b", "name": "Days" })).is_ok());
        assert!(with_end(start.clone()).is_err());
        assert!(with_end(json!({ "id": " ", "name": "Days" })).is_err());
    }

    #[test]
    fn incorrect_values_are_refused() {
        let tag = FILES[1].0;
        for (at, field, value) in [
            ("members/octocat.json", "githubId", json!(0)),
            ("team.json", "name", json!(" ")),
            ("team.json", "formatVersion", json!(0)),
            (tag, "name", json!("")),
            (tag, "color", json!("red")),
            (tag, "updatedBy", json!("Octocat")),
            (TICKET_PATH, "title", json!("\n")),
            (TICKET_PATH, "day", json!("2027-1-5")),
            (TICKET_PATH, "day", json!("2027-02-30")),
            (TICKET_PATH, "sprintId", json!("12")),
            (TICKET_PATH, "tagIds", json!([OTHER, OTHER])),
            (
                TICKET_PATH,
                "estimate",
                json!({ "unit": "points", "value": 0 }),
            ),
            (
                TICKET_PATH,
                "estimate",
                json!({ "unit": "points", "value": 101 }),
            ),
            (
                TICKET_PATH,
                "estimate",
                json!({ "unit": "hours", "value": 1 }),
            ),
            (
                TICKET_PATH,
                "estimate",
                json!({ "unit": "points", "value": 1, "of": 2 }),
            ),
            // Not hexadecimal, of an odd length, without its last byte, and made to break its parser
            (TICKET_PATH, "position", json!("xy")),
            (TICKET_PATH, "position", json!("800")),
            (TICKET_PATH, "position", json!("81")),
            (TICKET_PATH, "position", json!("€80")),
            (TICKET_PATH, "position", json!("")),
            // With a fraction, in another time zone, without one, and out of range
            (TICKET_PATH, "startedAt", json!("2026-12-22T08:00:00.5Z")),
            (TICKET_PATH, "startedAt", json!("2026-12-22T08:00:00+01:00")),
            (TICKET_PATH, "startedAt", json!("2026-12-22T08:00:00")),
            (TICKET_PATH, "startedAt", json!("-000001-12-22T08:00:00Z")),
        ] {
            assert!(
                parse_with(at, field, value.clone()).is_err(),
                "{at}: {field} {value}"
            );
        }

        for url in [
            "javascript:alert(1)",
            "file:///etc/passwd",
            "example.org",
            "",
            " https://example.org/",
        ] {
            let links = json!([{ "id": OTHER, "url": url, "createdAt": "2026-12-22T08:00:00Z" }]);
            assert!(parse_with(TICKET_PATH, "links", links).is_err(), "{url}");
        }
        let link = json!({ "id": OTHER, "url": "https://example.org/", "createdAt": "2026-12-22T08:00:00Z" });
        assert!(parse_with(TICKET_PATH, "links", json!([link])).is_ok());
        assert!(parse_with(TICKET_PATH, "links", json!([link, link])).is_err());
    }

    #[test]
    fn the_people_of_the_recap_are_there_once() {
        let id = |number: usize| format!("0194a0c0-0000-7000-8000-{number:012}");
        let person = |number: usize, login: Value| json!({ "id": id(number), "name": "Ada Benali", "githubLogin": login });
        let read = |people: Vec<Value>| parse_with("recap.json", "people", json!(people));
        let many = |count: usize| {
            (0..count)
                .map(|number| person(number, Value::Null))
                .collect()
        };
        assert!(read(vec![]).is_ok());
        assert!(read(many(MAX_RECAP_PEOPLE)).is_ok());
        assert!(read(many(MAX_RECAP_PEOPLE + 1)).is_err());
        // In their order, not in the one of their IDs
        let ordered = read(vec![person(2, json!("ada")), person(1, json!("hubot"))]).unwrap();
        let people = ordered.fields().unwrap()["people"].clone();
        assert_eq!(
            people,
            json!([person(2, json!("ada")), person(1, json!("hubot"))])
        );

        for incorrect in [
            vec![person(1, Value::Null), person(1, Value::Null)],
            vec![person(1, json!("ada")), person(2, json!("ada"))],
            vec![person(1, json!("Ada"))],
            vec![json!({ "id": id(1), "name": " ", "githubLogin": null })],
            vec![json!({ "id": id(1).replace('-', ""), "name": "Ada", "githubLogin": null })],
            vec![json!({ "id": id(1), "name": "Ada" })],
            vec![
                json!({ "id": id(1), "name": "Ada", "githubLogin": null, "email": "a@example.org" }),
            ],
        ] {
            assert!(read(incorrect.clone()).is_err(), "{incorrect:?}");
        }
    }

    #[test]
    fn an_incorrect_file_is_never_written() {
        let TeamFile::Ticket(mut ticket) = parse(TICKET_PATH, FILES[4].1) else {
            panic!("Not a ticket");
        };
        ticket.title = String::new();
        assert!(TeamFile::Ticket(ticket).to_text().is_err());
    }

    #[test]
    fn a_file_must_have_the_id_of_its_name() {
        for (at, _) in &FILES[1..5] {
            let error = parse_with(at, "id", json!(OTHER)).unwrap_err().to_string();
            assert!(error.contains("its content is that of"), "{error}");
        }
        assert!(parse_with("members/octocat.json", "login", json!("hubot")).is_err());
        assert!(parse_with("notes/octocat/2026-12.json", "author", json!("hubot")).is_err());
    }

    #[test]
    fn a_ticket_stays_in_the_utc_month_of_its_creation() {
        // Another day keeps its path
        let moved = parse_with(TICKET_PATH, "day", json!("2027-06-01")).unwrap();
        assert_eq!(moved.path().to_string(), TICKET_PATH);
        assert!(parse_with(TICKET_PATH, "createdAt", json!("2027-01-01T00:00:00Z")).is_err());

        for (text, month) in [
            ("2026-12-31T23:59:59Z", "2026-12"),
            ("2027-01-01T00:00:00Z", "2027-01"),
        ] {
            let moment = Moment::try_from(text.to_string()).unwrap();
            assert_eq!(moment.month().as_str(), month);
            assert_eq!(Moment::from_second(moment.as_second()).unwrap(), moment);
        }
        assert!(Moment::from_second(i64::MAX).is_err());
        assert!(Moment::from_second(-100_000_000_000).is_err());
    }

    #[test]
    fn the_same_page_always_gives_the_same_chantier() {
        let page: PageId = PAGE.try_into().unwrap();
        let at = |text: &str| ItemId::of_notion_page(&page, text.parse().unwrap());
        let id = at("2026-12-21T21:18:00Z").unwrap();
        // The time, then the end of the page's ID around the version and the variant of a UUIDv7
        assert_eq!(id.as_str(), "01a29a77-eb40-7a57-9d6c-3f1f0c5a9e22");
        assert_eq!(at("2026-12-21T21:18:00Z").unwrap(), id);
        assert_ne!(at("2026-12-21T21:18:00.001Z").unwrap(), id);
        let other: PageId = PAGE.replace("9e22", "9e23").try_into().unwrap();
        let created_at = "2026-12-21T21:18:00Z".parse().unwrap();
        assert_ne!(ItemId::of_notion_page(&other, created_at).unwrap(), id);
        assert!(at("1969-12-31T23:59:59Z").is_err());
    }

    #[test]
    fn the_same_link_of_a_page_always_has_the_same_id() {
        let of = |page: &str, url: &str, at: &str| {
            ItemId::of_notion_link(&page.try_into().unwrap(), url, at.parse().unwrap()).unwrap()
        };
        let (url, at) = (
            "https://github.com/octocat/hello-world/pull/42",
            "2026-12-21T21:18:00Z",
        );
        let id = of(PAGE, url, at);
        // Shared with teammates: it can never change.
        assert_eq!(id.as_str(), "01a29a77-eb40-7858-9b2a-f6ce0fb08b87");
        let (page, other): (PageId, PageId) =
            (PAGE.try_into().unwrap(), TICKET_PAGE.try_into().unwrap());
        assert!(id.is_of_notion_link(&page, url));
        assert!(of(PAGE, url, "2026-12-22T08:00:00Z").is_of_notion_link(&page, url));
        assert!(!id.is_of_notion_link(&other, url));
        assert!(!id.is_of_notion_link(&page, &url.replace("42", "43")));
    }

    #[test]
    fn a_chantier_has_the_id_of_a_page_or_none() {
        let at = FILES[3].0;
        assert!(parse_with(at, "notionPageId", Value::Null).is_ok());
        for refused in [
            "",
            "0b7c1f7a",
            &PAGE.to_uppercase(),
            "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e22",
            "https://www.notion.so/0b7c1f7a2f0e4a579d6c3f1f0c5a9e22",
        ] {
            let read = parse_with(at, "notionPageId", json!(refused));
            assert!(read.is_err(), "{refused:?}");
        }
    }

    #[test]
    fn only_a_chantier_with_a_page_has_its_tickets_synced() {
        let read = parse_with(FILES[3].0, "notionPageId", Value::Null).unwrap();
        assert_eq!(read.fields().unwrap()["syncTickets"], json!(false));
        let read = parse_with(FILES[2].0, "notionPageId", Value::Null).unwrap();
        assert_eq!(read.fields().unwrap()["syncTickets"], json!(false));
        assert!(parse_with(TICKET_PATH, "notionPageId", json!(TICKET_PAGE)).is_ok());
        assert!(parse_with(TICKET_PATH, "notionPageId", json!("0b7c")).is_err());
    }

    #[test]
    fn only_a_chantier_of_notion_without_synced_tickets_is_from_a_sprint() {
        let mark = |changes: Value| {
            let read = file_with(FILES[3].0, changes);
            read.fields().unwrap()["fromSprint"].clone()
        };
        let is_kept = json!({ "syncTickets": false, "fromSprint": true });
        assert_eq!(mark(is_kept), json!(true));
        assert_eq!(mark(json!({ "fromSprint": true })), json!(false));
        let unlinked = json!({ "notionPageId": null, "syncTickets": false, "fromSprint": true,
            "deletedAt": null });
        assert_eq!(mark(unlinked), json!(false));
        // It can come back
        let deleted = json!({ "notionPageId": null, "syncTickets": false, "fromSprint": true,
            "deletedAt": "2026-12-22T10:00:00Z" });
        assert_eq!(mark(deleted), json!(true));
    }

    #[test]
    fn a_ticket_database_has_its_relation_and_a_finished_status() {
        let (at, text) = FILES[5];
        let setup: Value = serde_json::from_str(text).unwrap();
        let read = |field: &str, value: Value| {
            let mut tickets = setup["tickets"].clone();
            tickets[field] = value;
            parse_with(at, "tickets", tickets)
        };
        assert!(parse_with(at, "tickets", Value::Null).is_ok());
        assert!(read("peopleColumn", Value::Null).is_ok());
        assert!(read("weightColumn", json!({ "id": "wG", "name": "Points" })).is_ok());
        assert!(read("weightColumn", json!({ "id": " ", "name": "Points" })).is_err());
        for required in ["chantierColumn", "statusColumn", "dataSourceId"] {
            assert!(read(required, Value::Null).is_err(), "{required}");
        }
        assert!(read("finishedOptions", json!([])).is_err());
    }

    #[test]
    fn a_notion_database_has_its_columns_and_a_finished_status() {
        let (at, text) = FILES[5];
        let setup: Value = serde_json::from_str(text).unwrap();
        let read = |changes: Value| {
            let mut database = setup["database"].clone();
            for (field, value) in changes.as_object().unwrap() {
                database[field] = value.clone();
            }
            parse_with(at, "database", database)
        };
        assert!(parse_with(at, "database", Value::Null).is_ok());
        assert!(read(json!({ "title": "", "typeColumn": null })).is_ok());

        let named = |id: &str| json!({ "id": id, "name": "Any" });
        let sorted = read(json!({ "finishedOptions": [named("b"), named("a")] })).unwrap();
        let options = sorted.fields().unwrap()["database"]["finishedOptions"].clone();
        assert_eq!(options, json!([named("a"), named("b")]));

        for refused in [
            json!({ "dataSourceId": PAGE }),
            json!({ "dataSourceId": "chantiers" }),
            json!({ "statusColumn": null }),
            json!({ "statusColumn": named("") }),
            json!({ "leadColumn": named(" ") }),
            json!({ "dueColumn": { "id": "a" } }),
            json!({ "finishedOptions": [] }),
            json!({ "finishedOptions": [named("")] }),
            json!({ "finishedOptions": [named("a"), named("a")] }),
            json!({ "color": "red" }),
        ] {
            assert!(read(refused.clone()).is_err(), "{refused}");
        }
    }

    #[test]
    fn a_note_is_in_the_month_of_its_file_and_alone_on_its_day() {
        let at = "notes/octocat/2026-12.json";
        let note = r#"{"content":"A","createdAt":"2026-12-21T21:18:00Z","updatedAt":"2026-12-21T21:18:00Z"}"#;
        let file = |notes: &str| {
            let text = format!(r#"{{"author":"octocat","month":"2026-12","notes":{{{notes}}}}}"#);
            TeamFile::parse(&path(at), &text)
        };
        assert!(file("").is_ok());
        assert!(file(&format!(r#""2026-12-21":{note}"#)).is_ok());
        assert!(file(&format!(r#""2026-11-21":{note}"#)).is_err());
        assert!(file(&format!(
            r#""2026-12-21":{}"#,
            note.replace("\"A\"", "\" \"")
        ))
        .is_err());
        let twice = file(&format!(r#""2026-12-21":{note},"2026-12-21":{note}"#));
        assert!(twice
            .unwrap_err()
            .to_string()
            .contains("two notes for 2026-12-21"));
    }

    #[test]
    fn a_newer_format_is_told_apart_whatever_else_it_changed() {
        for text in [
            r#"{"formatVersion":2}"#,
            r#"{"formatVersion":7,"id":3,"teams":[]}"#,
        ] {
            let error = TeamFile::parse(&TeamPath::Team, text).unwrap_err();
            assert!(
                matches!(error, TodaiError::NewerTeamFormat(2 | 7)),
                "{error:?}"
            );
        }
        for text in [r#"{"formatVersion":1}"#, r#"{"formatVersion":"2"}"#, "{}"] {
            let error = TeamFile::parse(&TeamPath::Team, text).unwrap_err();
            assert!(
                matches!(error, TodaiError::InvalidTeamFile { .. }),
                "{error:?}"
            );
        }
    }

    #[test]
    fn only_the_paths_of_a_team_folder_are_accepted() {
        for (at, _) in FILES {
            assert_eq!(path(at).to_string(), at);
        }
        for refused in [
            "",
            "team",
            "team.json/",
            "/team.json",
            "./team.json",
            "../team.json",
            "Team.json",
            "README.md",
            "other.json",
            "members/.json",
            "members/...json",
            "members/../team.json",
            "members/octocat/team.json",
            "members/Octocat.json",
            "members//octocat.json",
            "members\\octocat.json",
            "tags/1.json",
            "tags/../../../etc/passwd.json",
            &format!("tags/{}.json", TICKET.to_uppercase()),
            &format!("tags/{}.json", TICKET.replace('-', "")),
            &format!("tags/{TICKET}.json.json"),
            &format!("tags/{TICKET}.json "),
            // A UUIDv4
            "tags/936da01f-9abd-4d9d-80c7-02af85c822a8.json",
            &format!("tickets/{TICKET}.json"),
            &format!("tickets/2026-13/{TICKET}.json"),
            &format!("tickets/2026-00/{TICKET}.json"),
            &format!("tickets/26-12/{TICKET}.json"),
            &format!("tickets/../{TICKET}.json"),
            "notes/octocat/2026-12-21.json",
            "notes/../2026-12.json",
        ] {
            assert!(refused.parse::<TeamPath>().is_err(), "{refused:?}");
        }
    }

    #[test]
    fn logins_are_github_usernames_in_lowercase() {
        let longest = "a".repeat(39);
        for accepted in [
            "octocat",
            "a",
            "0x",
            "the-octocat",
            "old-",
            "octocat_acme",
            &longest,
        ] {
            assert!(Login::try_from(accepted).is_ok(), "{accepted}");
        }
        let too_long = "a".repeat(40);
        for refused in [
            "", "Octocat", "-a", "_a", "a b", "a/b", "..", "a.b", "é", "a\n", "a\0", &too_long,
        ] {
            assert!(Login::try_from(refused).is_err(), "{refused:?}");
        }
    }
}
