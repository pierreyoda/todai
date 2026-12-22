//! The links between workspaces and team folders, in the app database.

use rusqlite::{named_params, Connection, Row};
use serde::{Deserialize, Serialize};

use super::{
    files::{Member, Moment, TeamFile, TeamInfo, TeamPath, FORMAT_VERSION},
    storage::Storage,
    sync::{TeamLink, TEAM_PATH},
};
use crate::{
    errors::{Result, TodaiError},
    github::repository::Location,
};

/// Where a team folder is.
#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum TeamLocation {
    GitHub(Location),
}

/// A link, with where its team folder is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocatedLink {
    pub link: TeamLink,
    pub location: TeamLocation,
}

/// The link of the workspace `workspace_id`: none if it's local.
pub fn find(app_db: &Connection, workspace_id: &str) -> Result<Option<LocatedLink>> {
    let mut statement =
        app_db.prepare_cached("SELECT * FROM team_links WHERE workspace_id = ?1")?;
    let mut rows = statement.query([workspace_id])?;
    rows.next()?.map(from_row).transpose()
}

/// The link of the workspace `workspace_id`, which must have one.
pub fn get(app_db: &Connection, workspace_id: &str) -> Result<LocatedLink> {
    find(app_db, workspace_id)?.ok_or_else(|| {
        TodaiError::CommandError("This workspace isn't shared with a team anymore".into())
    })
}

fn from_row(row: &Row) -> Result<LocatedLink> {
    Ok(LocatedLink {
        link: TeamLink {
            id: row.get("id")?,
            workspace_id: row.get("workspace_id")?,
            member: Member {
                login: row.get::<_, String>("login")?.try_into()?,
                github_id: row.get("github_id")?,
                name: row.get("member_name")?,
            },
            team: TeamInfo {
                format_version: FORMAT_VERSION,
                id: row.get::<_, String>("team_id")?.try_into()?,
                name: row.get("team_name")?,
                created_at: Moment::from_second(row.get("team_created_at")?)?,
            },
        },
        location: serde_json::from_str(&row.get::<_, String>("location")?)?,
    })
}

/// Fails if its workspace already has a link.
pub fn insert(app_db: &Connection, LocatedLink { link, location }: &LocatedLink) -> Result<()> {
    app_db
        .prepare_cached(
            "INSERT INTO team_links
                 (id, workspace_id, location, login, github_id, member_name, team_id, team_name, team_created_at)
             VALUES
                 (:id, :workspace_id, :location, :login, :github_id, :member_name, :team_id, :team_name,
                  :team_created_at)",
        )?
        .execute(named_params! {
            ":id": link.id,
            ":workspace_id": link.workspace_id,
            ":location": serde_json::to_string(location)?,
            ":login": link.member.login.as_str(),
            ":github_id": link.member.github_id,
            ":member_name": link.member.name,
            ":team_id": link.team.id.as_str(),
            ":team_name": link.team.name,
            ":team_created_at": link.team.created_at.as_second(),
        })?;
    Ok(())
}

/// Replaces the link of the same workspace.
pub fn replace(app_db: &Connection, link: &LocatedLink) -> Result<()> {
    let tx = app_db.unchecked_transaction()?;
    remove(&tx, &link.link.workspace_id)?;
    insert(&tx, link)?;
    tx.commit()?;
    Ok(())
}

/// Makes the workspace `workspace_id` local.
pub fn remove(app_db: &Connection, workspace_id: &str) -> Result<()> {
    app_db
        .prepare_cached("DELETE FROM team_links WHERE workspace_id = ?1")?
        .execute([workspace_id])?;
    Ok(())
}

/// Remembers the name that the team has now.
pub fn rename_team(app_db: &Connection, link_id: &str, name: &str) -> Result<()> {
    app_db
        .prepare_cached("UPDATE team_links SET team_name = ?2 WHERE id = ?1")?
        .execute([link_id, name])?;
    Ok(())
}

/// Fails unless the workspace is connected to GitHub, as `login`, with the account of `link`: this is how the team
/// knows the user.
pub fn check_account(link: &TeamLink, login: Option<&str>) -> Result<()> {
    let linked = link.member.login.as_str();
    match login {
        Some(login) if login.eq_ignore_ascii_case(linked) => Ok(()),
        Some(login) => Err(TodaiError::OtherAccount {
            linked: linked.into(),
            connected: login.into(),
        }),
        None => Err(TodaiError::AccountNeeded),
    }
}

/// What a folder has of a team.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FolderContent {
    Team(TeamInfo),
    /// Files that look like a team's, without `team.json`.
    Leftovers,
    /// Nothing, other files aside.
    Free,
}

/// Looks into the team folder of `storage`. Fails if its team can't be read by this version of todai.
pub async fn look_into(storage: &impl Storage) -> Result<FolderContent> {
    let listing = storage.list().await?;
    if !listing.revisions.contains_key(TEAM_PATH) {
        let is_ours = |path: &String| path.parse::<TeamPath>().is_ok();
        return Ok(if listing.revisions.keys().any(is_ours) {
            FolderContent::Leftovers
        } else {
            FolderContent::Free
        });
    }
    let files = storage.read(&listing.version, &[TEAM_PATH.into()]).await?;
    let content = files.first().and_then(|file| file.content.as_deref());
    match TeamFile::parse(&TeamPath::Team, content.unwrap_or_default())? {
        TeamFile::Team(team) => Ok(FolderContent::Team(team)),
        _ => unreachable!("Parsed as the file of a team"),
    }
}
