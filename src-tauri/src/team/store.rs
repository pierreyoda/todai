//! The conversion between the workspace database and the files of the team folder.
//!
//! The team's own file and the shared notes aren't converted here: the first isn't in the workspace database.

use std::collections::HashMap;

use rusqlite::{named_params, Connection, Row};

use super::files::{
    incorrect, ChantierFile, ItemId, LinkFile, Login, Member, Moment, SprintFile, TagFile,
    TeamFile, TicketFile,
};
use crate::{
    database::models::{DbColor, DbTimestamp},
    errors::{Result, TodaiError},
    links,
    models::core::{Color, Day, Estimate},
};

/// Every member, tag, sprint, chantier and ticket of the workspace, deleted ones included, as files.
///
/// `login` is the user's: the author of the items that were created or changed here, which have none in the database.
pub fn load(db: &Connection, login: &Login) -> Result<Vec<TeamFile>> {
    let mut files = Vec::new();
    load_rows(
        db,
        "SELECT * FROM members ORDER BY login",
        &mut files,
        |row| Ok(TeamFile::Member(member(row)?)),
    )?;
    load_rows(db, "SELECT * FROM tags ORDER BY id", &mut files, |row| {
        Ok(TeamFile::Tag(TagFile {
            id: checked(row, "id")?,
            name: row.get("name")?,
            color: color(row)?,
            created_at: moment(row, "created_at")?,
            updated_at: moment(row, "updated_at")?,
            updated_by: author(row, "updated_by", login)?,
            deleted_at: optional_moment(row, "deleted_at")?,
        }))
    })?;
    load_rows(db, "SELECT * FROM sprints ORDER BY id", &mut files, |row| {
        Ok(TeamFile::Sprint(SprintFile {
            id: checked(row, "id")?,
            name: row.get("name")?,
            goal: row.get("goal")?,
            start_day: checked(row, "start_day")?,
            end_day: checked(row, "end_day")?,
            created_at: moment(row, "created_at")?,
            updated_at: moment(row, "updated_at")?,
            updated_by: author(row, "updated_by", login)?,
            deleted_at: optional_moment(row, "deleted_at")?,
        }))
    })?;
    load_rows(
        db,
        "SELECT * FROM chantiers ORDER BY id",
        &mut files,
        |row| {
            Ok(TeamFile::Chantier(ChantierFile {
                id: checked(row, "id")?,
                name: row.get("name")?,
                description: row.get("description")?,
                color: color(row)?,
                completed_at: optional_moment(row, "completed_at")?,
                created_at: moment(row, "created_at")?,
                updated_at: moment(row, "updated_at")?,
                updated_by: author(row, "updated_by", login)?,
                deleted_at: optional_moment(row, "deleted_at")?,
            }))
        },
    )?;

    let mut tag_ids = load_by_ticket(db, "SELECT * FROM ticket_tags", |row| {
        checked(row, "tag_id")
    })?;
    // `url` is the address the user added: where GitHub or Notion said it moved, in `current_url`, stays local.
    let mut links = load_by_ticket(db, "SELECT * FROM ticket_links", |row| {
        Ok(LinkFile {
            id: checked(row, "id")?,
            url: checked(row, "url")?,
            created_at: moment(row, "created_at")?,
        })
    })?;
    load_rows(db, "SELECT * FROM tickets ORDER BY id", &mut files, |row| {
        let id: ItemId = checked(row, "id")?;
        let estimate: Option<u32> = row.get("estimate")?;
        let estimate_unit: Option<String> = row.get("estimate_unit")?;
        Ok(TeamFile::Ticket(TicketFile {
            title: row.get("title")?,
            description: row.get("description")?,
            day: optional(row, "day")?,
            sprint_id: optional(row, "sprint_id")?,
            chantier_id: optional(row, "chantier_id")?,
            assignee: optional(row, "assignee")?,
            tag_ids: tag_ids.remove(id.as_str()).unwrap_or_default(),
            links: links.remove(id.as_str()).unwrap_or_default(),
            // The database only accepts them both set, or both `NULL`.
            estimate: estimate
                .zip(estimate_unit.as_deref())
                .map(Estimate::try_from)
                .transpose()?,
            urgent: row.get("urgent")?,
            position: checked(row, "position")?,
            started_at: optional_moment(row, "started_at")?,
            completed_at: optional_moment(row, "completed_at")?,
            created_at: moment(row, "created_at")?,
            created_by: author(row, "created_by", login)?,
            updated_at: moment(row, "updated_at")?,
            updated_by: author(row, "updated_by", login)?,
            deleted_at: optional_moment(row, "deleted_at")?,
            id,
        }))
    })?;
    Ok(files)
}

