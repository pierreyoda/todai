//! Merging an item that changed both here and in the team folder, field by field. No database, no network.

use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{Map, Value};

use super::files::{is_day, TeamFile, MAX_RECAP_PEOPLE};
use crate::errors::{Result, TodaiError};

pub(super) const UPDATED_AT: &str = "updatedAt";
pub(super) const UPDATED_BY: &str = "updatedBy";
pub(super) const DELETED_AT: &str = "deletedAt";
pub(super) const NOTION_PAGE_ID: &str = "notionPageId";
const GITHUB_LOGIN: &str = "githubLogin";
/// The teams of a sprint, and the people who always have their tickets in it: a file only has them if they're set.
pub(super) const TEAMS: &str = "teams";
pub(super) const TEAM_PEOPLE: &str = "teamPeople";

/// What Notion tells of an item that has a page. What it tells of its progress is as for any item.
///
/// A user can also have picked the sprint of a ticket, which its file can't tell: a check corrects it if needed.
const FROM_NOTION: [&str; 7] = [
    "name",
    "title",
    "estimate",
    "startDay",
    "endDay",
    "sprintId",
    "chantierId",
];

/// What happens to a field that both sides changed, to different values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// Set when the item is created, then never changed: always the team's.
    Fixed,
    /// A list whose elements are merged one by one: the additions and the removals of both sides.
    Elements,
    /// The people of Team Recap, one by one too: the last change wins if both sides changed someone, or their order.
    People,
    /// The team's.
    Team,
    /// That of the side that was changed last.
    Latest,
    /// Whether something still applies: not once either side ended it.
    Both,
    /// When the item was last changed, and by whom: tells which side was, but isn't itself a change.
    Update,
    /// Whether the item is deleted, which concerns all its other fields.
    Deletion,
    /// A note that the user shares, whose author is always them: from here, or from another computer of theirs. It's
    /// shared until they stop on either, else it's their choice.
    Note,
    /// The user's choice.
    Ask,
}

fn rule(field: &str) -> Rule {
    match field {
        "formatVersion" | "id" | "login" | "author" | "month" | "createdAt" | "createdBy" => {
            Rule::Fixed
        }
        "tagIds" | "links" | TEAM_PEOPLE => Rule::Elements,
        "people" => Rule::People,
        "position" => Rule::Team,
        "startedAt" | "completedAt" | "syncTickets" | TEAMS => Rule::Latest,
        "fromSprint" => Rule::Both,
        UPDATED_AT | UPDATED_BY => Rule::Update,
        DELETED_AT => Rule::Deletion,
        field if is_day(field) => Rule::Note,
        _ => Rule::Ask,
    }
}

/// Whether both values of `field` are the same to the user: a note is only its text, whenever it was written.
pub(super) fn is_same_value(field: &str, a: &Value, b: &Value) -> bool {
    match rule(field) {
        Rule::Note => a.get("content") == b.get("content"),
        _ => a == b,
    }
}

/// A field that both sides changed to different values: the user picks one.
#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Conflict {
    /// Its name in the file. `deletedAt` when one side deleted the item, and the other one changed it.
    pub field: String,
    /// `null` if the item is new on both sides.
    pub base: Value,
    pub local: Value,
    pub team: Value,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Merge {
    /// The item with the changes of both sides, and the local value of each field in conflict.
    pub file: TeamFile,
    pub conflicts: Vec<Conflict>,
}

/// Whether `a` and `b` are the same, apart from when they were last updated and by whom: writing the same thing again
/// isn't a change. Nor is what never changes: e.g. who created an item here, once the user has another account.
pub fn is_same_content(a: &TeamFile, b: &TeamFile) -> Result<bool> {
    Ok(a == b || (a.path() == b.path() && changed_fields(a, b)?.is_empty()))
}

/// The fields that differ between `a` and `b`, but those that `is_same_content` ignores.
pub(super) fn changed_fields(a: &TeamFile, b: &TeamFile) -> Result<Vec<String>> {
    let (a, b) = (a.fields()?, b.fields()?);
    // Only shared notes and the teams of a sprint can be missing on one side.
    let removed = a.keys().filter(|field| !b.contains_key(*field));
    let fields = b.keys().chain(removed);
    Ok(fields
        .filter(|field| !matches!(rule(field), Rule::Update | Rule::Fixed))
        .filter(|field| !is_same_value(field, value(&a, field), value(&b, field)))
        .cloned()
        .collect())
}

fn content(fields: &Map<String, Value>) -> Vec<(&String, &Value)> {
    fields
        .iter()
        .filter(|(field, _)| !matches!(rule(field), Rule::Update | Rule::Fixed))
        .collect()
}

