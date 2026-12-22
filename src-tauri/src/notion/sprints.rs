//! What a sprint's page tells in Notion: read from the columns that the user picked (see `NotionSprints`), by their ID.
//! No network, no database.

use jiff::Timestamp;
use serde_json::Value;

use super::{
    chantiers::{RawPage, RawValue, TITLE},
    snapshot::DataSourceInfo,
};
use crate::{
    errors::Result,
    models::core::Day,
    team::files::{NotionSprints, PageId},
};

/// How many sprints todai gets after the current one: enough to plan, without those of a whole year.
pub const NEXT_SPRINTS: usize = 3;

/// The page of a sprint, as Notion last told about it.
#[derive(Debug, Clone, PartialEq)]
pub struct SprintPage {
    pub page_id: PageId,
    /// Empty for an untitled page.
    pub title: String,
    /// `None` if one of them is missing, or if they're reversed.
    pub days: Option<SprintDays>,
    pub created_at: Timestamp,
}

/// The first and the last day of a sprint, which are both part of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SprintDays {
    pub start: Day,
    pub end: Day,
}

/// The sprints of a database.
#[derive(Debug, Clone, PartialEq)]
pub enum SprintsAnswer {
    Found {
        /// By creation date.
        pages: Vec<SprintPage>,
        /// Whether all of them are there.
        is_complete: bool,
    },
    /// The database doesn't have these picked columns anymore.
    MissingColumns(Vec<String>),
    /// The token can't read the database.
    NoAccess,
}

/// The names of the picked columns that `schema` doesn't have anymore: without one of them, no sprint would have days.
pub(super) fn missing_columns(sprints: &NotionSprints, schema: &DataSourceInfo) -> Vec<String> {
    let picked = [Some(&sprints.start_column), sprints.end_column.as_ref()];
    let picked = picked.into_iter().flatten();
    picked
        .filter(|column| !schema.has_date_column(&column.id))
        .map(|column| column.name.clone())
        .collect()
}

pub(super) fn columns(sprints: &NotionSprints) -> Vec<&str> {
    let end = sprints.end_column.as_ref().map(|column| &*column.id);
    [TITLE, &*sprints.start_column.id]
        .into_iter()
        .chain(end)
        .collect()
}

/// Reads the page of a sprint, as Notion answered it. The times are ignored: a sprint is made of days.
pub(super) fn parse_sprint(sprints: &NotionSprints, page: &Value) -> Result<SprintPage> {
    let page = RawPage::read(page)?;
    let dates = |id: &str| match page.value(id) {
        Some(RawValue::Date { date }) => date.as_ref(),
        _ => None,
    };
    let start = dates(&sprints.start_column.id);
    let end = match &sprints.end_column {
        Some(column) => dates(&column.id).and_then(|dates| dates.last_day()),
        None => start.and_then(|dates| dates.end_day()),
    };
    let days = start
        .and_then(|dates| dates.first_day())
        .zip(end)
        .map(|(start, end)| SprintDays { start, end })
        .filter(|days| days.start <= days.end);
    Ok(SprintPage {
        page_id: page.page_id()?,
        title: page.title().trim().into(),
        days,
        created_at: page.created_time,
    })
}

/// The pages of `pages` that todai has a sprint for on the day `today`, in the order of their days: the current ones,
/// then the next `NEXT_SPRINTS`.
pub fn arriving<'a>(pages: &'a [SprintPage], today: &Day) -> Vec<(&'a SprintPage, &'a SprintDays)> {
    let mut left: Vec<_> = pages
        .iter()
        .filter_map(|page| Some((page, page.days.as_ref()?)))
        .filter(|(_, days)| days.end >= *today)
        .collect();
    // The same order for every teammate
    left.sort_by_key(|(page, days)| {
        (
            days.start.raw.clone(),
            days.end.raw.clone(),
            page.page_id.as_str(),
        )
    });
    let current = left.partition_point(|(_, days)| days.start <= *today);
    left.truncate(current + NEXT_SPRINTS);
    left
}

#[cfg(test)]
pub(crate) mod tests {
    use serde_json::json;

    use super::*;
    use crate::notion::snapshot::parse_data_source;

    pub(crate) const SPRINTS: &str = "3c5d8e21-7a4b-4c19-9e06-1f2a3b4c5d6e";

    /// The setup of the sprints, as picked.
    pub(crate) fn setup() -> NotionSprints {
        serde_json::from_value(json!({
            "dataSourceId": SPRINTS,
            "title": "Sprints",
            "startColumn": { "id": "sT%3Aa", "name": "Start" },
            "endColumn": { "id": "eN%3Fd", "name": "End" },
        }))
        .unwrap()
    }

    pub(crate) fn schema_json() -> Value {
        json!({
            "object": "data_source", "id": SPRINTS, "title": [{ "plain_text": "Sprints" }],
            "properties": {
                "Name": { "id": "title", "type": "title", "title": {} },
                "Start": { "id": "sT%3Aa", "type": "date", "date": {} },
                "End": { "id": "eN%3Fd", "type": "date", "date": {} },
            },
        })
    }

    pub(crate) fn sprint_id(n: u32) -> PageId {
        format!("5e1f0a9c3b7d42868c1e9f0b{n:08x}")
            .try_into()
            .unwrap()
    }