/// Writes `file` in the workspace, creating or replacing its item. To call within a transaction.
///
/// What isn't in the files is kept, e.g. the status of a ticket's links.
pub fn save(db: &Connection, file: &TeamFile) -> Result<()> {
    match file {
        TeamFile::Member(member) => save_member(db, member),
        TeamFile::Tag(tag) => save_tag(db, tag),
        TeamFile::Sprint(sprint) => save_sprint(db, sprint),
        TeamFile::Chantier(chantier) => save_chantier(db, chantier),
        TeamFile::Ticket(ticket) => save_ticket(db, ticket),
        TeamFile::Team(_) | TeamFile::Notes(_) => Err(TodaiError::InvalidTeamData(format!(
            "{} is not stored with the items of the workspace",
            file.path()
        ))),
    }
}

/// Adds the items of the rows of `query` to `files`, checked as if they were read from a team folder: teammates would
/// refuse what isn't.
fn load_rows(
    db: &Connection,
    query: &str,
    files: &mut Vec<TeamFile>,
    mut read: impl FnMut(&Row) -> Result<TeamFile>,
) -> Result<()> {
    let mut statement = db.prepare_cached(query)?;
    let mut rows = statement.query([])?;
    while let Some(row) = rows.next()? {
        let file = read(row)?;
        let path = file.path();
        files.push(file.checked().map_err(|error| incorrect(&path, &error))?);
    }
    Ok(())
}

/// The rows of `query`, each belonging to the ticket `ticket_id`, by ticket. `TeamFile::checked` puts them in order.
fn load_by_ticket<T>(
    db: &Connection,
    query: &str,
    read: impl Fn(&Row) -> Result<T>,
) -> Result<HashMap<String, Vec<T>>> {
    let mut by_ticket: HashMap<String, Vec<T>> = HashMap::new();
    let mut statement = db.prepare_cached(query)?;
    let rows = statement.query_and_then([], |row| -> Result<_> {
        Ok((row.get("ticket_id")?, read(row)?))
    })?;
    for row in rows {
        let (ticket_id, value) = row?;
        by_ticket.entry(ticket_id).or_default().push(value);
    }
    Ok(by_ticket)
}

fn checked<T>(row: &Row, column: &str) -> Result<T>
where
    T: TryFrom<String, Error = TodaiError>,
{
    row.get::<_, String>(column)?.try_into()
}

fn optional<T>(row: &Row, column: &str) -> Result<Option<T>>
where
    T: TryFrom<String, Error = TodaiError>,
{
    row.get::<_, Option<String>>(column)?
        .map(T::try_from)
        .transpose()
}

fn moment(row: &Row, column: &str) -> Result<Moment> {
    Moment::from_second(row.get(column)?)
}

fn optional_moment(row: &Row, column: &str) -> Result<Option<Moment>> {
    row.get::<_, Option<DbTimestamp>>(column)?
        .map(Moment::from_second)
        .transpose()
}

fn author(row: &Row, column: &str, user: &Login) -> Result<Login> {
    Ok(optional(row, column)?.unwrap_or_else(|| user.clone()))
}

fn color(row: &Row) -> Result<Color> {
    row.get::<_, DbColor>("color")?.try_into()
}

fn seconds(moment: Option<Moment>) -> Option<DbTimestamp> {
    moment.map(Moment::as_second)
}

fn save_member(db: &Connection, member: &Member) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO members (login, github_id, name)
         VALUES (:login, :github_id, :name)
         ON CONFLICT (login) DO UPDATE SET github_id = excluded.github_id, name = excluded.name",
    )?
    .execute(named_params! {
        ":login": member.login.as_str(),
        ":github_id": member.github_id,
        ":name": member.name,
    })?;
    Ok(())
}

/// Replaces all the members with `me`, the user: until a pull tells the others.
pub fn reset_members(db: &Connection, me: &Member) -> Result<()> {
    db.execute("DELETE FROM members", [])?;
    save(db, &TeamFile::Member(me.clone()))
}