/// Merges `local`, the item in this workspace, with `team`, the same one in the team version.
///
/// `base` is what both had when last synchronized, if they were. `proposed` is what the user's open proposal (e.g. a
/// pull request) makes of it, if there's one: a value of the team version that's the proposed one comes from the user,
/// once their proposal is accepted. Without this, what the user changed since would look like a conflict, and a tag
/// they removed since would come back.
pub fn merge(
    base: Option<&TeamFile>,
    proposed: Option<&TeamFile>,
    local: &TeamFile,
    team: &TeamFile,
) -> Result<Merge> {
    let path = team.path();
    if [Some(local), base, proposed]
        .into_iter()
        .flatten()
        .any(|file| file.path() != path)
    {
        return Err(TodaiError::InvalidTeamData(format!(
            "{path} can only be merged with itself"
        )));
    }
    let base = base.map(TeamFile::fields).transpose()?.unwrap_or_default();
    let proposed = proposed.map(TeamFile::fields).transpose()?;
    let local = local.fields()?;
    let mut team = team.fields()?;
    // Also the notes that the team version doesn't have
    for day in base
        .keys()
        .chain(local.keys())
        .filter(|field| is_day(field))
    {
        team.entry(day.clone()).or_insert(Value::Null);
    }
    // As well as the teams of a sprint
    for (field, none) in [
        (TEAMS, Value::Null),
        (TEAM_PEOPLE, Value::Array(Vec::new())),
    ] {
        if base.contains_key(field) || local.contains_key(field) {
            team.entry(field).or_insert(none);
        }
    }
    let local_is_latest = value(&local, UPDATED_AT).as_str() > value(&team, UPDATED_AT).as_str();

    let mut merged = Map::new();
    let mut conflicts = Vec::new();
    // The name of a chantier, the title, the weight, the sprint and the chantier of a ticket, or the name and the days of
    // a sprint, then come from its page: the side that read it last has them right.
    let page = value(&team, NOTION_PAGE_ID);
    let is_linked = !page.is_null() && page == value(&local, NOTION_PAGE_ID);
    // Whether each side changed something worth asking before deleting the item. Its position isn't: moving a ticket
    // can move others.
    let mut local_matters = false;
    let mut team_matters = false;
    let mut team_edited_any = false;
    for (field, team_value) in &team {
        let rule = match rule(field) {
            Rule::Ask if is_linked && FROM_NOTION.contains(&field.as_str()) => Rule::Latest,
            rule => rule,
        };
        let local_value = value(&local, field);
        let reference = match &proposed {
            Some(proposed) if is_same_value(field, value(proposed, field), team_value) => {
                team_value
            }
            _ => value(&base, field),
        };
        let merged_value = match rule {
            Rule::Update | Rule::Deletion => continue,
            Rule::Fixed => team_value.clone(),
            Rule::Note => {
                let is_edited = |side| !is_same_value(field, side, reference);
                let kept =
                    if !is_edited(local_value) || is_same_value(field, local_value, team_value) {
                        team_value
                    } else if team_value.is_null() && is_edited(team_value) {
                        // Not shared anymore, whatever was written here since
                        team_value
                    } else {
                        if !local_value.is_null() && is_edited(team_value) {
                            conflicts.push(Conflict {
                                field: field.clone(),
                                base: reference.clone(),
                                local: local_value.clone(),
                                team: team_value.clone(),
                            });
                        }
                        local_value
                    };
                if kept.is_null() {
                    continue;
                }
                kept.clone()
            }
            Rule::Elements | Rule::People => {
                let mut elements = merge_elements(
                    value(&base, field),
                    proposed.as_ref().map(|proposed| value(proposed, field)),
                    local_value,
                    team_value,
                );
                if rule == Rule::People {
                    merge_people(
                        &mut elements,
                        value(&base, field),
                        proposed.as_ref().map(|proposed| value(proposed, field)),
                        local_value,
                        team_value,
                        local_is_latest,
                    );
                }
                local_matters |= elements.local_edited;
                team_matters |= elements.team_edited;
                team_edited_any |= elements.team_edited;
                elements.merged
            }
            Rule::Team | Rule::Latest | Rule::Both | Rule::Ask => {
                let local_edited = local_value != reference;
                let team_edited = team_value != reference;
                local_matters |= local_edited && rule != Rule::Team;
                team_matters |= team_edited && rule != Rule::Team;
                team_edited_any |= team_edited;
                match rule {
                    _ if !local_edited || local_value == team_value => team_value.clone(),
                    _ if !team_edited => local_value.clone(),
                    Rule::Team => team_value.clone(),
                    Rule::Latest if local_is_latest => local_value.clone(),
                    Rule::Latest => team_value.clone(),
                    Rule::Both => Value::Bool(false),
                    _ => {
                        conflicts.push(Conflict {
                            field: field.clone(),
                            base: reference.clone(),
                            local: local_value.clone(),
                            team: team_value.clone(),
                        });
                        local_value.clone()
                    }
                }
            }
        };
        merged.insert(field.clone(), merged_value);
    }

    if let Some(team_value) = team.get(DELETED_AT) {
        let local_value = value(&local, DELETED_AT);
        let reference = match &proposed {
            Some(proposed) if value(proposed, DELETED_AT) == team_value => team_value,
            _ => value(&base, DELETED_AT),
        };
        let local_edited = local_value != reference;
        let team_edited = team_value != reference;
        let (local_deleted, team_deleted) = (!local_value.is_null(), !team_value.is_null());

        let is_conflict = local_deleted != team_deleted
            && match (local_edited, team_edited) {
                // One restored it, the other one deleted it again
                (true, true) => true,
                (true, false) => local_deleted && team_matters,
                (false, true) => team_deleted && local_matters,
                (false, false) => false,
            };
        let merged_value = if is_conflict || (local_edited && !team_edited) {
            local_value
        } else {
            team_value
        };
        // Its other fields only matter if it's kept, as the side that didn't delete it left it.
        if is_conflict || !merged_value.is_null() {
            let kept = if is_conflict && team_deleted {
                &local
            } else {
                &team
            };
            for conflict in conflicts.drain(..) {
                let kept_value = value(kept, &conflict.field).clone();
                merged.insert(conflict.field, kept_value);
            }
        }
        if is_conflict {
            conflicts.push(Conflict {
                field: DELETED_AT.into(),
                base: reference.clone(),
                local: local_value.clone(),
                team: team_value.clone(),
            });
        }
        merged.insert(DELETED_AT.into(), merged_value.clone());
        team_edited_any |= team_edited;
    }

    // Who last changed what's kept. As the team's if nothing here differs from it, so that there's nothing to push.
    let latest = if content(&merged) == content(&team) {
        &team
    } else if !team_edited_any || local_is_latest {
        &local
    } else {
        &team
    };
    for field in [UPDATED_AT, UPDATED_BY] {
        if let Some(value) = latest.get(field) {
            merged.insert(field.into(), value.clone());
        }
    }

    Ok(Merge {
        file: TeamFile::from_fields(&path, merged)?,
        conflicts,
    })
}

/// The value of `field`, `null` if there's none.
fn value<'a>(fields: &'a Map<String, Value>, field: &str) -> &'a Value {
    fields.get(field).unwrap_or(&Value::Null)
}

struct MergedElements {
    merged: Value,
    local_edited: bool,
    team_edited: bool,
}

/// Merges a list, whose elements are only ever added or removed: each one is where the side that changed it put it.
fn merge_elements(
    base: &Value,
    proposed: Option<&Value>,
    local: &Value,
    team: &Value,
) -> MergedElements {
    let base = elements(base);
    let proposed = proposed.map(elements);
    let local = elements(local);
    let team = elements(team);

    let mut merged = Vec::new();
    let mut local_edited = false;
    let mut team_edited = false;
    let keys: BTreeSet<&str> = [Some(&base), proposed.as_ref(), Some(&local), Some(&team)]
        .into_iter()
        .flatten()
        .flat_map(|elements| elements.keys().copied())
        .collect();
    for key in keys {
        let in_local = local.contains_key(key);
        let in_team = team.contains_key(key);
        // The rule of `merge` for proposed values, applied to this element
        let reference = match &proposed {
            Some(proposed) if proposed.contains_key(key) == in_team => in_team,
            _ => base.contains_key(key),
        };
        local_edited |= in_local != reference;
        team_edited |= in_team != reference;
        let is_kept = if in_local != reference {
            in_local
        } else {
            in_team
        };
        if is_kept {
            merged.extend(team.get(key).or(local.get(key)).copied().cloned());
        }
    }
    MergedElements {
        merged: Value::Array(merged),
        local_edited,
        team_edited,
    }
}