    /// The page of the `n`th sprint, from the day `start` to the day `end`, if they're not empty.
    pub(crate) fn sprint_json(n: u32, start: &str, end: &str) -> Value {
        let date = |id: &str, day: &str| {
            let date = (!day.is_empty()).then(|| json!({ "start": day, "end": null }));
            json!({ "id": id, "type": "date", "date": date })
        };
        json!({
            "object": "page", "id": sprint_id(n).as_str(),
            "created_time": "2026-12-01T09:00:00.000Z", "last_edited_time": "2026-12-20T10:12:00.000Z",
            "parent": { "type": "data_source_id", "data_source_id": SPRINTS },
            "properties": {
                "Name": { "id": "title", "type": "title", "title": [{ "plain_text": format!("Sprint {n}") }] },
                "Start": date("sT%3Aa", start),
                "End": date("eN%3Fd", end),
            },
        })
    }

    fn days(page: &Value, setup: &NotionSprints) -> Option<(String, String)> {
        let days = parse_sprint(setup, page).unwrap().days?;
        Some((days.start.raw, days.end.raw))
    }

    fn pair(start: &str, end: &str) -> Option<(String, String)> {
        Some((start.into(), end.into()))
    }

    #[test]
    fn a_page_gives_the_name_and_the_days_of_its_sprint() {
        let json = sprint_json(42, "2026-12-14", "2026-12-24");
        let page = parse_sprint(&setup(), &json).unwrap();
        assert_eq!((&page.page_id, &*page.title), (&sprint_id(42), "Sprint 42"));
        assert_eq!(page.created_at.to_string(), "2026-12-01T09:00:00Z");
        assert_eq!(days(&json, &setup()), pair("2026-12-14", "2026-12-24"));
    }

    #[test]
    fn one_column_can_have_both_days() {
        let mut setup = setup();
        setup.end_column = None;
        let mut page = sprint_json(1, "2026-12-14", "");
        // Only a start: its end is unknown
        assert_eq!(days(&page, &setup), None);
        page["properties"]["Start"]["date"]["end"] = json!("2026-12-24");
        assert_eq!(days(&page, &setup), pair("2026-12-14", "2026-12-24"));
    }

    #[test]
    fn the_times_of_the_dates_are_ignored() {
        let page = sprint_json(
            1,
            "2026-12-14T09:00:00.000+01:00",
            "2026-12-24T00:30:00.000+01:00",
        );
        assert_eq!(days(&page, &setup()), pair("2026-12-14", "2026-12-24"));
    }

    #[test]
    fn missing_or_reversed_days_are_unknown() {
        for (start, end) in [
            ("", ""),
            ("2026-12-14", ""),
            ("", "2026-12-24"),
            ("2026-12-24", "2026-12-14"),
        ] {
            assert_eq!(days(&sprint_json(1, start, end), &setup()), None);
        }
        // A sprint of one day
        let page = sprint_json(1, "2026-12-14", "2026-12-14");
        assert_eq!(days(&page, &setup()), pair("2026-12-14", "2026-12-14"));
    }

    #[test]
    fn a_column_that_is_gone_or_not_a_date_anymore_is_missing() {
        let mut schema = schema_json();
        let missing = |schema: &Value| {
            let schema = parse_data_source(schema.clone()).unwrap();
            missing_columns(&setup(), &schema)
        };
        assert!(missing(&schema).is_empty());
        schema["properties"]["Start"] = json!({ "id": "sT%3Aa", "type": "number", "number": {} });
        schema["properties"].as_object_mut().unwrap().remove("End");
        assert_eq!(missing(&schema), ["Start", "End"]);
    }

    #[test]
    fn the_current_sprint_and_the_next_three_arrive() {
        let of = |days: &[(u32, &str, &str)], today: &str| -> Vec<String> {
            let pages: Vec<SprintPage> = days
                .iter()
                .map(|(n, start, end)| {
                    parse_sprint(&setup(), &sprint_json(*n, start, end)).unwrap()
                })
                .collect();
            let today = today.to_string().try_into().unwrap();
            let arriving = arriving(&pages, &today);
            arriving.iter().map(|(it, _)| it.title.clone()).collect()
        };
        let days = [
            (46, "2027-02-01", "2027-02-12"),
            (45, "2027-01-18", "2027-01-29"),
            (44, "2027-01-04", "2027-01-15"),
            (43, "2026-12-21", "2027-01-01"),
            (42, "2026-12-07", "2026-12-18"),
            (47, "2027-02-15", "2027-02-26"),
            (99, "", ""),
        ];
        let four = ["Sprint 43", "Sprint 44", "Sprint 45", "Sprint 46"];
        assert_eq!(of(&days, "2026-12-22"), four);
        // Both of its days are part of it.
        assert_eq!(of(&days, "2026-12-21"), four);
        assert_eq!(of(&days, "2027-01-01"), four);
        // Between two sprints
        assert_eq!(
            of(&days, "2027-01-02"),
            &["Sprint 44", "Sprint 45", "Sprint 46"]
        );
        assert!(of(&days, "2027-03-01").is_empty());
        // Two teams, for example
        let both = [
            (1, "2026-12-21", "2027-01-01"),
            (2, "2026-12-14", "2026-12-24"),
        ];
        assert_eq!(of(&both, "2026-12-22"), ["Sprint 2", "Sprint 1"]);
    }
}