/// The members of the team, by username.
pub fn members(db: &Connection) -> Result<Vec<Member>> {
    let mut statement = db.prepare_cached("SELECT * FROM members ORDER BY login")?;
    let mut rows = statement.query([])?;
    let mut members = Vec::new();
    while let Some(row) = rows.next()? {
        members.push(member(row)?);
    }
    Ok(members)
}

fn member(row: &Row) -> Result<Member> {
    Ok(Member {
        login: checked(row, "login")?,
        github_id: row.get("github_id")?,
        name: row.get("name")?,
    })
}

/// Removes a member who left the team. The tickets assigned to them stay so.
pub fn remove_member(db: &Connection, login: &Login) -> Result<()> {
    db.prepare_cached("DELETE FROM members WHERE login = ?1")?
        .execute([login.as_str()])?;
    Ok(())
}

fn save_tag(db: &Connection, tag: &TagFile) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO tags (id, name, color, created_at, updated_at, updated_by, deleted_at)
         VALUES (:id, :name, :color, :created_at, :updated_at, :updated_by, :deleted_at)
         ON CONFLICT (id) DO UPDATE
             SET name = excluded.name,
                 color = excluded.color,
                 created_at = excluded.created_at,
                 updated_at = excluded.updated_at,
                 updated_by = excluded.updated_by,
                 deleted_at = excluded.deleted_at",
    )?
    .execute(named_params! {
        ":id": tag.id.as_str(),
        ":name": tag.name,
        ":color": tag.color.raw,
        ":created_at": tag.created_at.as_second(),
        ":updated_at": tag.updated_at.as_second(),
        ":updated_by": tag.updated_by.as_str(),
        ":deleted_at": seconds(tag.deleted_at),
    })?;
    Ok(())
}

fn save_sprint(db: &Connection, sprint: &SprintFile) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO sprints
         (id, name, goal, start_day, end_day, created_at, updated_at, updated_by, deleted_at)
         VALUES
         (:id, :name, :goal, :start_day, :end_day, :created_at, :updated_at, :updated_by, :deleted_at)
         ON CONFLICT (id) DO UPDATE
             SET name = excluded.name,
                 goal = excluded.goal,
                 start_day = excluded.start_day,
                 end_day = excluded.end_day,
                 created_at = excluded.created_at,
                 updated_at = excluded.updated_at,
                 updated_by = excluded.updated_by,
                 deleted_at = excluded.deleted_at",
    )?
    .execute(named_params! {
        ":id": sprint.id.as_str(),
        ":name": sprint.name,
        ":goal": sprint.goal,
        ":start_day": sprint.start_day.raw,
        ":end_day": sprint.end_day.raw,
        ":created_at": sprint.created_at.as_second(),
        ":updated_at": sprint.updated_at.as_second(),
        ":updated_by": sprint.updated_by.as_str(),
        ":deleted_at": seconds(sprint.deleted_at),
    })?;
    Ok(())
}

fn save_chantier(db: &Connection, chantier: &ChantierFile) -> Result<()> {
    db.prepare_cached(
        "INSERT INTO chantiers
         (id, name, description, color, completed_at, created_at, updated_at, updated_by, deleted_at)
         VALUES
         (:id, :name, :description, :color, :completed_at, :created_at, :updated_at, :updated_by, :deleted_at)
         ON CONFLICT (id) DO UPDATE
             SET name = excluded.name,
                 description = excluded.description,
                 color = excluded.color,
                 completed_at = excluded.completed_at,
                 created_at = excluded.created_at,
                 updated_at = excluded.updated_at,
                 updated_by = excluded.updated_by,
                 deleted_at = excluded.deleted_at",
    )?
    .execute(named_params! {
        ":id": chantier.id.as_str(),
        ":name": chantier.name,
        ":description": chantier.description,
        ":color": chantier.color.raw,
        ":completed_at": seconds(chantier.completed_at),
        ":created_at": chantier.created_at.as_second(),
        ":updated_at": chantier.updated_at.as_second(),
        ":updated_by": chantier.updated_by.as_str(),
        ":deleted_at": seconds(chantier.deleted_at),
    })?;
    Ok(())
}

