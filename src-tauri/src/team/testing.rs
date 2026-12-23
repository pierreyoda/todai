//! A team folder for tests: one file of each type, as todai writes them.

use serde_json::{Map, Value};

use super::files::{TeamFile, TeamPath};

pub const TAG: &str = "0194a0c0-0000-7000-8000-000000000002";
pub const SPRINT: &str = "0194a0c0-0000-7000-8000-000000000003";
pub const CHANTIER: &str = "0194a0c0-0000-7000-8000-000000000004";
pub const TICKET: &str = "0194a0c0-0000-7000-8000-000000000005";
pub const LINK: &str = "0194a0c0-0000-7000-8000-000000000006";
/// The Notion page of the chantier.
pub const PAGE: &str = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22";
/// The Notion page of a ticket.
pub const TICKET_PAGE: &str = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e33";
/// The Notion page of the sprint.
pub const SPRINT_PAGE: &str = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e44";
/// Another ID, of nothing.
pub const OTHER: &str = "0194a0c0-0000-7000-8000-000000000007";

pub const TICKET_PATH: &str = "tickets/2026-12/0194a0c0-0000-7000-8000-000000000005.json";

const TICKET_TEXT: &str = r#"{
  "id": "0194a0c0-0000-7000-8000-000000000005",
  "title": "Fix the export",
  "description": "Markdown *text*\n\n- [ ] with \"quotes\" and é",
  "day": "2027-01-05",
  "sprintId": "0194a0c0-0000-7000-8000-000000000003",
  "chantierId": "0194a0c0-0000-7000-8000-000000000004",
  "assignee": "octocat",
  "tagIds": [
    "0194a0c0-0000-7000-8000-000000000002"
  ],
  "links": [
    {
      "id": "0194a0c0-0000-7000-8000-000000000006",
      "url": "https://github.com/octocat/hello-world/pull/42",
      "createdAt": "2026-12-21T21:20:00Z"
    }
  ],
  "notionPageId": null,
  "estimate": {
    "unit": "points",
    "value": 3
  },
  "urgent": true,
  "position": "80",
  "startedAt": "2026-12-22T08:00:00Z",
  "completedAt": null,
  "createdAt": "2026-12-21T21:18:00Z",
  "createdBy": "octocat",
  "updatedAt": "2026-12-22T08:00:00Z",
  "updatedBy": "hubot",
  "deletedAt": null
}
"#;

