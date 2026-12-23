//! What a push changes, in words: enough to review it without reading the files, and nothing of the text of
//! descriptions and notes.

use serde::Serialize;

use super::{
    files::TeamFile,
    merge::{changed_fields, DELETED_AT},
};
use crate::errors::Result;

/// What a push makes of an item.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct ItemSummary {
    /// E.g. "ticket".
    pub kind: &'static str,
    /// Its title, or its name, as the user wrote it.
    pub name: String,
    pub change: ItemChange,
}

#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(tag = "kind", content = "fields", rename_all = "camelCase")]
pub enum ItemChange {
    Added,
    Deleted,
    Restored,
    /// With what changed, e.g. "title".
    Edited(Vec<String>),
}

/// What changes from `before`, the file in the team version if it's there, to `after`.
pub fn summarize(before: Option<&TeamFile>, after: &TeamFile) -> Result<ItemSummary> {
    let (kind, name) = describe(after);
    let change = match before {
        None => ItemChange::Added,
        Some(before) => {
            let fields = changed_fields(before, after)?;
            let is_deleted = !after
                .fields()?
                .get(DELETED_AT)
                .is_none_or(|at| at.is_null());
            if !fields.iter().any(|field| field == DELETED_AT) {
                ItemChange::Edited(fields.iter().map(|field| label(field).into()).collect())
            } else if is_deleted {
                ItemChange::Deleted
            } else {
                ItemChange::Restored
            }
        }
    };
    Ok(ItemSummary { kind, name, change })
}

/// What `file` is, and its name.
pub fn describe(file: &TeamFile) -> (&'static str, String) {
    match file {
        TeamFile::Team(team) => ("team", team.name.clone()),
        TeamFile::Member(member) => ("member", member.login.to_string()),
        TeamFile::Tag(tag) => ("tag", tag.name.clone()),
        TeamFile::Sprint(sprint) => ("sprint", sprint.name.clone()),
        TeamFile::Chantier(chantier) => ("chantier", chantier.name.clone()),
        TeamFile::Ticket(ticket) => ("ticket", ticket.title.clone()),
        TeamFile::Notes(notes) => ("notes", format!("{} {}", notes.author, notes.month)),
        TeamFile::Notion(notion) => {
            let title = notion.database.as_ref().map(|database| &database.title);
            (
                "Notion database",
                title.map_or("None".into(), String::clone),
            )
        }
        TeamFile::Recap(_) => ("selection", "People in Team Recap".into()),
    }
}

/// How to call a field of a file.
fn label(field: &str) -> &str {
    match field {
        "sprintId" => "sprint",
        "chantierId" => "chantier",
        "notionPageId" => "Notion page",
        "syncTickets" => "tickets from Notion",
        "fromSprint" => "addition by a sprint",
        "teams" => "teams of its tickets",
        "teamPeople" => "members with their own tickets",
        "database" => "setup",
        "tickets" => "setup of the tickets",
        "sprints" => "setup of the sprints",
        "tagIds" => "tags",
        "startedAt" => "start",
        "completedAt" => "completion",
        "position" => "order",
        "startDay" => "first day",
        "endDay" => "last day",
        "githubId" => "account",
        field => field,
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        super::testing::{parse, FILES, TICKET_PATH},
        *,
    };

    fn ticket(changes: &[(&str, serde_json::Value)]) -> TeamFile {
        let file = parse(TICKET_PATH, FILES[4].1);
        let mut fields = file.fields().unwrap();
        for (field, value) in changes {
            fields.insert((*field).into(), value.clone());
        }
        TeamFile::from_fields(&file.path(), fields).unwrap()
    }

    #[test]
    fn a_change_is_told_by_its_fields_only() {
        let before = ticket(&[]);
        let change = |after: &TeamFile| summarize(Some(&before), after).unwrap().change;
        let edited = ticket(&[
            ("description", json!("secret")),
            ("tagIds", json!([])),
            ("updatedBy", json!("hubot")),
        ]);
        let ItemChange::Edited(mut fields) = change(&edited) else {
            panic!("Not edited");
        };
        fields.sort();
        assert_eq!(fields, ["description", "tags"]);

        let deleted = ticket(&[
            ("deletedAt", json!("2026-12-22T00:00:00Z")),
            ("title", json!("Other")),
        ]);
        assert_eq!(change(&deleted), ItemChange::Deleted);
        let restored = summarize(Some(&deleted), &before).unwrap();
        assert_eq!(restored.change, ItemChange::Restored);
    }

    #[test]
    fn what_comes_from_notion_is_told_in_words() {
        let change = |index: usize, field: &str| {
            let (path, text) = FILES[index];
            let before = parse(path, text);
            let mut fields = before.fields().unwrap();
            fields.insert(field.into(), serde_json::Value::Null);
            let after = TeamFile::from_fields(&before.path(), fields).unwrap();
            summarize(Some(&before), &after).unwrap()
        };
        let edited = |field: &str| ItemChange::Edited(vec![field.into()]);
        let unlinked = ItemChange::Edited(vec!["Notion page".into(), "tickets from Notion".into()]);
        for linked in [2, 3] {
            assert_eq!(change(linked, "notionPageId").change, unlinked);
        }
        let stopped = ItemSummary {
            kind: "Notion database",
            name: "None".into(),
            change: edited("setup"),
        };
        assert_eq!(change(5, "database"), stopped);
        assert_eq!(change(5, "tickets").change, edited("setup of the tickets"));
        assert_eq!(change(5, "sprints").change, edited("setup of the sprints"));
    }

    #[test]
    fn the_people_of_the_recap_are_never_named() {
        let (path, text) = FILES[6];
        let before = parse(path, text);
        let told = |change| ItemSummary {
            kind: "selection",
            name: "People in Team Recap".into(),
            change,
        };
        let added = summarize(None, &before).unwrap();
        assert_eq!(added, told(ItemChange::Added));

        let mut fields = before.fields().unwrap();
        fields.insert("people".into(), json!([]));
        let after = TeamFile::from_fields(&before.path(), fields).unwrap();
        let edited = summarize(Some(&before), &after).unwrap();
        assert_eq!(edited, told(ItemChange::Edited(vec!["people".into()])));
    }

    #[test]
    fn every_kind_of_file_has_a_name() {
        for (path, text) in FILES {
            let summary = summarize(None, &parse(path, text)).unwrap();
            assert!(!summary.name.is_empty(), "{path}");
            assert_eq!(summary.change, ItemChange::Added);
        }
    }
}