fn save_ticket(db: &Connection, ticket: &TicketFile) -> Result<()> {
    let estimate = ticket.estimate.map(Estimate::to_db);
    db.prepare_cached(
        "INSERT INTO tickets
         (id, title, description, day, sprint_id, chantier_id, assignee, estimate, estimate_unit, urgent, position,
          started_at, completed_at, created_at, created_by, updated_at, updated_by, deleted_at)
         VALUES
         (:id, :title, :description, :day, :sprint_id, :chantier_id, :assignee, :estimate, :estimate_unit, :urgent,
          :position, :started_at, :completed_at, :created_at, :created_by, :updated_at, :updated_by, :deleted_at)
         ON CONFLICT (id) DO UPDATE
             SET title = excluded.title,
                 description = excluded.description,
                 day = excluded.day,
                 sprint_id = excluded.sprint_id,
                 chantier_id = excluded.chantier_id,
                 assignee = excluded.assignee,
                 estimate = excluded.estimate,
                 estimate_unit = excluded.estimate_unit,
                 urgent = excluded.urgent,
                 position = excluded.position,
                 started_at = excluded.started_at,
                 completed_at = excluded.completed_at,
                 created_at = excluded.created_at,
                 created_by = excluded.created_by,
                 updated_at = excluded.updated_at,
                 updated_by = excluded.updated_by,
                 deleted_at = excluded.deleted_at",
    )?
    .execute(named_params! {
        ":id": ticket.id.as_str(),
        ":title": ticket.title,
        ":description": ticket.description,
        ":day": ticket.day.as_ref().map(|day: &Day| &day.raw),
        ":sprint_id": ticket.sprint_id.as_ref().map(ItemId::as_str),
        ":chantier_id": ticket.chantier_id.as_ref().map(ItemId::as_str),
        ":assignee": ticket.assignee.as_ref().map(Login::as_str),
        ":estimate": estimate.map(|(value, _)| value),
        ":estimate_unit": estimate.map(|(_, unit)| unit),
        ":urgent": ticket.urgent,
        ":position": ticket.position.as_str(),
        ":started_at": seconds(ticket.started_at),
        ":completed_at": seconds(ticket.completed_at),
        ":created_at": ticket.created_at.as_second(),
        ":created_by": ticket.created_by.as_str(),
        ":updated_at": ticket.updated_at.as_second(),
        ":updated_by": ticket.updated_by.as_str(),
        ":deleted_at": seconds(ticket.deleted_at),
    })?;

    // Unlike `replace_ticket_tags`, with deleted and unknown tags: the file has them too.
    db.prepare_cached("DELETE FROM ticket_tags WHERE ticket_id = ?1")?
        .execute([ticket.id.as_str()])?;
    let mut insert_tag =
        db.prepare_cached("INSERT INTO ticket_tags (ticket_id, tag_id) VALUES (?1, ?2)")?;
    for tag_id in &ticket.tag_ids {
        insert_tag.execute([ticket.id.as_str(), tag_id.as_str()])?;
    }
    save_links(db, ticket)
}