/// The path and the content of each file, in the order `store::load` returns those of the database.
pub const FILES: [(&str, &str); 9] = [
    (
        "members/octocat.json",
        r#"{
  "login": "octocat",
  "githubId": 583231,
  "name": "The Octocat"
}
"#,
    ),
    (
        "tags/0194a0c0-0000-7000-8000-000000000002.json",
        r##"{
  "id": "0194a0c0-0000-7000-8000-000000000002",
  "name": "Backend",
  "color": "#FF00AA",
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
"##,
    ),
    (
        "sprints/0194a0c0-0000-7000-8000-000000000003.json",
        r#"{
  "id": "0194a0c0-0000-7000-8000-000000000003",
  "name": "Sprint 12",
  "goal": "Ship the export",
  "notionPageId": "0b7c1f7a2f0e4a579d6c3f1f0c5a9e44",
  "syncTickets": true,
  "startDay": "2027-01-04",
  "endDay": "2027-01-15",
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-21T21:18:00Z",
  "updatedBy": "octocat",
  "deletedAt": null
}
"#,
    ),
    (
        "chantiers/0194a0c0-0000-7000-8000-000000000004.json",
        r##"{
  "id": "0194a0c0-0000-7000-8000-000000000004",
  "name": "New export engine",
  "description": null,
  "notionPageId": "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22",
  "syncTickets": true,
  "fromSprint": false,
  "color": "#3B82F6",
  "completedAt": "2026-12-22T10:00:00Z",
  "createdAt": "2026-12-21T21:18:00Z",
  "updatedAt": "2026-12-22T10:00:00Z",
  "updatedBy": "octocat",
  "deletedAt": "2026-12-22T10:00:00Z"
}
"##,
    ),
    (TICKET_PATH, TICKET_TEXT),
    (
        "notion.json",
        r#"{
  "database": {
    "dataSourceId": "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e11",
    "title": "Chantiers",
    "statusColumn": {
      "id": "aB%3Fz",
      "name": "Status"
    },
    "typeColumn": {
      "id": "k%40Qp",
      "name": "Type"
    },
    "leadColumn": null,
    "dueColumn": {
      "id": "mN%7Cs",
      "name": "Due"
    },
    "ticketCountColumn": null,
    "finishedOptions": [
      {
        "id": "a93e",
        "name": "Abandoned"
      },
      {
        "id": "f0c1",
        "name": "Delivered"
      }
    ]
  },
  "tickets": {
    "dataSourceId": "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c11",
    "title": "Tickets",
    "chantierColumn": {
      "id": "rL%3Dt",
      "name": "Chantiers"
    },
    "statusColumn": {
      "id": "sT%40u",
      "name": "Status"
    },
    "peopleColumn": {
      "id": "pE7o",
      "name": "Assignee"
    },
    "weightColumn": null,
    "pullRequestColumn": {
      "id": "pR%40q",
      "name": "Pull Requests"
    },
    "finishedOptions": [
      {
        "id": "d0n3",
        "name": "Released"
      }
    ]
  },
  "sprints": {
    "dataSourceId": "3c5d8e21-7a4b-4c19-9e06-1f2a3b4c5d6e",
    "title": "Sprints",
    "startColumn": {
      "id": "sT%3Aa",
      "name": "Start"
    },
    "endColumn": {
      "id": "eN%3Fd",
      "name": "End"
    }
  },
  "createdAt": "2026-12-22T10:00:00Z",
  "updatedAt": "2026-12-22T10:00:00Z",
  "updatedBy": "octocat"
}
"#,
    ),
    (
        "recap.json",
        r#"{
  "people": [
    {
      "id": "0194a0c0-0000-7000-8000-000000000012",
      "name": "Ines Roche",
      "githubLogin": null
    },
    {
      "id": "0194a0c0-0000-7000-8000-000000000011",
      "name": "Mona Petit",
      "githubLogin": "octocat"
    }
  ],
  "createdAt": "2026-12-22T10:00:00Z",
  "updatedAt": "2026-12-22T10:00:00Z",
  "updatedBy": "octocat"
}
"#,
    ),
    (
        "team.json",
        r#"{
  "formatVersion": 1,
  "id": "0194a0c0-0000-7000-8000-000000000001",
  "name": "Product team",
  "createdAt": "2026-12-21T21:18:00Z"
}
"#,
    ),
    (
        "notes/octocat/2026-12.json",
        r#"{
  "author": "octocat",
  "month": "2026-12",
  "notes": {
    "2026-12-21": {
      "content": "Markdown text",
      "createdAt": "2026-12-21T21:18:00Z",
      "updatedAt": "2026-12-21T21:18:00Z"
    },
    "2026-12-22": {
      "content": "More",
      "createdAt": "2026-12-22T21:18:00Z",
      "updatedAt": "2026-12-22T21:18:00Z"
    }
  }
}
"#,
    ),
];

pub fn path(path: &str) -> TeamPath {
    path.parse().unwrap()
}

pub fn parse(at: &str, text: &str) -> TeamFile {
    TeamFile::parse(&path(at), text).unwrap()
}

/// The file at `at` in `FILES`, with these fields changed.
pub fn file_with(at: &str, changes: Value) -> TeamFile {
    let (_, text) = FILES.into_iter().find(|(path, _)| *path == at).unwrap();
    with(&parse(at, text), changes)
}

pub fn ticket_with(changes: Value) -> TeamFile {
    file_with(TICKET_PATH, changes)
}

/// `file` with these fields changed.
pub fn with(file: &TeamFile, changes: Value) -> TeamFile {
    let mut fields: Map<String, Value> = file.fields().unwrap();
    for (field, value) in changes.as_object().unwrap() {
        assert!(
            fields.insert(field.clone(), value.clone()).is_some(),
            "No field {field}"
        );
    }
    TeamFile::from_fields(&file.path(), fields).unwrap()
}
