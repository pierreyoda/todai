//! The teams of the tickets: the pages of a database that a column of the tickets relates them to. No network, no
//! database.

use serde::Serialize;
use serde_json::Value;

use super::{
    chantiers::{RawPage, RawValue, TITLE},
    setup::is_named,
    snapshot::{DataColumnKind, DataSourceInfo},
};
use crate::{
    errors::Result,
    team::files::{DataSourceId, NotionName, NotionTickets, PageId},
};

const TEAM_WORDS: &[&str] = &[
    "teams", "team", "équipes", "équipe", "equipes", "equipe", "squads", "squad",
];
const MEMBER_WORDS: &[&str] = &["members", "member", "membres", "membre"];

/// The columns of the tickets that can tell their teams, as `schema` has them: their relations to a database that todai
/// doesn't use, those in `known`, nor for something else in `tickets`.
pub fn team_columns(
    schema: &DataSourceInfo,
    tickets: &NotionTickets,
    known: &[&DataSourceId],
) -> Vec<NotionName> {
    let pull_requests = tickets.pull_request_column.as_ref().map(|it| &it.id);
    let columns = schema.data_columns.iter().filter(|column| {
        let DataColumnKind::Relation { data_source_id, .. } = &column.kind else {
            return false;
        };
        let Ok(source) = DataSourceId::try_from(data_source_id.as_str()) else {
            return false;
        };
        Some(&column.property_id) != pull_requests
            && column.property_id != tickets.chantier_column.id
            && source != tickets.data_source_id
            && !known.contains(&&source)
    });
    columns
        .map(|column| NotionName {
            id: column.property_id.clone(),
            name: column.name.clone(),
        })
        .collect()
}

/// The one of `columns` whose name is that of teams, if any.
pub fn named_after_teams(columns: &[NotionName]) -> Option<&NotionName> {
    let mut columns = columns.iter();
    columns.find(|column| is_named(&column.name, TEAM_WORDS))
}

/// A team that tickets can have.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Team {
    /// Its page.
    pub id: PageId,
    /// Empty for an untitled one.
    pub name: String,
    /// The people in it, by Notion's ID.
    #[serde(skip)]
    pub people: Vec<String>,
}

/// The columns of the database of the teams that tell who is in them: those of its members, or else all those with people.
fn people_columns(schema: &DataSourceInfo) -> Vec<&str> {
    let columns = schema.data_columns.iter();
    let people = columns.filter(|column| column.kind == DataColumnKind::People);
    let of_members = people
        .clone()
        .filter(|column| is_named(&column.name, MEMBER_WORDS));
    let ids: Vec<&str> = of_members.map(|column| &*column.property_id).collect();
    if ids.is_empty() {
        return people.map(|column| &*column.property_id).collect();
    }
    ids
}

/// The columns to ask for.
pub(super) fn columns(schema: &DataSourceInfo) -> Vec<&str> {
    [TITLE].into_iter().chain(people_columns(schema)).collect()
}

/// Reads the page of a team, as Notion answered it with only `columns`.
pub(super) fn parse_team(page: &Value) -> Result<Team> {
    let page = RawPage::read(page)?;
    let mut people: Vec<String> = Vec::new();
    for value in page.values() {
        if let RawValue::People { people: found } = value {
            people.extend(found.iter().map(|person| person.id.clone()));
        }
    }
    Ok(Team {
        id: page.page_id()?,
        name: page.title().trim().into(),
        people,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;
    use crate::notion::{
        snapshot::parse_data_source,
        sprints::tests::{sprint_id, SPRINTS},
        tickets::tests::{schema_json, setup, with_sprints, CHANTIERS},
    };

    pub(crate) const TEAMS: &str = "3f8e1d2c-6b5a-4c9d-8e7f-0a1b2c3d4e5f";
    /// The column of the tickets with their teams.
    pub(crate) const COLUMN: &str = "tM%3Ds";

    /// The ID of the page of the `n`th team.
    pub(crate) fn team_id(n: u32) -> PageId {
        format!("6c7d8e9f0a1b2c3d4e5f6a7b{n:08x}")
            .try_into()
            .unwrap()
    }

    /// The schema `json` of the tickets, once they have teams.
    pub(crate) fn with_teams(mut json: Value) -> Value {
        json["properties"]["Teams"] =
            json!({ "id": COLUMN, "type": "relation", "relation": { "data_source_id": TEAMS } });
        json
    }

    /// The page `json` of a ticket, with the teams `teams`.
    pub(crate) fn in_teams(mut json: Value, teams: &[u32]) -> Value {
        let related: Vec<Value> = teams
            .iter()
            .map(|n| json!({ "id": team_id(*n).as_str() }))
            .collect();
        json["properties"]["Teams"] =
            json!({ "id": COLUMN, "type": "relation", "has_more": false, "relation": related });
        json
    }

    pub(crate) fn teams_schema_json() -> Value {
        json!({
            "object": "data_source", "id": TEAMS, "title": [{ "plain_text": "Teams" }],
            "properties": {
                "Name": { "id": "title", "type": "title", "title": {} },
                "Members": { "id": "mE", "type": "people", "people": {} },
                "Reviewer": { "id": "rE", "type": "people", "people": {} },
            },
        })
    }

    pub(crate) fn team_json(n: u32, name: &str, people: &[&str]) -> Value {
        let people: Vec<Value> = people.iter().map(|id| json!({ "id": id })).collect();
        json!({
            "object": "page", "id": team_id(n).as_str(),
            "created_time": "2026-01-01T09:00:00.000Z", "last_edited_time": "2026-01-01T09:00:00.000Z",
            "properties": {
                "Name": { "id": "title", "type": "title", "title": [{ "plain_text": name }] },
                "Members": { "id": "mE", "type": "people", "people": people },
            },
        })
    }

    #[test]
    fn the_teams_are_in_a_database_that_todai_does_not_use() {
        let mut json = with_teams(with_sprints(schema_json()));
        let known: Vec<DataSourceId> = [CHANTIERS, SPRINTS]
            .map(|id| id.try_into().unwrap())
            .to_vec();
        let known: Vec<&DataSourceId> = known.iter().collect();
        let of = |json: &Value| {
            let schema = parse_data_source(json.clone()).unwrap();
            team_columns(&schema, &setup(), &known)
        };
        let columns = of(&json);
        let names: Vec<&str> = columns.iter().map(|column| &*column.name).collect();
        assert_eq!(names, ["Teams"]);
        assert_eq!(named_after_teams(&columns), columns.first());

        let columns = json["properties"].as_object_mut().unwrap();
        let teams = columns.remove("Teams").unwrap();
        columns.insert("Clients".into(), teams);
        let columns = of(&json);
        assert_eq!(columns.len(), 1);
        assert_eq!(named_after_teams(&columns), None);
    }

    #[test]
    fn the_members_are_the_people_of_a_team() {
        let mut json = teams_schema_json();
        let of = |json: &Value| {
            let schema = parse_data_source(json.clone()).unwrap();
            let columns = columns(&schema);
            columns.into_iter().map(String::from).collect::<Vec<_>>()
        };
        assert_eq!(of(&json), ["title", "mE"]);
        json["properties"]
            .as_object_mut()
            .unwrap()
            .remove("Members");
        assert_eq!(of(&json), ["title", "rE"]);

        let team = parse_team(&team_json(1, " Team A ", &["u1", "u2"])).unwrap();
        assert_eq!((&*team.name, &team.id), ("Team A", &team_id(1)));
        assert_eq!(team.people, ["u1", "u2"]);
        assert_ne!(team.id, sprint_id(1));
    }
}
