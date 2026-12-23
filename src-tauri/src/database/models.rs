use rusqlite::{Result, Row};

/// Format: YYYY-MM-DD
pub type DbDay = String;
/// Format: 0xRRGGBB (ex. `0xFF00FF`).
pub type DbColor = u32;

/// Unix timestamp, in seconds.
pub type DbTimestamp = i64;

#[derive(Debug)]
pub struct DbTicket {
    /// UUIDv7.
    pub id: String,
    /// `None` while it's not planned on a day.
    pub day: Option<DbDay>,
    /// May refer to a sprint that's deleted or unknown, as may `chantier_id` to a chantier.
    pub sprint_id: Option<String>,
    pub chantier_id: Option<String>,
    /// A GitHub username, in lowercase.
    pub assignee: Option<String>,
    pub title: String,
    pub description: Option<String>,
    /// Fractional index key.
    pub position: String,
    /// Positive; in `estimate_unit`.
    pub estimate: Option<u32>,
    /// `minutes` or `points`; set exactly when `estimate` is.
    pub estimate_unit: Option<String>,
    pub created_at: DbTimestamp,
    pub updated_at: DbTimestamp,
    pub completed_at: Option<DbTimestamp>,
    pub deleted_at: Option<DbTimestamp>,
    /// 0 or 1.
    pub urgent: i8,
    /// When it was put in the board's "Doing" column; kept once completed.
    pub started_at: Option<DbTimestamp>,
    /// The ID of its page in Notion if it's synced.
    pub notion_page_id: Option<String>,
}

impl DbTicket {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            day: row.get("day")?,
            sprint_id: row.get("sprint_id")?,
            chantier_id: row.get("chantier_id")?,
            assignee: row.get("assignee")?,
            title: row.get("title")?,
            description: row.get("description")?,
            position: row.get("position")?,
            estimate: row.get("estimate")?,
            estimate_unit: row.get("estimate_unit")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            completed_at: row.get("completed_at")?,
            deleted_at: row.get("deleted_at")?,
            urgent: row.get("urgent")?,
            started_at: row.get("started_at")?,
            notion_page_id: row.get("notion_page_id")?,
        })
    }
}

#[derive(Debug)]
pub struct DbTag {
    /// UUIDv7.
    pub id: String,
    pub name: String,
    pub color: DbColor,
    pub created_at: DbTimestamp,
    pub updated_at: DbTimestamp,
    pub deleted_at: Option<DbTimestamp>,
}

impl DbTag {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            color: row.get("color")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            deleted_at: row.get("deleted_at")?,
        })
    }
}

/// A sprint: its days are inclusive.
#[derive(Debug)]
pub struct DbSprint {
    /// UUIDv7.
    pub id: String,
    pub name: String,
    pub goal: Option<String>,
    pub start_day: DbDay,
    pub end_day: DbDay,
    /// The Notion page that its name and its days come from, if it has one.
    pub notion_page_id: Option<String>,
    /// Whether the tickets of this page are kept in it.
    pub sync_tickets: bool,
}

impl DbSprint {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            goal: row.get("goal")?,
            start_day: row.get("start_day")?,
            end_day: row.get("end_day")?,
            notion_page_id: row.get("notion_page_id")?,
            sync_tickets: row.get("sync_tickets")?,
        })
    }
}

#[derive(Debug)]
pub struct DbChantier {
    /// UUIDv7.
    pub id: String,
    pub name: String,
    /// Markdown.
    pub description: Option<String>,
    pub color: DbColor,
    pub completed_at: Option<DbTimestamp>,
    pub from_sprint: bool,
    pub dismissed_at: Option<DbTimestamp>,
}

impl DbChantier {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            description: row.get("description")?,
            color: row.get("color")?,
            completed_at: row.get("completed_at")?,
            from_sprint: row.get("from_sprint")?,
            dismissed_at: row.get("dismissed_at")?,
        })
    }
}

/// A day's note. Days without a note have no row.
#[derive(Debug)]
pub struct DbNote {
    pub day: DbDay,
    /// Markdown, never empty.
    pub content: String,
    /// With the team.
    pub shared: bool,
    pub created_at: DbTimestamp,
    pub updated_at: DbTimestamp,
}

impl DbNote {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            day: row.get("day")?,
            content: row.get("content")?,
            shared: row.get("shared")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}

/// A day's note that a teammate shares.
#[derive(Debug)]
pub struct DbTeamNote {
    /// GitHub username, in lowercase.
    pub author: String,
    pub day: DbDay,
    /// Markdown, never blank.
    pub content: String,
    pub created_at: DbTimestamp,
    pub updated_at: DbTimestamp,
}