/// Completes the merge of the people of Team Recap, `merged` having those to keep: their order, their names and their
/// GitHub usernames. What only one side changed is as it did, and what both did is as the latest one did.
fn merge_people(
    merged: &mut MergedElements,
    base: &Value,
    proposed: Option<&Value>,
    local: &Value,
    team: &Value,
    local_is_latest: bool,
) {
    let mut kept = elements(&merged.merged);
    // The rule of `merge` for proposed values, applied to the order
    let order = match proposed {
        Some(proposed) if !is_moved(proposed, team) => proposed,
        _ => base,
    };
    let (local_moved, team_moved) = (is_moved(order, local), is_moved(order, team));
    let (first, then) = if local_moved && (!team_moved || local_is_latest) {
        (local, team)
    } else {
        (team, local)
    };
    let ids: Vec<&str> = ids(first)
        .chain(ids(then))
        .filter(|id| kept.remove(id).is_some())
        .take(MAX_RECAP_PEOPLE)
        .collect();

    let (mut local_edited, mut team_edited) = (local_moved, team_moved);
    let (base, proposed) = (elements(base), proposed.map(elements).unwrap_or_default());
    let (local, team) = (elements(local), elements(team));
    let mut logins = BTreeSet::new();
    let people = ids.into_iter().filter_map(|id| {
        let (ours, theirs) = (local.get(id), team.get(id));
        let mut person = theirs.or(ours)?.as_object()?.clone();
        if let (Some(ours), Some(theirs)) = (ours, theirs) {
            for (field, kept) in &mut person {
                let of = |person: Option<&&Value>| person.and_then(|it| it.get(field)).cloned();
                let reference = match of(proposed.get(id)) {
                    Some(proposed) if proposed == *kept => Some(proposed),
                    _ => of(base.get(id)),
                };
                let is_edited = |side: &Value| side.get(field) != reference.as_ref();
                let (ours_edited, theirs_edited) = (is_edited(ours), is_edited(theirs));
                local_edited |= ours_edited;
                team_edited |= theirs_edited;
                if ours_edited && (!theirs_edited || local_is_latest) {
                    *kept = ours[field.as_str()].clone();
                }
            }
        }
        // Each side can have given it to someone else
        if let Some(login) = person.get_mut(GITHUB_LOGIN) {
            if !login.is_null() && !logins.insert(login.to_string()) {
                *login = Value::Null;
            }
        }
        Some(Value::Object(person))
    });
    let people = Value::Array(people.collect());
    merged.merged = people;
    merged.local_edited |= local_edited;
    merged.team_edited |= team_edited;
}

/// Whether someone of `after` isn't where they would be if `after` only had people removed from `before`, then others
/// added at its end.
fn is_moved(before: &Value, after: &Value) -> bool {
    let (known, kept) = (elements(before), elements(after));
    let stayed = ids(before).filter(|id| kept.contains_key(id));
    let added = ids(after).filter(|id| !known.contains_key(id));
    !stayed.chain(added).eq(ids(after))
}

fn ids(list: &Value) -> impl Iterator<Item = &str> {
    let list = list.as_array().into_iter().flatten();
    list.filter_map(|element| element.get("id")?.as_str())
}