/// Replaces the links of `ticket`, keeping what's known of those it still has.
fn save_links(db: &Connection, ticket: &TicketFile) -> Result<()> {
    let known = db
        .prepare_cached("SELECT id, url FROM ticket_links WHERE ticket_id = ?1")?
        .query_map([ticket.id.as_str()], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
    for (id, url) in known {
        let kept = ticket
            .links
            .iter()
            .any(|link| link.id.as_str() == id && link.url.as_str() == url);
        if !kept {
            db.prepare_cached("DELETE FROM ticket_links WHERE id = ?1")?
                .execute([id])?;
        }
    }

    for link in &ticket.links {
        let parsed = links::parse(link.url.as_str())?;
        let github = parsed.github.as_ref();
        let saved = db
            .prepare_cached(
                "INSERT INTO ticket_links
                 (id, ticket_id, kind, url, github_owner, github_repo, github_number, notion_id, created_at)
                 VALUES
                 (:id, :ticket_id, :kind, :url, :github_owner, :github_repo, :github_number, :notion_id, :created_at)
                 ON CONFLICT (id) DO UPDATE
                     SET created_at = excluded.created_at
                     WHERE ticket_id = excluded.ticket_id",
            )?
            .execute(named_params! {
                ":id": link.id.as_str(),
                ":ticket_id": ticket.id.as_str(),
                ":kind": parsed.kind.to_db(),
                ":url": link.url.as_str(),
                ":github_owner": github.map(|github| &github.owner),
                ":github_repo": github.map(|github| &github.repo),
                ":github_number": github.map(|github| github.number),
                ":notion_id": parsed.notion.as_ref().map(|notion| &notion.id),
                ":created_at": link.created_at.as_second(),
            })?;
        // E.g. a file copied by hand to make another ticket. Moving the link here would remove it from the other one.
        if saved == 0 {
            return Err(TodaiError::InvalidTeamFile {
                path: TeamFile::Ticket(ticket.clone()).path().to_string(),
                cause: format!("another ticket has its link {}", link.id),
            });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        super::{
            files::TeamPath,
            testing::{
                parse, ticket_with, with, CHANTIER, FILES, LINK, OTHER, SPRINT, TAG, TICKET,
            },
        },
        *,
    };
    use crate::database::{open_test_database, WORKSPACE};

    /// The files of the items: those of `FILES` that the workspace stores.
    const ITEMS: usize = 5;

    fn me() -> Login {
        "me".try_into().unwrap()
    }

    /// The content of the workspace's files, with their paths.
    fn texts(db: &Connection) -> Vec<(String, String)> {
        load(db, &me())
            .unwrap()
            .iter()
            .map(|file| (file.path().to_string(), file.to_text().unwrap()))
            .collect()
    }

    fn expected(files: &[(&str, &str)]) -> Vec<(String, String)> {
        files
            .iter()
            .map(|(path, text)| (path.to_string(), text.to_string()))
            .collect()
    }

    /// A workspace with the items of `FILES`.
    fn workspace() -> Connection {
        let db = open_test_database(&WORKSPACE);
        for (at, text) in &FILES[..ITEMS] {
            save(&db, &parse(at, text)).unwrap();
        }
        db
    }

    fn only_ticket(db: &Connection) -> TeamFile {
        let mut files = load(db, &me()).unwrap();
        files.retain(|file| matches!(file.path(), TeamPath::Ticket(..)));
        assert_eq!(files.len(), 1);
        files.remove(0)
    }

    #[test]
    fn a_round_trip_through_the_database_gives_the_same_bytes() {
        let db = workspace();
        assert_eq!(texts(&db), expected(&FILES[..ITEMS]));
        // Saving them again replaces them
        for (at, text) in &FILES[..ITEMS] {
            save(&db, &parse(at, text)).unwrap();
        }
        assert_eq!(texts(&db), expected(&FILES[..ITEMS]));
    }

    #[test]
    fn a_saved_file_replaces_every_field() {
        let db = workspace();
        for file in load(&db, &me()).unwrap() {
            let moment = "2026-12-24T00:00:00Z";
            let changes = match file.path() {
                TeamPath::Member(_) => json!({ "githubId": 1, "name": null }),
                TeamPath::Tag(_) => json!({
                    "name": "New", "color": "#000000", "createdAt": moment, "updatedAt": moment, "updatedBy": "hubot",
                    "deletedAt": moment,
                }),
                TeamPath::Sprint(_) => json!({
                    "name": "New", "goal": null, "startDay": "2027-02-01", "endDay": "2027-02-02", "createdAt": moment,
                    "updatedAt": moment, "updatedBy": "hubot", "deletedAt": moment,
                }),
                TeamPath::Chantier(_) => json!({
                    "name": "New", "description": "New", "color": "#000000", "completedAt": null, "createdAt": moment,
                    "updatedAt": moment, "updatedBy": "hubot", "deletedAt": null,
                }),
                _ => json!({
                    "title": "New", "description": null, "day": null, "sprintId": null, "chantierId": null,
                    "assignee": null, "tagIds": [], "links": [], "estimate": null, "urgent": false,
                    "position": "8180", "startedAt": null, "completedAt": moment, "createdAt": moment,
                    "createdBy": "hubot", "updatedAt": moment, "updatedBy": "octocat", "deletedAt": moment,
                }),
            };
            // Every field but the one that identifies it
            let count = file.fields().unwrap().len() - 1;
            assert_eq!(changes.as_object().unwrap().len(), count, "{}", file.path());
            let changed = with(&file, changes);
            save(&db, &changed).unwrap();
            assert!(
                load(&db, &me()).unwrap().contains(&changed),
                "{}",
                file.path()
            );
        }
        assert_eq!(texts(&db).len(), ITEMS);
    }

    #[test]
    fn unknown_references_are_kept() {
        let db = open_test_database(&WORKSPACE);
        // Without its sprint, its chantier, its tag and its assignee
        save(&db, &ticket_with(json!({}))).unwrap();
        assert_eq!(only_ticket(&db), ticket_with(json!({})));
        let fields = only_ticket(&db).fields().unwrap();
        assert_eq!(fields["sprintId"], json!(SPRINT));
        assert_eq!(fields["chantierId"], json!(CHANTIER));
        assert_eq!(fields["tagIds"], json!([TAG]));
    }

    #[test]
    fn an_item_changed_here_is_by_the_user() {
        let db = open_test_database(&WORKSPACE);
        db.execute(
            "INSERT INTO tickets (id, title, position, created_at, updated_at) VALUES (?1, 'Here', '80', 0, 0)",
            [TICKET],
        )
        .unwrap();
        let fields = only_ticket(&db).fields().unwrap();
        assert_eq!(
            (&fields["createdBy"], &fields["updatedBy"]),
            (&json!("me"), &json!("me"))
        );

        // Created by a teammate, then changed here
        save(&db, &ticket_with(json!({}))).unwrap();
        db.execute(
            "UPDATE tickets SET title = 'Changed', updated_by = NULL",
            [],
        )
        .unwrap();
        let fields = only_ticket(&db).fields().unwrap();
        assert_eq!(
            (&fields["createdBy"], &fields["updatedBy"]),
            (&json!("octocat"), &json!("me"))
        );
    }

    #[test]
    fn every_command_that_updates_an_item_clears_who_did_last() {
        let commands = concat!(env!("CARGO_MANIFEST_DIR"), "/src/commands");
        let mut updates = 0;
        for entry in std::fs::read_dir(commands).unwrap() {
            let path = entry.unwrap().path();
            let code = std::fs::read_to_string(&path).unwrap();
            let words = code.split_whitespace().collect::<Vec<_>>().join(" ");
            for after in words.split("updated_at = :now").skip(1) {
                let context: String = after.chars().take(60).collect();
                assert!(
                    after.starts_with(", updated_by = NULL"),
                    "In {}, a teammate would stay the author of: updated_at = :now{context}",
                    path.display()
                );
                updates += 1;
            }
        }
        assert!(updates > 0);
    }

    #[test]
    fn what_is_known_of_a_link_stays_here() {
        let db = workspace();
        db.execute(
            "UPDATE ticket_links
             SET snapshot = '{}', fetched_at = 5, current_url = 'https://github.com/octocat/renamed/pull/42'",
            [],
        )
        .unwrap();
        // The file has the address that the user added
        assert_eq!(texts(&db), expected(&FILES[..ITEMS]));

        let known = |db: &Connection| -> Vec<(String, Option<i64>)> {
            db.prepare("SELECT id, fetched_at FROM ticket_links ORDER BY created_at, id")
                .unwrap()
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        let mut links = only_ticket(&db).fields().unwrap()["links"].clone();
        let added = json!({ "id": OTHER, "url": "https://example.org/", "createdAt": "2026-12-23T00:00:00Z" });
        links.as_array_mut().unwrap().push(added.clone());
        save(&db, &ticket_with(json!({ "links": links }))).unwrap();
        assert_eq!(known(&db), [(LINK.into(), Some(5)), (OTHER.into(), None)]);

        save(&db, &ticket_with(json!({ "links": [added] }))).unwrap();
        assert_eq!(known(&db), [(OTHER.into(), None)]);
    }

    #[test]
    fn a_link_never_moves_to_another_ticket() {
        let db = workspace();
        let (at, text) = FILES[4];
        let copy = parse(&at.replace(TICKET, OTHER), &text.replace(TICKET, OTHER));
        let error = save(&db, &copy).unwrap_err();
        assert!(
            matches!(error, TodaiError::InvalidTeamFile { .. }),
            "{error:?}"
        );
    }

    #[test]
    fn the_team_and_the_notes_are_not_items() {
        let db = open_test_database(&WORKSPACE);
        for (at, text) in &FILES[ITEMS..] {
            assert!(save(&db, &parse(at, text)).is_err(), "{at}");
        }
    }

    #[test]
    fn notes_are_never_among_the_items() {
        let db = workspace();
        db.execute(
            "INSERT INTO notes (day, content, created_at, updated_at) VALUES ('2026-12-21', 'Private', 0, 0)",
            [],
        )
        .unwrap();
        assert_eq!(texts(&db), expected(&FILES[..ITEMS]));
    }
}