impl DbTeamNote {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            author: row.get("author")?,
            day: row.get("day")?,
            content: row.get("content")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}

/// A link on a ticket.
#[derive(Debug)]
pub struct DbTicketLink {
    /// UUIDv7.
    pub id: String,
    pub ticket_id: String,
    /// `github_pull`, `github_issue`, `notion` or `url`.
    pub kind: String,
    /// Its current address, normalized: where GitHub or Notion last said it is, else the one the user added.
    pub url: String,
    /// Set exactly for the GitHub kinds, as are `github_repo` and `github_number`.
    pub github_owner: Option<String>,
    pub github_repo: Option<String>,
    pub github_number: Option<u32>,
    /// The page's or database's ID: set exactly for the Notion kind.
    pub notion_id: Option<String>,
    pub created_at: DbTimestamp,
    /// What GitHub last told about the GitHub kinds' pull request or issue, as JSON: see `github::snapshot`.
    pub snapshot: Option<String>,
    /// When GitHub last answered about it.
    pub fetched_at: Option<DbTimestamp>,
    /// `no_access` or `sso_required`, if GitHub's last answer had nothing about it.
    pub fetch_error: Option<String>,
}

impl DbTicketLink {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            ticket_id: row.get("ticket_id")?,
            kind: row.get("kind")?,
            url: match row.get("current_url")? {
                Some(current_url) => current_url,
                None => row.get("url")?,
            },
            github_owner: row.get("github_owner")?,
            github_repo: row.get("github_repo")?,
            github_number: row.get("github_number")?,
            notion_id: row.get("notion_id")?,
            created_at: row.get("created_at")?,
            snapshot: row.get("snapshot")?,
            fetched_at: row.get("fetched_at")?,
            fetch_error: row.get("fetch_error")?,
        })
    }
}

/// A workspace, in the app database.
#[derive(Debug)]
pub struct DbWorkspace {
    /// UUIDv7.
    pub id: String,
    pub name: String,
    /// Absolute and canonical path of its database.
    pub path: String,
    pub created_at: DbTimestamp,
    pub last_opened_at: Option<DbTimestamp>,
    /// Whether a backup is made when it's opened, if its last automatic one is from another day.
    pub auto_backup: bool,
    /// Automatic backups kept: older ones are deleted.
    pub auto_backup_keep: u32,
    /// The GitHub CLI account it uses on github.com, if connected.
    pub github_login: Option<String>,
    /// The Notion user whose personal access token it uses, if connected to Notion: its token is in the Keychain.
    pub notion_user_id: Option<String>,
    pub notion_user_name: Option<String>,
    pub notion_user_email: Option<String>,
    /// The Notion workspace its token is for, if Notion told.
    pub notion_workspace_name: Option<String>,
    /// Whether its links' GitHub statuses are refreshed on their own while todai is open.
    pub links_auto_refresh: bool,
    /// Whether a ticket whose pull request is merged (or issue completed) offers to be marked as done.
    pub links_suggest_done: bool,
    /// Whether pasting a pull request's or issue's link as a new ticket's title offers to create it from the link.
    pub links_paste_to_create: bool,
}

impl DbWorkspace {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            path: row.get("path")?,
            created_at: row.get("created_at")?,
            last_opened_at: row.get("last_opened_at")?,
            auto_backup: row.get("auto_backup")?,
            auto_backup_keep: row.get("auto_backup_keep")?,
            github_login: row.get("github_login")?,
            notion_user_id: row.get("notion_user_id")?,
            notion_user_name: row.get("notion_user_name")?,
            notion_user_email: row.get("notion_user_email")?,
            notion_workspace_name: row.get("notion_workspace_name")?,
            links_auto_refresh: row.get("links_auto_refresh")?,
            links_suggest_done: row.get("links_suggest_done")?,
            links_paste_to_create: row.get("links_paste_to_create")?,
        })
    }
}

/// A backup of a workspace's database, in the app database.
#[derive(Debug)]
pub struct DbWorkspaceBackup {
    /// UUIDv7.
    pub id: String,
    pub workspace_id: String,
    /// Absolute and canonical path of its file.
    pub path: String,
    /// `manual`, `automatic`, `pre_migration`, `pre_restore`, `pre_pull` or `pre_discard`.
    pub kind: String,
    pub created_at: DbTimestamp,
}

impl DbWorkspaceBackup {
    pub fn from_row(row: &Row) -> Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            workspace_id: row.get("workspace_id")?,
            path: row.get("path")?,
            kind: row.get("kind")?,
            created_at: row.get("created_at")?,
        })
    }
}