/// The elements of a list of IDs, or of objects having one, by ID.
fn elements(list: &Value) -> BTreeMap<&str, &Value> {
    list.as_array()
        .into_iter()
        .flatten()
        .filter_map(|element| {
            let id = element.as_str().or_else(|| element.get("id")?.as_str())?;
            Some((id, element))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{
        super::testing::{
            file_with, ticket_with, with, FILES, LINK, OTHER, SPRINT, SPRINT_PAGE, TAG, TICKET_PAGE,
        },
        *,
    };

    const EARLY: &str = "2026-12-23T08:00:00Z";
    const LATE: &str = "2026-12-23T09:00:00Z";

    fn ticket() -> TeamFile {
        ticket_with(json!({}))
    }

    /// The ticket as `login` changed it `at`.
    fn changed(login: &str, at: &str, changes: Value) -> TeamFile {
        with(
            &ticket_with(changes),
            json!({ "updatedAt": at, "updatedBy": login }),
        )
    }

    /// Changed here, then by a teammate.
    fn sides(local: Value, team: Value) -> (TeamFile, TeamFile) {
        (changed("me", EARLY, local), changed("hubot", LATE, team))
    }

    fn field(file: &TeamFile, field: &str) -> Value {
        file.fields().unwrap()[field].clone()
    }

    /// The merge of changes that don't conflict.
    fn merged(base: Option<&TeamFile>, local: &TeamFile, team: &TeamFile) -> TeamFile {
        let merge = merge(base, None, local, team).unwrap();
        assert_eq!(merge.conflicts, []);
        merge.file
    }

    /// The fields in conflict.
    fn asked(merge: &Merge) -> Vec<&str> {
        merge
            .conflicts
            .iter()
            .map(|conflict| conflict.field.as_str())
            .collect()
    }

    /// The chantier of a page, not deleted, as `login` changed it `at`.
    fn chantier(login: &str, at: &str, changes: Value) -> TeamFile {
        let kept = json!({ "deletedAt": null, "updatedAt": at, "updatedBy": login });
        with(&file_with(FILES[3].0, kept), changes)
    }

    #[test]
    fn the_name_of_a_linked_chantier_is_the_latest() {
        let base = chantier("octocat", "2026-12-22T10:00:00Z", json!({}));
        let sides = |changes: [Value; 2], [ours, theirs]: [&str; 2]| {
            let [local, team] = changes;
            (chantier("me", ours, local), chantier("hubot", theirs, team))
        };
        let names = || [json!({ "name": "Ours" }), json!({ "name": "Theirs" })];
        for (times, latest) in [([EARLY, LATE], "Theirs"), ([LATE, EARLY], "Ours")] {
            let (local, team) = sides(names(), times);
            // Also when both imported it, without a common version
            for base in [Some(&base), None] {
                assert_eq!(field(&merged(base, &local, &team), "name"), latest);
            }
        }

        // Unless it's not linked on both sides, or not to the same page
        for page in [Value::Null, json!("f".repeat(32))] {
            let (local, team) = sides(names(), [EARLY, LATE]);
            let local = with(&local, json!({ "notionPageId": page }));
            let merge = merge(Some(&base), None, &local, &team).unwrap();
            assert_eq!(asked(&merge), ["name"], "{page}");
        }
        let unlinked = |file: &TeamFile| with(file, json!({ "notionPageId": null }));
        let (local, team) = sides(names(), [EARLY, LATE]);
        let merge = merge(
            Some(&unlinked(&base)),
            None,
            &unlinked(&local),
            &unlinked(&team),
        );
        assert_eq!(asked(&merge.unwrap()), ["name"]);
    }

    #[test]
    fn what_notion_tells_of_a_synced_ticket_is_the_latest() {
        let points = |value: u32| json!({ "unit": "points", "value": value });
        let side = |login: &str, at: &str, title: &str, weight: u32, page: Value| {
            ticket_with(json!({
                "title": title, "estimate": points(weight), "notionPageId": page,
                "updatedAt": at, "updatedBy": login,
            }))
        };
        for (page, is_synced) in [(json!(TICKET_PAGE), true), (Value::Null, false)] {
            let base = side("octocat", EARLY, "Export", 1, page.clone());
            for (ours, theirs, latest) in [(EARLY, LATE, ("Theirs", 3)), (LATE, EARLY, ("Ours", 2))]
            {
                let local = side("me", ours, "Ours", 2, page.clone());
                let team = side("hubot", theirs, "Theirs", 3, page.clone());
                let merge = merge(Some(&base), None, &local, &team).unwrap();
                if is_synced {
                    assert_eq!(asked(&merge), [""; 0]);
                    assert_eq!(field(&merge.file, "title"), latest.0);
                    assert_eq!(field(&merge.file, "estimate"), points(latest.1));
                } else {
                    assert_eq!(asked(&merge), ["estimate", "title"]);
                }
            }
        }
        // The description is always the user's.
        let described = |login: &str, text: &str| {
            ticket_with(json!({ "description": text, "updatedBy": login, "updatedAt": LATE }))
        };
        let merge = merge(None, None, &described("me", "A"), &described("hubot", "B")).unwrap();
        assert_eq!(asked(&merge), ["description"]);
    }

    #[test]
    fn the_name_and_the_days_of_a_linked_sprint_are_the_latest() {
        let side = |login: &str, at: &str, days: [&str; 2], page: Value| {
            let changes = json!({
                "name": login, "startDay": days[0], "endDay": days[1], "notionPageId": page,
                "updatedAt": at, "updatedBy": login,
            });
            file_with(&format!("sprints/{SPRINT}.json"), changes)
        };
        for (page, is_linked) in [(json!(SPRINT_PAGE), true), (Value::Null, false)] {
            let base = side("octocat", EARLY, ["2027-01-04", "2027-01-15"], page.clone());
            let local = side("me", EARLY, ["2027-01-05", "2027-01-16"], page.clone());
            let team = side("hubot", LATE, ["2027-01-06", "2027-01-17"], page);
            let merge = merge(Some(&base), None, &local, &team).unwrap();
            if is_linked {
                assert_eq!(asked(&merge), [""; 0]);
                assert_eq!(merge.file, team);
            } else {
                assert_eq!(asked(&merge), ["endDay", "name", "startDay"]);
            }
        }
        // The goal is always the user's.
        let with_goal =
            |goal: &str| file_with(&format!("sprints/{SPRINT}.json"), json!({ "goal": goal }));
        let merge = merge(None, None, &with_goal("A"), &with_goal("B")).unwrap();
        assert_eq!(asked(&merge), ["goal"]);
    }

    #[test]
    fn the_tickets_of_a_chantier_are_synced_as_last_picked() {
        let base = chantier("octocat", EARLY, json!({}));
        let stopped = chantier("me", LATE, json!({ "syncTickets": false }));
        assert_eq!(
            field(&merged(Some(&base), &stopped, &base), "syncTickets"),
            false
        );

        // Started by a side while the other one unlinks it: nothing left to sync
        let base = chantier("octocat", EARLY, json!({ "syncTickets": false }));
        let started = chantier("me", LATE, json!({}));
        let unlinked = chantier(
            "hubot",
            LATE,
            json!({ "syncTickets": false, "notionPageId": null }),
        );
        let merged = merged(Some(&base), &started, &unlinked);
        assert_eq!(field(&merged, "syncTickets"), false);
    }

    #[test]
    fn the_sprint_and_the_chantier_of_a_synced_ticket_are_the_latest() {
        let [ours, theirs] = [OTHER, TAG].map(|id| json!({ "sprintId": id, "chantierId": id }));
        for (page, is_synced) in [(json!(TICKET_PAGE), true), (Value::Null, false)] {
            let of_page = |file: &TeamFile| with(file, json!({ "notionPageId": page }));
            for (at, latest) in [([EARLY, LATE], TAG), ([LATE, EARLY], OTHER)] {
                let local = of_page(&changed("me", at[0], ours.clone()));
                let team = of_page(&changed("hubot", at[1], theirs.clone()));
                let merge = merge(Some(&of_page(&ticket())), None, &local, &team).unwrap();
                if is_synced {
                    assert_eq!(asked(&merge), [""; 0]);
                    assert_eq!(field(&merge.file, "sprintId"), latest);
                    assert_eq!(field(&merge.file, "chantierId"), latest);
                } else {
                    assert_eq!(asked(&merge), ["chantierId", "sprintId"]);
                }
            }
        }
    }

    #[test]
    fn the_teams_of_a_sprint_are_the_last_picked_ones_with_everyone() {
        let [ada, tom] =
            ["1", "2"].map(|digit| format!("5a0c1c5e-3f1b-4b57-9a77-0c1f2d3e4f5{digit}"));
        let sprint = |login: &str, at: &str, teams: Option<bool>, people: &[&String]| {
            let kept = json!({ "deletedAt": null, "updatedAt": at, "updatedBy": login });
            let file = file_with(FILES[2].0, kept);
            let mut fields = file.fields().unwrap();
            if let Some(without_team) = teams {
                let column = json!({ "id": "tM", "name": "Teams" });
                let teams = json!({ "column": column, "picked": [], "withoutTeam": without_team });
                fields.insert(TEAMS.into(), teams);
                fields.insert(TEAM_PEOPLE.into(), json!(people));
            }
            TeamFile::from_fields(&file.path(), fields).unwrap()
        };
        let base = sprint("octocat", "2026-12-22T10:00:00Z", None, &[]);
        let local = sprint("me", EARLY, Some(true), &[&ada]);
        let team = sprint("hubot", LATE, Some(false), &[&tom]);
        let both = merged(Some(&base), &local, &team);
        assert_eq!(field(&both, TEAMS)["withoutTeam"], json!(false));
        assert_eq!(field(&both, TEAM_PEOPLE), json!([ada, tom]));

        // Only on one side, whichever it is
        let same = sprint("hubot", LATE, None, &[]);
        let ours = merged(Some(&base), &local, &same);
        assert_eq!(field(&ours, TEAM_PEOPLE), json!([ada]));
        let mine = sprint("me", EARLY, None, &[]);
        let theirs = merged(Some(&base), &mine, &team);
        assert_eq!(field(&theirs, TEAMS), field(&team, TEAMS));
        // Then not anymore
        let gone = merged(Some(&local), &local, &same);
        assert!(!gone.fields().unwrap().contains_key(TEAMS));
        assert!(!merged(Some(&base), &mine, &same)
            .fields()
            .unwrap()
            .contains_key(TEAMS));
    }

    #[test]
    fn a_chantier_of_the_user_of_either_side_is_not_from_a_sprint() {
        let side = |login: &str, at: &str, changes: Value| {
            let added = json!({ "syncTickets": false, "fromSprint": true });
            with(&chantier(login, at, added), changes)
        };
        let base = side("octocat", EARLY, json!({}));
        let moved = |login: &str| side(login, EARLY, json!({ "fromSprint": false }));
        let colored = |login: &str| side(login, LATE, json!({ "color": "#000000" }));
        for (local, team) in [
            (moved("me"), colored("hubot")),
            (colored("me"), moved("hubot")),
        ] {
            let merged = merged(Some(&base), &local, &team);
            assert_eq!(field(&merged, "fromSprint"), false);
            assert_eq!(field(&merged, "color"), "#000000");
        }
        // Without a common version
        for (local, team) in [
            (moved("me"), side("hubot", LATE, json!({}))),
            (side("me", LATE, json!({})), moved("hubot")),
        ] {
            assert_eq!(field(&merged(None, &local, &team), "fromSprint"), false);
        }

        // Synced by one side
        let started = side(
            "me",
            LATE,
            json!({ "syncTickets": true, "fromSprint": false }),
        );
        let merged = merged(Some(&base), &started, &colored("hubot"));
        assert_eq!(field(&merged, "syncTickets"), true);
        assert_eq!(field(&merged, "fromSprint"), false);
    }

    #[test]
    fn the_tickets_of_a_sprint_are_synced_as_last_picked() {
        let side = |login: &str, at: &str, is_synced: bool| {
            let changes = json!({ "syncTickets": is_synced, "updatedAt": at, "updatedBy": login });
            file_with(&format!("sprints/{SPRINT}.json"), changes)
        };
        for (at, latest) in [([EARLY, LATE], false), ([LATE, EARLY], true)] {
            let (local, team) = (side("me", at[0], true), side("hubot", at[1], false));
            assert_eq!(field(&merged(None, &local, &team), "syncTickets"), latest);
        }
    }

    #[test]
    fn two_pages_for_a_chantier_are_asked() {
        let [ours, theirs] = ["a", "b"].map(|digit| json!({ "notionPageId": digit.repeat(32) }));
        let base = chantier("octocat", EARLY, json!({ "notionPageId": null }));
        let (local, team) = (chantier("me", EARLY, ours), chantier("hubot", LATE, theirs));
        let merge = merge(Some(&base), None, &local, &team).unwrap();
        assert_eq!(asked(&merge), [NOTION_PAGE_ID]);
    }

    #[test]
    fn two_notion_databases_are_one_question() {
        let file = |login: &str, changes: Value| {
            let mut database =
                file_with(FILES[5].0, json!({})).fields().unwrap()["database"].clone();
            for (field, value) in changes.as_object().unwrap() {
                database[field] = value.clone();
            }
            file_with(
                FILES[5].0,
                json!({ "database": database, "updatedBy": login }),
            )
        };
        let local = file("me", json!({ "title": "Ours", "typeColumn": null }));
        let team = file("hubot", json!({ "dueColumn": null }));
        for base in [Some(&file("octocat", json!({}))), None] {
            let merge = merge(base, None, &local, &team).unwrap();
            assert_eq!(asked(&merge), ["database"]);
            assert_eq!(field(&merge.file, "database"), field(&local, "database"));
        }
    }

    /// The people of Team Recap as `login` left them `at`: each one's number, name and GitHub username, or `-`.
    fn recap(login: &str, at: &str, people: &[&str]) -> TeamFile {
        let people = people.iter().map(|person| {
            let words: Vec<&str> = person.split(' ').collect();
            let login = Some(words[2]).filter(|login| *login != "-");
            json!({ "id": format!("0194a0c0-0000-7000-8000-{:0>12}", words[0]), "name": words[1], "githubLogin": login })
        });
        let people: Vec<Value> = people.collect();
        file_with(
            "recap.json",
            json!({ "people": people, "updatedAt": at, "updatedBy": login }),
        )
    }

    fn people(file: &TeamFile) -> Vec<String> {
        let people = field(file, "people");
        let person = |person: &Value| {
            let number = person["id"].as_str().unwrap()[24..].trim_start_matches('0');
            let login = person["githubLogin"].as_str().unwrap_or("-");
            format!("{number} {} {login}", person["name"].as_str().unwrap())
        };
        people.as_array().unwrap().iter().map(person).collect()
    }

    /// The people that both sides keep, from the same ones: first with the changes here as the latest ones, then with
    /// those of the team.
    fn both_ways(base: Option<&[&str]>, ours: &[&str], theirs: &[&str]) -> [Vec<String>; 2] {
        let base = base.map(|people| recap("octocat", "2026-12-22T10:00:00Z", people));
        [(LATE, EARLY), (EARLY, LATE)].map(|(at, team_at)| {
            let (local, team) = (recap("me", at, ours), recap("hubot", team_at, theirs));
            people(&merged(base.as_ref(), &local, &team))
        })
    }

    const MONA: &str = "1 Mona mona";
    const ZOE: &str = "2 Zoe -";
    const ADA: &str = "3 Ada -";
    const INES: &str = "4 Ines -";
    const TOM: &str = "5 Tom -";

    #[test]
    fn the_people_that_each_side_adds_or_removes_are_so_for_both() {
        let base: Option<&[&str]> = Some(&[MONA, ZOE, ADA]);
        assert_eq!(
            both_ways(base, &[MONA, ZOE, ADA, INES], &[MONA, ZOE, ADA, TOM]),
            [[MONA, ZOE, ADA, TOM, INES]; 2]
        );
        assert_eq!(
            both_ways(base, &[MONA, ADA], &[MONA, ZOE, ADA]),
            [[MONA, ADA]; 2]
        );
        assert_eq!(
            both_ways(base, &[MONA, ZOE, ADA], &[MONA, ADA]),
            [[MONA, ADA]; 2]
        );
        // Even if the other side changed them
        assert_eq!(
            both_ways(base, &[MONA, "2 Zoe zoe-m", ADA], &[MONA, ADA, TOM]),
            [[MONA, ADA, TOM]; 2]
        );
        // Two first choices
        assert_eq!(
            both_ways(None, &[ZOE, MONA], &[MONA, ADA]),
            [[MONA, ADA, ZOE]; 2]
        );
        let none: [String; 0] = [];
        assert_eq!(
            both_ways(base, &[], &[MONA, ZOE, ADA]),
            [none.clone(), none]
        );
    }

    #[test]
    fn the_latest_name_and_username_of_someone_are_kept() {
        let base: Option<&[&str]> = Some(&[MONA, ZOE]);
        assert_eq!(
            both_ways(base, &[MONA, "2 Zoé zoe-m"], &[MONA, "2 Zoey zoe"]),
            [[MONA, "2 Zoé zoe-m"], [MONA, "2 Zoey zoe"]]
        );
        // One each: no need to choose
        assert_eq!(
            both_ways(base, &[MONA, "2 Zoe zoe-m"], &[MONA, "2 Zoey -"]),
            [[MONA, "2 Zoey zoe-m"]; 2]
        );
        assert_eq!(
            both_ways(None, &["2 Zoe zoe-m"], &["2 Zoe -"]),
            [["2 Zoe zoe-m"], ["2 Zoe -"]]
        );
    }

    #[test]
    fn the_latest_order_is_kept_with_the_others_at_its_end() {
        let base: Option<&[&str]> = Some(&[MONA, ZOE, ADA]);
        // Only one side changed it
        for (ours, theirs) in [
            (&[ADA, MONA, ZOE][..], &[MONA, ZOE, ADA, TOM][..]),
            (&[MONA, ZOE, ADA, TOM], &[ADA, MONA, ZOE]),
        ] {
            assert_eq!(both_ways(base, ours, theirs), [[ADA, MONA, ZOE, TOM]; 2]);
        }
        // Someone new, but first
        assert_eq!(
            both_ways(base, &[INES, MONA, ZOE, ADA], &[MONA, ZOE, ADA, TOM]),
            [[INES, MONA, ZOE, ADA, TOM]; 2]
        );
        assert_eq!(
            both_ways(base, &[ADA, ZOE, MONA, INES], &[ZOE, MONA, ADA, TOM]),
            [[ADA, ZOE, MONA, INES, TOM], [ZOE, MONA, ADA, TOM, INES]]
        );
    }

    #[test]
    fn a_username_is_only_the_one_of_the_first_person() {
        let base: Option<&[&str]> = Some(&[ZOE, ADA]);
        assert_eq!(
            both_ways(base, &[ZOE, "3 Ada hubot"], &["2 Zoe hubot", ADA]),
            [["2 Zoe hubot", ADA]; 2]
        );
        // Not when a side only gave it to someone else
        assert_eq!(
            both_ways(
                Some(&["2 Zoe hubot", ADA]),
                &[ZOE, "3 Ada hubot"],
                &["2 Zoe hubot", ADA, TOM]
            ),
            [[ZOE, "3 Ada hubot", TOM]; 2]
        );
    }

    #[test]
    fn a_recap_never_gets_too_many_people() {
        let many = |from: usize| -> Vec<String> {
            (from..from + MAX_RECAP_PEOPLE)
                .map(|number| format!("{number} Someone -"))
                .collect()
        };
        let (ours, theirs) = (many(1), many(51));
        let [ours, theirs] =
            [&ours, &theirs].map(|people| people.iter().map(|it| &**it).collect::<Vec<_>>());
        assert_eq!(both_ways(None, &ours, &theirs), [theirs.clone(), theirs]);
    }

    #[test]
    fn people_changed_since_an_accepted_proposal_stay_so() {
        let base = recap("octocat", EARLY, &[MONA, ZOE]);
        let proposed = recap("me", EARLY, &[ADA, "1 Mona -", ZOE]);
        // Accepted, then a teammate adds someone. Meanwhile, the user takes all of it back.
        let team = recap("hubot", LATE, &[ADA, "1 Mona -", ZOE, TOM]);
        let local = recap("me", LATE, &[MONA, ZOE]);
        let merge = merge(Some(&base), Some(&proposed), &local, &team).unwrap();
        assert_eq!(merge.conflicts, []);
        assert_eq!(people(&merge.file), [MONA, ZOE, TOM]);
    }

    #[test]
    fn a_merge_that_changes_nobody_leaves_nothing_to_push() {
        let base = recap("octocat", EARLY, &[MONA, ZOE]);
        let team = recap("hubot", LATE, &[ZOE, "1 Mona -"]);
        for local in [base.clone(), recap("me", LATE, &[ZOE, "1 Mona -"])] {
            assert_eq!(merged(Some(&base), &local, &team), team);
        }
        let local = recap("me", LATE, &[MONA, ZOE, TOM]);
        assert_eq!(
            field(&merged(Some(&base), &local, &base), "updatedBy"),
            "me"
        );
    }

    /// Notes of the same month, by day: their text, and when they were edited.
    fn notes(notes: &[(&str, &str, &str)]) -> TeamFile {
        let mut fields = Map::new();
        fields.insert("author".into(), json!("octocat"));
        fields.insert("month".into(), json!("2026-12"));
        for (day, content, at) in notes {
            let note = json!({ "content": content, "createdAt": EARLY, "updatedAt": at });
            fields.insert((*day).into(), note);
        }
        TeamFile::from_fields(
            &super::super::testing::path("notes/octocat/2026-12.json"),
            fields,
        )
        .unwrap()
    }

    #[test]
    fn notes_are_merged_by_day() {
        let (a, b) = ("2026-12-21", "2026-12-22");
        let base = notes(&[(a, "A", EARLY)]);
        let both = notes(&[(a, "A", EARLY), (b, "B", LATE)]);
        let other = notes(&[(b, "B", LATE)]);
        assert_eq!(merged(Some(&base), &both, &base), both);
        assert_eq!(merged(Some(&base), &base, &both), both);
        assert_eq!(merged(None, &base, &other), both);
        assert_eq!(changed_fields(&base, &both).unwrap(), [b]);
        assert_eq!(changed_fields(&both, &base).unwrap(), [b]);

        // The same text written at another time isn't a change
        let touched = notes(&[(a, "A", LATE)]);
        assert!(is_same_content(&base, &touched).unwrap());
        assert_eq!(merged(None, &touched, &base), base);
    }

    #[test]
    fn a_note_is_shared_until_either_side_stops() {
        let day = "2026-12-21";
        let base = notes(&[(day, "A", EARLY)]);
        let edited = notes(&[(day, "B", LATE)]);
        let none = notes(&[]);
        for (local, team) in [
            (&none, &base),
            (&base, &none),
            (&none, &edited),
            (&edited, &none),
            (&none, &none),
        ] {
            assert_eq!(merged(Some(&base), local, team), none);
        }
        // Shared again here
        assert_eq!(merged(Some(&none), &edited, &none), edited);
        let accepted = merge(Some(&base), Some(&none), &edited, &none).unwrap();
        assert_eq!((accepted.file, accepted.conflicts), (edited, vec![]));
    }

    #[test]
    fn different_texts_for_a_day_are_asked() {
        let day = "2026-12-21";
        let texts = ["A", "B", "C"].map(|text| notes(&[(day, text, EARLY)]));
        let [a, b, c] = &texts;
        for base in [None, Some(a)] {
            let merge = merge(base, None, b, c).unwrap();
            assert_eq!(asked(&merge), [day]);
            assert_eq!(merge.conflicts[0].team["content"], json!("C"));
            assert_eq!(&merge.file, b);
        }
    }

    #[test]
    fn a_change_of_only_one_side_is_kept() {
        let base = ticket();
        for changes in [
            json!({ "title": "New" }),
            json!({ "description": null }),
            json!({ "day": null, "sprintId": null, "chantierId": OTHER }),
            json!({ "tagIds": [TAG, OTHER], "links": [] }),
            json!({ "position": "8180", "urgent": false }),
            json!({ "startedAt": null, "completedAt": EARLY }),
            json!({ "deletedAt": EARLY }),
        ] {
            let change = changed("me", EARLY, changes);
            assert_eq!(merged(Some(&base), &change, &base), change);
            assert_eq!(merged(Some(&base), &base, &change), change);
        }
        assert_eq!(merged(Some(&base), &base, &base), base);
    }

    #[test]
    fn a_change_here_is_ours_even_if_our_clock_is_late() {
        let base = ticket();
        let local = changed("me", "2020-01-01T00:00:00Z", json!({ "title": "New" }));
        assert_eq!(merged(Some(&base), &local, &base), local);
    }

    #[test]
    fn different_fields_are_both_kept() {
        let (local, team) = sides(json!({ "title": "New" }), json!({ "assignee": "hubot" }));
        let expected = changed(
            "hubot",
            LATE,
            json!({ "title": "New", "assignee": "hubot" }),
        );
        assert_eq!(merged(Some(&ticket()), &local, &team), expected);
    }

    #[test]
    fn the_same_change_on_both_sides_is_not_a_conflict() {
        let changes = json!({ "title": "New", "deletedAt": EARLY, "tagIds": [] });
        // The latest here, but there's nothing to push
        let local = changed("me", LATE, changes.clone());
        let team = changed("hubot", EARLY, changes);
        assert_eq!(merged(Some(&ticket()), &local, &team), team);
    }

    #[test]
    fn a_new_update_date_alone_is_not_a_change() {
        let base = ticket();
        let touched = changed("me", LATE, json!({}));
        assert!(is_same_content(&base, &touched).unwrap());
        assert!(!is_same_content(&base, &ticket_with(json!({ "title": "New" }))).unwrap());
        assert_eq!(merged(Some(&base), &touched, &base), base);

        // E.g. changed then changed back, while a teammate deleted it
        let deleted = changed("hubot", EARLY, json!({ "deletedAt": EARLY }));
        assert_eq!(merged(Some(&base), &touched, &deleted), deleted);
    }

    #[test]
    fn additions_and_removals_of_both_sides_apply_to_tags_and_links() {
        // One side adds a tag, the other one removes the first one
        let (local, team) = sides(json!({ "tagIds": [TAG, OTHER] }), json!({ "tagIds": [] }));
        for (local, team) in [(&local, &team), (&team, &local)] {
            assert_eq!(
                field(&merged(Some(&ticket()), local, team), "tagIds"),
                json!([OTHER])
            );
        }

        let link =
            |id: &str| json!({ "id": id, "url": "https://example.org/", "createdAt": EARLY });
        let third = "0194a0c0-0000-7000-8000-000000000008";
        let kept = field(&ticket(), "links")[0].clone();
        let (local, team) = sides(
            json!({ "links": [kept, link(OTHER)] }),
            json!({ "links": [link(third)] }),
        );
        let links = field(&merged(Some(&ticket()), &local, &team), "links");
        assert_eq!(links, json!([link(OTHER), link(third)]), "Without {LINK}");
    }

    #[test]
    fn the_position_of_the_team_wins() {
        let (local, team) = sides(json!({ "position": "8180" }), json!({ "position": "7f80" }));
        for (local, team) in [(&local, &team), (&team, &local)] {
            let position = field(&merged(Some(&ticket()), local, team), "position");
            assert_eq!(position, field(team, "position"));
        }
    }

    #[test]
    fn the_latest_change_wins_for_when_it_was_updated_started_and_completed() {
        // The latest change decides, not the latest date: a ticket can be reopened.
        let (early, late) = sides(
            json!({ "startedAt": LATE, "completedAt": LATE }),
            json!({ "startedAt": null, "completedAt": EARLY }),
        );
        for (local, team) in [(&early, &late), (&late, &early)] {
            let merged = merged(Some(&ticket()), local, team);
            for name in ["startedAt", "completedAt", "updatedAt", "updatedBy"] {
                assert_eq!(field(&merged, name), field(&late, name), "{name}");
            }
        }
    }

    #[test]
    fn a_field_changed_to_different_values_is_asked() {
        for (name, ours, theirs) in [
            ("title", json!("Ours"), json!("Theirs")),
            ("description", json!("Ours"), json!(null)),
            ("day", json!(null), json!("2027-02-01")),
            ("sprintId", json!(OTHER), json!(null)),
            ("chantierId", json!(null), json!(OTHER)),
            ("assignee", json!("me"), json!("hubot")),
            (
                "estimate",
                json!(null),
                json!({ "unit": "minutes", "value": 30 }),
            ),
        ] {
            let (local, team) = sides(
                json!({ name: ours }),
                json!({ name: theirs, "urgent": false }),
            );
            let merge = merge(Some(&ticket()), None, &local, &team).unwrap();
            let conflict = Conflict {
                field: name.into(),
                base: field(&ticket(), name),
                local: ours.clone(),
                team: theirs,
            };
            assert_eq!(merge.conflicts, [conflict]);
            // The local value stays, and the rest is merged
            assert_eq!(field(&merge.file, name), ours);
            assert_eq!(field(&merge.file, "urgent"), json!(false));
        }
    }

    #[test]
    fn a_deletion_and_an_edit_are_asked_as_a_whole() {
        let edited = json!({ "title": "Edited", "completedAt": EARLY });
        let deleted = json!({ "title": "Renamed, then deleted", "deletedAt": EARLY });
        for (local, team) in [(&edited, &deleted), (&deleted, &edited)] {
            let (local, team) = sides(local.clone(), team.clone());
            let merge = merge(Some(&ticket()), None, &local, &team).unwrap();
            assert_eq!(asked(&merge), ["deletedAt"]);
            assert_eq!(merge.conflicts[0].local, field(&local, "deletedAt"));
            assert_eq!(merge.conflicts[0].team, field(&team, "deletedAt"));
            assert_eq!(field(&merge.file, "deletedAt"), field(&local, "deletedAt"));
            // If kept, as it was edited
            assert_eq!(field(&merge.file, "title"), json!("Edited"));
        }

        // Tags and links are part of the ticket
        let (local, team) = sides(json!({ "deletedAt": EARLY }), json!({ "tagIds": [] }));
        let merge = merge(Some(&ticket()), None, &local, &team).unwrap();
        assert_eq!(asked(&merge), ["deletedAt"]);
    }

    #[test]
    fn a_deletion_wins_over_a_move() {
        let (local, team) = sides(json!({ "deletedAt": EARLY }), json!({ "position": "7f80" }));
        for (local, team) in [(&local, &team), (&team, &local)] {
            assert_eq!(
                field(&merged(Some(&ticket()), local, team), "deletedAt"),
                json!(EARLY)
            );
        }
    }

    #[test]
    fn nothing_is_asked_about_an_item_that_both_sides_deleted() {
        let (local, team) = sides(
            json!({ "deletedAt": EARLY, "title": "Ours" }),
            json!({ "deletedAt": LATE, "title": "Theirs" }),
        );
        assert_eq!(merged(Some(&ticket()), &local, &team), team);
    }

    #[test]
    fn a_restored_item_stays_restored_unless_it_was_deleted_again() {
        let deleted = ticket_with(json!({ "deletedAt": "2026-12-22T09:00:00Z" }));
        let restored = changed("me", EARLY, json!({}));
        assert_eq!(merged(Some(&deleted), &restored, &deleted), restored);
        // An old copy, still deleted
        assert_eq!(merged(Some(&deleted), &deleted, &restored), restored);

        let again = changed("hubot", LATE, json!({ "deletedAt": LATE }));
        let merge = merge(Some(&deleted), None, &restored, &again).unwrap();
        assert_eq!(asked(&merge), ["deletedAt"]);
    }

    #[test]
    fn without_a_base_only_the_differences_are_asked() {
        let (local, team) = sides(
            json!({ "title": "Ours", "day": null, "tagIds": [OTHER] }),
            json!({ "title": "Theirs" }),
        );
        let merge = merge(None, None, &local, &team).unwrap();
        assert_eq!(asked(&merge), ["title"]);
        assert_eq!(merge.conflicts[0].base, Value::Null);
        assert_eq!(field(&merge.file, "day"), field(&team, "day"));
        assert_eq!(field(&merge.file, "tagIds"), json!([TAG, OTHER]));
        assert_eq!(merged(None, &team, &team), team);
    }

    #[test]
    fn what_never_changes_stays_as_the_team_has_it() {
        let (local, team) = sides(json!({ "createdBy": "me" }), json!({}));
        assert_eq!(merged(Some(&ticket()), &local, &team), team);
    }

    #[test]
    fn the_other_files_merge_by_field_too() {
        for (at, both, ours, theirs) in [
            (
                "team.json",
                "name",
                json!({ "name": "Ours" }),
                json!({ "name": "Theirs" }),
            ),
            (
                "sprints/0194a0c0-0000-7000-8000-000000000003.json",
                "goal",
                json!({ "goal": "Ours", "endDay": "2027-01-16" }),
                json!({ "goal": null, "name": "Theirs" }),
            ),
        ] {
            let base = file_with(at, json!({}));
            let merge = merge(
                Some(&base),
                None,
                &file_with(at, ours.clone()),
                &file_with(at, theirs),
            )
            .unwrap();
            assert_eq!(asked(&merge), [both]);
            for (name, value) in ours.as_object().unwrap() {
                assert_eq!(field(&merge.file, name), *value);
            }
        }
    }

    #[test]
    fn different_items_are_never_merged() {
        let tag = file_with(&format!("tags/{TAG}.json"), json!({}));
        assert!(merge(None, None, &ticket(), &tag).is_err());
        assert!(merge(Some(&tag), None, &ticket(), &ticket()).is_err());
        assert!(!is_same_content(&ticket(), &tag).unwrap());
    }

    #[test]
    fn a_change_made_since_an_accepted_proposal_is_kept() {
        // Proposed, then changed again; meanwhile, the proposal was accepted.
        let base = ticket();
        let proposed = changed(
            "me",
            EARLY,
            json!({ "title": "Proposed", "startedAt": EARLY, "position": "8180" }),
        );
        let local = changed(
            "me",
            LATE,
            json!({ "title": "Since", "startedAt": null, "position": "8280" }),
        );
        let merge = merge(Some(&base), Some(&proposed), &local, &proposed).unwrap();
        assert_eq!((merge.conflicts, merge.file), (vec![], local.clone()));

        // Without the proposal, it would be a conflict
        let merge = super::merge(Some(&base), None, &local, &proposed).unwrap();
        assert_eq!(asked(&merge), ["title"]);
    }

    #[test]
    fn a_field_the_team_changed_to_something_else_than_proposed_is_asked() {
        let proposed = changed("me", EARLY, json!({ "title": "Proposed", "urgent": false }));
        // Accepted, then renamed by a teammate
        let team = changed("hubot", LATE, json!({ "title": "Theirs", "urgent": false }));
        let merge = merge(Some(&ticket()), Some(&proposed), &proposed, &team).unwrap();
        assert_eq!(asked(&merge), ["title"]);
        assert_eq!(merge.conflicts[0].base, field(&ticket(), "title"));
    }

    #[test]
    fn an_open_proposal_leaves_the_local_changes_to_push() {
        let base = ticket();
        let proposed = changed(
            "me",
            EARLY,
            json!({ "title": "Proposed", "tagIds": [TAG, OTHER] }),
        );
        let merge = merge(Some(&base), Some(&proposed), &proposed, &base).unwrap();
        assert_eq!((merge.conflicts, merge.file), (vec![], proposed));
    }

    #[test]
    fn a_tag_or_a_link_removed_since_an_accepted_proposal_does_not_return() {
        let base = ticket_with(json!({ "tagIds": [], "links": [] }));
        // A teammate also added a tag to the accepted proposal: the lists differ, but not the elements proposed.
        let third = "0194a0c0-0000-7000-8000-000000000008";
        let proposed = ticket();
        let team = changed("hubot", EARLY, json!({ "tagIds": [TAG, third] }));
        let local = changed("me", LATE, json!({ "tagIds": [], "links": [] }));
        let merge = merge(Some(&base), Some(&proposed), &local, &team).unwrap();
        assert_eq!(merge.conflicts, []);
        assert_eq!(field(&merge.file, "tagIds"), json!([third]));
        assert_eq!(field(&merge.file, "links"), json!([]));

        // Nor does one whose removal was accepted leave again once added back
        let removed = ticket_with(json!({ "tagIds": [] }));
        let added_back = changed("me", LATE, json!({ "tagIds": [TAG] }));
        let merge = super::merge(Some(&ticket()), Some(&removed), &added_back, &removed).unwrap();
        assert_eq!(field(&merge.file, "tagIds"), json!([TAG]));
    }

    #[test]
    fn a_ticket_deleted_since_its_accepted_proposal_stays_deleted() {
        let proposed = changed("me", EARLY, json!({ "title": "Proposed" }));
        let deleted = with(&proposed, json!({ "deletedAt": LATE, "updatedAt": LATE }));
        // Also when the ticket itself was new in the proposal
        for base in [Some(&ticket()), None] {
            let merge = merge(base, Some(&proposed), &deleted, &proposed).unwrap();
            assert_eq!((merge.conflicts, &merge.file), (vec![], &deleted));
        }
    }
}
