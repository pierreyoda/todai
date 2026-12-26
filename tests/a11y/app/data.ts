import type { UUID } from "node:crypto";
import type { ProviderProblems } from "../../../src/lib/core/integrations/types";
import type {
  GhStatus,
  GitHubApiStatus,
  NotionApiStatus,
} from "../../../src/lib/domains/integrations/model/types";
import type {
  Note,
  TeamNote,
} from "../../../src/lib/domains/notes/model/types";
import type {
  TeamPeople,
  TicketPerson,
} from "../../../src/lib/domains/people/model/types";
import type {
  ChantierPage,
  DatabaseColumns,
  FoundDatabases,
  FoundSprint,
  NotionDatabaseSetup,
  NotionTickets,
  SprintSetupChoices,
} from "../../../src/lib/domains/planning/model/notionTypes";
import type { Tag } from "../../../src/lib/domains/tags/model/types";
import type {
  Member,
  PreviewedChange,
  SyncStatus,
  Team,
  TeamConflict,
  TeamRepository,
} from "../../../src/lib/domains/team/model/types";
import type {
  BulkEdit,
  SprintColumn,
} from "../../../src/lib/domains/tickets/bulkEdit/model/types";
import type {
  NotionColumns,
  NotionDoneRule,
} from "../../../src/lib/domains/tickets/links/model/types";
import type {
  ReadyTickets,
  SprintTeamChoices,
  SprintTeams,
  SyncObstacle,
  TicketSetupChoices,
  TicketStatuses,
  TicketSync,
} from "../../../src/lib/domains/tickets/sync/model/types";
import type { WorkspaceBackup } from "../../../src/lib/domains/workspaces/backups/model/types";
import type { Workspace } from "../../../src/lib/domains/workspaces/model/types";
import {
  at,
  CHECKS,
  dateColumns,
  idOf,
  issue,
  minutesAgo,
  notionDatabase,
  notionPage,
  PEOPLE,
  type PersonKey,
  PRIORITIES,
  pageIdOf,
  pull,
  refused,
  related,
  restart,
  STATUSES,
  type StoredChantier,
  type StoredSprint,
  type StoredTicket,
  synced,
  TODAY,
  ticket,
  ticketStatuses,
  web,
} from "./builders.ts";

/*
 * All made up: neither these people, nor their company, nor its projects exist.
 */

/** What the database of a workspace has. */
export type WorkspaceContent = {
  tags: Tag[];
  /** In the order of the workspace. */
  tickets: StoredTicket[];
  sprints: StoredSprint[];
  chantiers: StoredChantier[];
  notes: Note[];
  teamNotes: TeamNote[];
  team: Team | null;
  members: Member[];
  sync: SyncStatus;
  changes: PreviewedChange[];
  conflicts: TeamConflict[];
  notionDatabase: NotionDatabaseSetup | null;
  doneRules: NotionDoneRule[];
  statuses: TicketStatuses;
  bulkEdit: BulkEdit | null;
  sprintColumn: SprintColumn | null;
  /** Of the synced chantiers and sprints, by their ID. */
  ticketSyncs: Record<string, TicketSync>;
  /** The IDs of the tickets that Notion has in a sprint, or in a chantier, by its ID. */
  sprintOffers: Record<string, UUID[]>;
  matchingTickets: Record<string, UUID[]>;
  teamPeople: TeamPeople;
  ticketPeople: Omit<TicketPerson, "tickets">[];
};

/** What the providers answer. */
export type ProviderAnswers = {
  gh: GhStatus;
  github: GitHubApiStatus;
  notion: NotionApiStatus;
  databases: FoundDatabases;
  databaseColumns: DatabaseColumns;
  /** The pages of the database of the chantiers that todai doesn't have. */
  otherPages: ChantierPage[];
  sprintChoices: SprintSetupChoices;
  foundSprints: FoundSprint[];
  ticketChoices: TicketSetupChoices;
  teamChoices: SprintTeamChoices;
  ready: ReadyTickets;
  columns: NotionColumns;
  repository: TeamRepository;
  /** Why they can't be asked about the links, if so. */
  problems: ProviderProblems;
  /** Why the database of the tickets can't be used, if so. */
  obstacle: SyncObstacle | null;
};

export type AppData = {
  workspaces: Workspace[];
  backups: WorkspaceBackup[];
  /** By the ID of their workspace. */
  contents: Record<string, WorkspaceContent>;
  providers: ProviderAnswers;
};

const ME = "nora-lind";

export const TAG_IDS = {
  design: idOf("tag", 1),
  backend: idOf("tag", 2),
  docs: idOf("tag", 3),
  infra: idOf("tag", 4),
  research: idOf("tag", 5),
  meeting: idOf("tag", 6),
  someday: idOf("tag", 7),
};
export const SPRINT_IDS = {
  past: idOf("sprint", 23),
  current: idOf("sprint", 24),
  next: idOf("sprint", 25),
};
export const CHANTIER_IDS = {
  offline: idOf("chantier", 1),
  search: idOf("chantier", 2),
  onboarding: idOf("chantier", 3),
  settings: idOf("chantier", 4),
  audit: idOf("chantier", 5),
  exports: idOf("chantier", 6),
  billing: idOf("chantier", 7),
  release: idOf("chantier", 8),
  inbox: idOf("chantier", 9),
  retention: idOf("chantier", 10),
};
export const WORKSPACE_IDS = {
  harbor: idOf("workspace", 1),
  studio: idOf("workspace", 2),
};

const createTags = (): Tag[] =>
  (
    [
      ["design", "Design", "#C150C1"],
      ["backend", "Backend", "#3E63DD"],
      ["docs", "Docs", "#E8C60C"],
      ["infra", "Infrastructure", "#3A3F4B"],
      ["research", "Research", "#12A594"],
      ["meeting", "Meetings", "#F76B15"],
      ["someday", "Someday", "#8D8D86"],
    ] as const
  ).map(([key, name, color]) => ({
    id: TAG_IDS[key],
    name,
    color,
    createdAt: at("2026-09-14"),
    updatedAt: at("2026-09-14"),
    deletedAt: null,
  }));

const LONG_DESCRIPTION = `The queue keeps what was changed **offline**, then sends it once the network is back.

## To check

- [x] Changes made while a request is pending
- [x] Two changes of the same ticket
- [ ] A ticket deleted on the server meanwhile
- [ ] The banner after [three failures](https://docs.harbor.example/offline)

> Milo: let's keep the order of the changes, even for those that fail.

\`\`\`ts
const queue = createQueue({ retries: 3 });
\`\`\`
`;

const createTickets = (): StoredTicket[] => {
  const { design, backend, docs, infra, research, meeting, someday } = TAG_IDS;
  const { past, current, next } = SPRINT_IDS;
  const chantiers = CHANTIER_IDS;
  const minutes = (value: number) => ({
    estimate: { unit: "minutes", value } as const,
  });
  const points = (value: number) => ({
    estimate: { unit: "points", value } as const,
  });
  const inOffline = { chantierId: chantiers.offline };

  return [
    // Today
    ticket("Review the retry policy of the offline queue", {
      day: TODAY,
      urgent: true,
      tagIds: [backend],
      assignee: ME,
      description: LONG_DESCRIPTION,
      ...inOffline,
      ...minutes(90),
      links: [
        pull("lighthouse", 482, "Keep the changes made offline", {
          checks: CHECKS.failed,
          reviewDecision: "review_required",
          closes: [
            related(issue("lighthouse", 455, ""), "Changes are lost", "open"),
          ],
        }),
      ],
    }),
    ticket("Prepare the demo for the harbor masters", {
      day: TODAY,
      startedAt: at(TODAY, "08:40"),
      tagIds: [meeting, design],
      assignee: ME,
      description:
        "- [x] Slides\n- [x] Sample data\n- [ ] Rehearse with Ines\n- [ ] Book the *big* room",
      ...minutes(45),
      links: [
        notionPage("Demo script", {
          icon: "🎬",
          status: { name: "In progress", color: "blue", group: "in_progress" },
          assignees: ["Nora Lind", "Ines Calder"],
          due: "2026-12-17",
          tags: [
            { name: "Demo", color: "pink" },
            { name: "Customers", color: "green" },
          ],
          database: { dataSourceId: "ds-docs", title: "Documents" },
          columns: [
            {
              propertyId: "doc-status",
              name: "Stage",
              value: {
                kind: "status",
                option: { id: "d-draft", name: "In progress", color: "blue" },
              },
            },
          ],
        }),
      ],
    }),
    ticket("Pick the colors of the new charts", {
      day: TODAY,
      tagIds: [design],
      assignee: "ines-calder",
      sprintId: current,
      ...points(3),
      links: [
        pull("beacon", 96, "New palette for the charts", {
          checks: CHECKS.passed,
          reviewDecision: "approved",
          author: "ines-calder",
          headRef: "chart-palette",
        }),
      ],
    }),
    ticket("Fix the date picker that closes too early", {
      day: TODAY,
      tagIds: [backend],
      links: [
        pull("lighthouse", 479, "Keep the date picker open", {
          state: "merged",
          checks: CHECKS.passed,
          author: "tobias-renn",
          headRef: "date-picker",
        }),
      ],
    }),
    ticket("Answer the questions about the audit log", {
      day: TODAY,
      tagIds: [docs],
      chantierId: chantiers.audit,
      ...minutes(30),
      links: [
        issue("beacon", 71, "How long are the logs kept?", {
          state: "closed",
          stateReason: "completed",
          comments: 9,
          labels: [{ name: "question", color: "#d876e3" }],
        }),
        web("https://docs.harbor.example/audit-log"),
      ],
    }),
    ticket(
      "Write down why the synchronization has to compare the versions of both sides before it merges them, with an example for each kind of conflict",
      { day: TODAY, tagIds: [docs, research], chantierId: chantiers.settings },
    ),
    ticket("Call with the design team", {
      day: TODAY,
      completed: true,
      completedAt: at(TODAY, "09:35"),
      tagIds: [meeting],
      ...minutes(30),
    }),
    ticket("Merge the translations", {
      day: TODAY,
      completed: true,
      completedAt: at(TODAY, "09:10"),
      startedAt: at(TODAY, "08:50"),
      tagIds: [docs],
      assignee: ME,
      links: [
        pull("lighthouse", 471, "Danish and Portuguese", { state: "merged" }),
      ],
    }),

    // Left unfinished, the days before
    ticket("Reply to the feedback on the release notes", {
      day: "2026-12-15",
      tagIds: [docs],
      ...minutes(20),
    }),
    ticket("Measure how long the first launch takes", {
      day: "2026-12-15",
      tagIds: [research, infra],
      startedAt: at("2026-12-15", "15:00"),
      links: [
        issue("lighthouse", 440, "The first launch is slow", {
          labels: [{ name: "performance", color: "#fbca04" }],
        }),
      ],
    }),
    ticket("Order a new badge", { day: "2026-12-14" }),
    ticket("Update the diagram of the services", {
      day: "2026-12-11",
      tagIds: [infra],
      assignee: "milo-arden",
    }),
    ticket("Set up the new test phone", {
      day: "2026-12-15",
      completed: true,
      tagIds: [infra],
    }),
    ticket("Plan the sprint", {
      day: "2026-12-14",
      completed: true,
      tagIds: [meeting],
      ...minutes(60),
    }),
    ticket("Retrospective", {
      day: "2026-12-11",
      completed: true,
      tagIds: [meeting],
      ...minutes(60),
    }),
    ticket("Clean up the old branches", {
      day: "2026-12-10",
      completed: true,
      tagIds: [infra],
    }),
    ticket("Compare three libraries for the charts", {
      day: "2026-12-08",
      completed: true,
      tagIds: [research, design],
      ...points(5),
      links: [web("https://charts.example.org/compare")],
    }),
    ticket("Interview two new users", {
      day: "2026-12-03",
      completed: true,
      tagIds: [research, meeting],
      ...minutes(120),
    }),
    ticket("Document the keyboard shortcuts", {
      day: "2026-11-27",
      completed: true,
      tagIds: [docs],
    }),
    ticket("Try the new build machine", {
      day: "2026-11-24",
      completed: true,
      tagIds: [infra],
    }),
    ticket("Sketch the empty screens", {
      day: "2026-11-12",
      completed: true,
      tagIds: [design],
      ...points(2),
    }),
    // The next days
    ticket("Send the invitations for the workshop", {
      day: "2026-12-17",
      tagIds: [meeting],
      ...minutes(15),
    }),
    ticket("Check the accessibility of the menus", {
      day: "2026-12-18",
      tagIds: [design],
      assignee: ME,
      sprintId: current,
    }),
    ticket("Back up the staging database", {
      day: "2026-12-21",
      tagIds: [infra],
    }),

    // The backlog
    ticket("Sort the photos of the workshop", { tagIds: [someday] }),
    ticket("Explain how the team shares its notes", {
      tagIds: [docs],
      description: "For the newcomers: a page, with *two* images at most.",
    }),
    ticket("Make the search forgive typos", {
      tagIds: [backend, research],
      urgent: true,
      links: [
        issue("lighthouse", 398, "Search: no results for “calender”", {
          state: "closed",
          stateReason: "not_planned",
        }),
        pull("lighthouse", 402, "Fuzzy search", {
          state: "closed",
          author: undefined,
        }),
      ],
    }),
    ticket("Index the descriptions too", { tagIds: [backend], ...points(3) }),
    ticket("Highlight what was searched", {
      tagIds: [design],
      links: [
        issue("lighthouse", 455, "Highlight the words that were found", {
          closedBy: [
            related(pull("lighthouse", 490, ""), "Mark the words", "open"),
          ],
        }),
      ],
    }),
    ticket("Try the app with a screen reader", {
      tagIds: [research],
      assignee: "yuki-halloran",
      links: [
        refused(pull("private-tools", 12, ""), "no_access"),
        refused(issue("partner-app", 7, ""), "sso_required"),
        notionDatabase("Research library", "📚"),
      ],
    }),
    ticket("Write a guide for the plugins", {
      tagIds: [docs, someday],
      links: [
        pull("beacon", 88, "Guide for the plugins", {
          isDraft: true,
          headRef: "plugin-guide",
        }),
        notionPage("Outline of the guide", {
          inTrash: true,
          status: { name: "Abandoned", color: "red" },
        }),
      ],
    }),
    ticket("Rename the internal packages", { ...minutes(180) }),
    ticket("Look into the memory use of the calendar", {
      tagIds: [backend],
      startedAt: at("2026-12-09", "11:00"),
      chantierId: chantiers.settings,
    }),

    // The sprint that ended
    synced("Store the changes in a queue", "released", {
      sprintId: past,
      who: ["milo"],
      points: 5,
      ...inOffline,
    }),
    synced("Tell when the app is offline", "released", {
      sprintId: past,
      who: ["nora", "ines"],
      points: 3,
      ...inOffline,
    }),
    synced("Export the invoices as PDF", "released", {
      sprintId: past,
      who: ["tobias"],
      points: 8,
      chantierId: chantiers.billing,
    }),
    synced("Keep the size of the window", "dropped", {
      sprintId: past,
      who: ["yuki"],
      points: 1,
    }),
    synced("Test the queue on slow networks", "doing", {
      sprintId: past,
      who: ["nora"],
      points: 3,
      ...inOffline,
    }),
    synced("Remove the former importer", "toDo", {
      sprintId: past,
      who: ["nora"],
      points: 2,
      day: "2026-12-10",
    }),
    synced("Ship the new icons", "review", {
      sprintId: past,
      who: ["ines"],
      points: 2,
    }),
    ticket("Thank the beta testers", { sprintId: past, tagIds: [meeting] }),

    // The current one
    synced("Warn about the changes of others", "dropped", {
      sprintId: current,
      who: ["milo"],
      points: 3,
      ...inOffline,
    }),
    synced("Lock the pages being edited", "dropped", {
      sprintId: current,
      who: ["nora"],
      points: 5,
      ...inOffline,
    }),
    synced("Merge the changes of both sides", "doing", {
      sprintId: current,
      who: ["nora", "milo"],
      points: 8,
      urgent: true,
      tagIds: [backend],
      ...inOffline,
      links: [
        pull("lighthouse", 485, "Merge the changes of both sides", {
          checks: CHECKS.running,
          author: "nora-lind",
          headRef: "merge-sides",
        }),
      ],
    }),
    synced("Show the conflicts in a window", "review", {
      sprintId: current,
      who: ["ines"],
      points: 5,
      tagIds: [design],
      ...inOffline,
      links: [
        pull("lighthouse", 484, "Window of the conflicts", {
          checks: CHECKS.passed,
          reviewDecision: "changes_requested",
          author: "ines-calder",
          headRef: "conflicts-window",
        }),
      ],
    }),
    synced("Retry with a longer delay each time", "ready", {
      sprintId: current,
      who: ["milo"],
      points: 3,
      ...inOffline,
      links: [
        pull("lighthouse", 480, "Back off between two tries", {
          state: "merged",
          checks: CHECKS.passed,
        }),
      ],
    }),
    synced("Tell how many changes wait", "released", {
      sprintId: current,
      who: ["nora"],
      points: 2,
      ...inOffline,
    }),
    synced("Document the offline mode", "toDo", {
      sprintId: current,
      who: ["tobias"],
      points: 2,
      ...inOffline,
    }),
    synced("Show the invoices of the year", "doing", {
      sprintId: current,
      who: ["tobias", "yuki"],
      points: 5,
      chantierId: chantiers.billing,
    }),
    synced("Round the totals the same way everywhere", "ready", {
      sprintId: current,
      who: ["yuki"],
      points: 1,
      chantierId: chantiers.billing,
    }),
    synced("Draft the notes of the release", "toDo", {
      sprintId: current,
      who: ["milo"],
      chantierId: chantiers.release,
    }),
    synced("Check the notes with the support team", "toDo", {
      sprintId: current,
      points: 1,
      chantierId: chantiers.release,
    }),
    synced("Sort the messages by customer", "released", {
      sprintId: current,
      who: ["ines"],
      points: 3,
      chantierId: chantiers.inbox,
    }),
    synced("Delete what's older than a year", "toDo", {
      sprintId: current,
      who: ["piet"],
      points: 5,
      chantierId: chantiers.retention,
    }),
    synced("Move the settings to their own page", "review", {
      sprintId: current,
      who: ["nora"],
      points: 3,
      day: TODAY,
      tagIds: [design],
    }),

    // The next one
    ticket("Agree on the goal with Milo", {
      sprintId: next,
      tagIds: [meeting],
    }),
    ticket("List what blocks the public launch", {
      sprintId: next,
      tagIds: [research],
      ...points(2),
    }),

    // Of the chantiers, without a sprint
    synced("Send the attachments too", "toDo", {
      points: 8,
      who: ["milo"],
      ...inOffline,
    }),
    synced("Work offline on several computers", "toDo", { ...inOffline }),
    ticket("Build the index in the background", {
      chantierId: chantiers.search,
      tagIds: [backend],
      startedAt: at("2026-12-14", "10:00"),
      ...points(5),
    }),
    ticket("Search in the notes", {
      chantierId: chantiers.search,
      completed: true,
      ...points(3),
    }),
    ticket("Group the settings by theme", {
      chantierId: chantiers.settings,
      tagIds: [design],
    }),
    ticket("Remove the settings that nobody uses", {
      chantierId: chantiers.settings,
      completed: true,
    }),
    ticket("Keep the logs for two years", {
      chantierId: chantiers.audit,
      completed: true,
    }),
    ticket("Export the log of a single day", { chantierId: chantiers.audit }),
    ticket("Compare the formats of the former exports", {
      chantierId: chantiers.exports,
    }),
  ];
};

const createSprints = (): StoredSprint[] => {
  const notion = (number: number) => ({
    url: `https://www.notion.so/${pageIdOf(0x100 + number)}`,
    isAvailable: true,
  });
  return [
    {
      id: SPRINT_IDS.past,
      name: "Sprint 23",
      goal: "A first version of the offline mode",
      startDay: "2026-11-30",
      endDay: "2026-12-11",
      syncTickets: true,
      notion: notion(23),
    },
    {
      id: SPRINT_IDS.current,
      name: "Sprint 24",
      goal: "Nobody loses a change anymore, even without a network",
      startDay: "2026-12-14",
      endDay: "2026-12-25",
      syncTickets: true,
      notion: notion(24),
    },
    {
      id: SPRINT_IDS.next,
      name: "Sprint 25",
      goal: null,
      startDay: "2026-12-28",
      endDay: "2027-01-08",
      syncTickets: false,
      notion: notion(25),
    },
  ];
};

/** The statuses of the chantiers in Notion. */
const STAGES = {
  planned: { id: "ch-planned", name: "Planned", color: "gray" },
  doing: { id: "ch-doing", name: "In progress", color: "blue" },
  review: { id: "ch-review", name: "In review", color: "purple" },
  delivered: { id: "ch-delivered", name: "Delivered", color: "green" },
} as const;

const chantierPage = (
  number: number,
  title: string,
  stage: keyof typeof STAGES | null,
  values: Partial<Omit<ChantierPage, "leads" | "types">> & {
    type?: string;
    leads?: PersonKey[];
  } = {},
): ChantierPage => {
  const { type, leads = [], ...rest } = values;
  return {
    pageId: pageIdOf(0x200 + number),
    title,
    status: stage && STAGES[stage],
    types: type
      ? [{ id: `ty-${type.toLowerCase()}`, name: type, color: "default" }]
      : [],
    leads: leads.map((key) => PEOPLE[key]),
    dueDay: null,
    ticketCount: null,
    createdAt: at("2026-10-05"),
    lastEditedAt: at("2026-12-14"),
    ...rest,
  };
};

const createChantiers = (): StoredChantier[] => {
  const chantier = (
    key: keyof typeof CHANTIER_IDS,
    name: string,
    color: string,
    page: ChantierPage | null,
    values: Partial<StoredChantier> = {},
  ): StoredChantier => ({
    id: CHANTIER_IDS[key],
    name,
    description: null,
    color,
    completedAt: null,
    notion: page && {
      pageId: page.pageId,
      url: `https://www.notion.so/${page.pageId}`,
      page,
      isAvailable: true,
    },
    fromSprint: false,
    isDismissed: false,
    ...values,
  });
  const added = { fromSprint: true };
  return [
    chantier(
      "offline",
      "Offline mode",
      "#3E9BE9",
      chantierPage(1, "Offline mode", "doing", {
        type: "Product",
        leads: ["nora"],
        dueDay: "2027-01-29",
        ticketCount: 11,
      }),
      {
        description:
          "Everything works **without a network**, then goes to the server.\n\n- What was changed first is sent first\n- See the [decisions](https://docs.harbor.example/offline)",
      },
    ),
    chantier(
      "search",
      "Faster search",
      "#F5A524",
      chantierPage(2, "Faster search", "doing", {
        type: "Tech",
        leads: ["milo"],
        dueDay: "2026-12-10",
        ticketCount: 6,
      }),
    ),
    chantier(
      "onboarding",
      "New onboarding",
      "#46A758",
      chantierPage(3, "New onboarding", "planned", {
        type: "Product",
        leads: ["ines", "yuki"],
        dueDay: "2027-03-15",
      }),
    ),
    chantier("settings", "Tidy the settings", "#C150C1", null, {
      description: "Only for me: *one* page a week.",
    }),
    chantier(
      "audit",
      "Audit log",
      "#5B7083",
      chantierPage(5, "Audit log", "delivered", {
        type: "Tech",
        leads: ["tobias"],
        dueDay: "2026-11-27",
        ticketCount: 14,
      }),
      { completedAt: at("2026-12-04", "14:10") },
    ),
    {
      ...chantier(
        "exports",
        "Former exports",
        "#A0522D",
        chantierPage(6, "Former exports", null),
      ),
      notion: {
        pageId: pageIdOf(0x206),
        url: `https://www.notion.so/${pageIdOf(0x206)}`,
        page: null,
        isAvailable: false,
      },
    },
    chantier(
      "billing",
      "Billing screens",
      "#12A594",
      chantierPage(7, "Billing screens", "doing", {
        type: "Product",
        leads: ["tobias"],
        dueDay: "2027-02-12",
      }),
      added,
    ),
    chantier(
      "release",
      "Release notes",
      "#8E4EC6",
      chantierPage(8, "Release notes", "review", {
        type: "Client",
        leads: ["nora"],
      }),
      added,
    ),
    chantier(
      "inbox",
      "Support inbox",
      "#E5484D",
      chantierPage(9, "Support inbox", "delivered", {
        type: "Client",
        leads: ["ines"],
      }),
      { ...added, completedAt: at("2026-12-15", "11:00") },
    ),
    chantier(
      "retention",
      "Data retention",
      "#8D8D86",
      chantierPage(10, "Data retention", "planned", {
        type: "Tech",
        leads: ["piet"],
      }),
      { ...added, isDismissed: true },
    ),
  ];
};

const NOTION_TICKETS: NotionTickets = {
  dataSourceId: "ds-tickets",
  title: "Tickets",
  chantierColumn: { id: "chantier", name: "Chantier" },
  statusColumn: { id: "status", name: "Status" },
  peopleColumn: { id: "people", name: "Assignee" },
  weightColumn: { id: "points", name: "Points" },
  pullRequestColumn: { id: "pulls", name: "Pull requests" },
  finishedOptions: [STATUSES.released, STATUSES.dropped],
};

const NEW_PAGES: ChantierPage[] = [
  chantierPage(20, "Mobile companion", "planned", {
    type: "Product",
    leads: ["nora"],
    dueDay: "2027-04-30",
  }),
  chantierPage(21, "Single sign-on", "doing", {
    type: "Client",
    leads: ["milo"],
    dueDay: "2027-02-05",
    ticketCount: 9,
  }),
];

const createNotionDatabase = (): NotionDatabaseSetup => ({
  database: {
    dataSourceId: "ds-chantiers",
    title: "Chantiers",
    statusColumn: { id: "ch-status", name: "Status" },
    typeColumn: { id: "ch-type", name: "Type" },
    leadColumn: { id: "ch-lead", name: "Lead" },
    dueColumn: { id: "ch-due", name: "Due date" },
    ticketCountColumn: { id: "ch-count", name: "Tickets in Notion" },
    finishedOptions: [STAGES.delivered],
  },
  filters: {
    statusIds: [STAGES.planned.id, STAGES.doing.id],
    typeId: null,
    leadId: null,
  },
  suggests: true,
  lastCheck: {
    checkedAt: minutesAgo(8),
    statuses: Object.values(STAGES),
    columns: [
      { id: "ch-status", name: "Status" },
      { id: "ch-type", name: "Type" },
      { id: "ch-lead", name: "Lead" },
      { id: "ch-due", name: "Due date" },
      { id: "ch-count", name: "Tickets in Notion" },
    ],
  },
  suggestions: NEW_PAGES,
  tickets: NOTION_TICKETS,
  sprints: {
    database: {
      dataSourceId: "ds-sprints",
      title: "Sprints",
      startColumn: { id: "sp-dates", name: "Dates" },
      endColumn: null,
    },
    lastCheck: { checkedAt: minutesAgo(8), hasColumns: true },
  },
});

const createNotes = (): Note[] => {
  const note = (
    day: string,
    content: string,
    shared = false,
    time = "17:45",
  ): Note => ({
    day,
    content,
    shared,
    createdAt: at(day),
    updatedAt: at(day, time),
  });
  return [
    note(
      TODAY,
      `# Offline mode

The merge works for the **titles** and the *days*. What's left:

- [x] Compare the versions
- [ ] Ask Milo about the \`position\` of the tickets
- [ ] Show the conflicts

## Demo of tomorrow

1. Cut the network
2. Change three tickets
3. Bring it back

> Keep it under ten minutes.

| Part | Who |
| --- | --- |
| Slides | Nora |
| Questions | Ines |

See the [script](https://docs.harbor.example/demo).`,
      true,
      "09:52",
    ),
    note(
      "2026-12-15",
      "Slow day: the first launch takes **4 seconds** on the old laptop.\n\n- [ ] Measure it again without the index",
    ),
    note(
      "2026-12-11",
      "## Retrospective\n\n- Fewer meetings on Mondays\n- The previews help a lot",
      true,
    ),
    note("2026-12-08", "Charts: the second library is the *lightest*."),
    note(
      "2026-11-27",
      "Shortcuts are documented. Next: a printable version of the sheet.",
    ),
    note("2026-11-12", "Sketches of the empty screens are in the drawer."),
  ];
};

const createTeamNotes = (): TeamNote[] => {
  const note = (author: string, day: string, content: string): TeamNote => ({
    author,
    day,
    content,
    createdAt: at(day),
    updatedAt: at(day, "18:05"),
  });
  return [
    note(
      "ines-calder",
      TODAY,
      "The window of the conflicts is ready for a **review**.\n\n- [x] Keyboard\n- [ ] Long titles",
    ),
    note(
      "milo-arden",
      TODAY,
      "Back-off merged. I look at the attachments next.",
    ),
    note(
      "milo-arden",
      "2026-12-14",
      "Numbers of the week:\n\n| Day | Errors |\n| --- | --- |\n| Mon | 12 |\n| Tue | 3 |",
    ),
    note("tobias-renn", "2026-12-08", "Invoices: the PDF is *almost* there."),
  ];
};

const createMembers = (): Member[] => [
  { login: ME, githubId: 9_000_001, name: "Nora Lind" },
  { login: "milo-arden", githubId: 9_000_002, name: "Milo Arden" },
  { login: "ines-calder", githubId: 9_000_003, name: "Ines Calder" },
  { login: "tobias-renn", githubId: 9_000_004, name: "Tobias Renn" },
  { login: "yuki-halloran", githubId: 9_000_005, name: null },
];

const createChanges = (): PreviewedChange[] => [
  {
    path: "tickets/1.json",
    kind: "ticket",
    name: "Review the retry policy of the offline queue",
    change: { kind: "edited", fields: ["title", "tags"] },
    state: "toPush",
  },
  {
    path: "tickets/2.json",
    kind: "ticket",
    name: "Prepare the demo for the harbor masters",
    change: { kind: "added" },
    state: "toPush",
  },
  {
    path: "tickets/3.json",
    kind: "ticket",
    name: "Print the badges",
    change: { kind: "deleted" },
    state: "toPush",
  },
  {
    path: "tags/5.json",
    kind: "tag",
    name: "Research",
    change: { kind: "added" },
    state: "toPush",
  },
  {
    path: "notes/nora-lind/2026-12.json",
    kind: "notes",
    name: `${ME} 2026-12`,
    change: { kind: "edited", fields: ["2026-12-11", TODAY] },
    state: "toPush",
  },
  {
    path: "recap.json",
    kind: "selection",
    name: "People in Team",
    change: { kind: "edited", fields: [] },
    state: "toPush",
  },
  {
    path: "sprints/24.json",
    kind: "sprint",
    name: "Sprint 24",
    change: { kind: "edited", fields: ["goal"] },
    state: "inReview",
  },
  {
    path: "chantiers/4.json",
    kind: "chantier",
    name: "Tidy the settings",
    change: { kind: "added" },
    state: "inReview",
  },
  {
    path: "tickets/9.json",
    kind: "ticket",
    name: "Order a new badge",
    change: { kind: "added" },
    state: "undone",
  },
];

const createConflicts = (): TeamConflict[] => [
  {
    path: "tickets/1.json",
    kind: "ticket",
    name: "Review the retry policy of the offline queue",
    field: "title",
    base: "Review the retries",
    local: "Review the retry policy of the offline queue",
    team: "Review how the queue retries",
    teamAuthor: "milo-arden",
  },
  {
    path: "tickets/7.json",
    kind: "ticket",
    name: "Pick the colors of the new charts",
    field: "day",
    base: "2026-12-15",
    local: TODAY,
    team: null,
    teamAuthor: "ines-calder",
  },
  {
    path: "tickets/12.json",
    kind: "ticket",
    name: "Update the diagram of the services",
    field: "deletedAt",
    base: null,
    local: null,
    team: "2026-12-15T10:00:00Z",
    teamAuthor: null,
  },
];

const createTicketSyncs = (): Record<string, TicketSync> => {
  const sync = (values: Partial<TicketSync> = {}): TicketSync => ({
    isOn: true,
    checkedAt: minutesAgo(4),
    deleted: 0,
    unavailable: 0,
    continued: 0,
    isOver: false,
    teams: null,
    elsewhere: [],
    ...values,
  });
  const teams: SprintTeams = {
    column: { id: "team", name: "Team" },
    picked: [
      { id: "tm-core", name: "Core" },
      { id: "tm-apps", name: "Apps" },
    ],
    withoutTeam: true,
  };
  return {
    [SPRINT_IDS.past]: sync({
      isOver: true,
      continued: 2,
      checkedAt: at("2026-12-12"),
      teams,
    }),
    [SPRINT_IDS.current]: sync({ deleted: 2, unavailable: 1, teams }),
    [CHANTIER_IDS.offline]: sync({
      deleted: 1,
      elsewhere: [
        {
          chantierId: CHANTIER_IDS.search,
          name: "Faster search",
          count: 2,
        },
      ],
    }),
  };
};

const createHarbor = (): WorkspaceContent => {
  const tickets = createTickets();
  const idsOf = (...titles: string[]): UUID[] =>
    titles.map((title) => {
      const found = tickets.find((it) => it.title === title);
      if (!found) throw new Error(`No ticket “${title}”`);
      return found.id;
    });
  return {
    tags: createTags(),
    tickets,
    sprints: createSprints(),
    chantiers: createChantiers(),
    notes: createNotes(),
    teamNotes: createTeamNotes(),
    team: {
      name: "Harbor crew",
      location: {
        kind: "github",
        owner: "harbor-labs",
        name: "planning",
        branch: "main",
        folder: "teams/crew",
      },
      login: ME,
      creationUrl: null,
    },
    members: createMembers(),
    sync: {
      toPush: 6,
      inReview: 2,
      conflicts: 3,
      incorrect: [
        {
          path: "teams/crew/tickets/draft.json",
          cause: "its title is missing",
        },
      ],
      proposal: {
        state: "open",
        url: "https://github.com/harbor-labs/planning/pull/31",
        isOutdated: true,
      },
      lastPulledAt: minutesAgo(50),
    },
    changes: createChanges(),
    conflicts: createConflicts(),
    notionDatabase: createNotionDatabase(),
    doneRules: [
      {
        dataSourceId: "ds-chantiers",
        databaseTitle: "Chantiers",
        propertyId: "ch-status",
        propertyName: "Status",
        propertyKind: "status",
        doneOptions: [STAGES.delivered],
        ofChantiers: true,
      },
      {
        dataSourceId: "ds-docs",
        databaseTitle: "Documents",
        propertyId: "doc-status",
        propertyName: "Stage",
        propertyKind: "status",
        doneOptions: [
          { id: "d-published", name: "Published" },
          { id: "d-archived", name: "Archived" },
        ],
        updatedAt: at("2026-11-20"),
      },
    ],
    statuses: {
      statuses: ticketStatuses(),
      isArranged: true,
      dateColumns: dateColumns(),
    },
    bulkEdit: {
      column: { id: "status", name: "Status" },
      options: [
        STATUSES.toDo,
        STATUSES.doing,
        STATUSES.review,
        STATUSES.released,
      ],
    },
    sprintColumn: { isSingle: false },
    ticketSyncs: createTicketSyncs(),
    sprintOffers: {
      [SPRINT_IDS.current]: idsOf(
        "Test the queue on slow networks",
        "Send the attachments too",
        "Work offline on several computers",
      ),
    },
    matchingTickets: {
      [CHANTIER_IDS.search]: idsOf(
        "Make the search forgive typos",
        "Index the descriptions too",
        "Highlight what was searched",
      ),
    },
    teamPeople: {
      people: [
        { ...PEOPLE.nora, isMe: true, githubLogin: ME },
        { ...PEOPLE.milo, isMe: false, githubLogin: "milo-arden" },
        { ...PEOPLE.ines, isMe: false, githubLogin: "ines-calder" },
        { ...PEOPLE.yuki, isMe: false, githubLogin: null },
      ],
      suggestions: [{ personId: PEOPLE.yuki.id, login: "yuki-halloran" }],
      missingMembers: [
        {
          login: "tobias-renn",
          personId: PEOPLE.tobias.id,
          name: PEOPLE.tobias.name,
        },
      ],
    },
    ticketPeople: Object.values(PEOPLE).map((person) => ({
      ...person,
      isMe: person === PEOPLE.nora,
    })),
  };
};

export const emptyContent = (): WorkspaceContent => ({
  tags: [],
  tickets: [],
  sprints: [],
  chantiers: [],
  notes: [],
  teamNotes: [],
  team: null,
  members: [],
  sync: {
    toPush: 0,
    inReview: 0,
    conflicts: 0,
    incorrect: [],
    proposal: null,
    lastPulledAt: null,
  },
  changes: [],
  conflicts: [],
  notionDatabase: null,
  doneRules: [],
  statuses: { statuses: [], isArranged: false, dateColumns: [] },
  bulkEdit: null,
  sprintColumn: null,
  ticketSyncs: {},
  sprintOffers: {},
  matchingTickets: {},
  teamPeople: { people: [], suggestions: [], missingMembers: [] },
  ticketPeople: [],
});

const createWorkspaces = (): Workspace[] => [
  {
    id: WORKSPACE_IDS.harbor,
    name: "Harbor",
    path: "/Users/nora/Documents/todai/harbor.sqlite3",
    isActive: true,
    available: true,
    previousSchema: false,
    createdAt: at("2026-09-14"),
    lastOpenedAt: minutesAgo(30),
    lastBackupAt: at(TODAY, "08:01"),
    autoBackup: true,
    autoBackupKeep: 7,
    githubLogin: ME,
    notion: {
      userId: PEOPLE.nora.id,
      name: PEOPLE.nora.name,
      email: "nora@harbor.example",
      workspaceName: "Harbor Labs",
    },
    linksAutoRefresh: true,
    linksSuggestDone: true,
    linksPasteToCreate: true,
  },
  {
    id: WORKSPACE_IDS.studio,
    name: "Pottery studio",
    path: "/Users/nora/Documents/todai/pottery-studio.sqlite3",
    isActive: false,
    available: true,
    previousSchema: false,
    createdAt: at("2026-10-02"),
    lastOpenedAt: at("2026-12-12", "19:30"),
    lastBackupAt: null,
    githubLogin: null,
    autoBackup: false,
    autoBackupKeep: 5,
    linksAutoRefresh: false,
    linksSuggestDone: false,
    linksPasteToCreate: false,
  },
];

const createBackups = (): WorkspaceBackup[] => {
  const backup = (
    number: number,
    kind: WorkspaceBackup["kind"],
    createdAt: Date,
    values: Partial<WorkspaceBackup> = {},
  ): WorkspaceBackup => ({
    id: idOf("backup", number),
    workspaceId: WORKSPACE_IDS.harbor,
    path: `/Users/nora/Library/Application Support/todai/backups/harbor-${number}.sqlite3`,
    kind,
    available: true,
    previousSchema: false,
    size: 1_480_000 + number * 23_500,
    createdAt,
    ...values,
  });
  return [
    backup(8, "automatic", at(TODAY, "08:01")),
    backup(7, "pre_pull", at("2026-12-15", "17:20")),
    backup(6, "manual", at("2026-12-15", "09:12")),
    backup(5, "automatic", at("2026-12-14", "08:03")),
    backup(4, "pre_restore", at("2026-12-10", "14:44")),
    backup(3, "pre_discard", at("2026-12-04", "11:30")),
    backup(2, "manual", at("2026-11-20", "18:00"), {
      available: false,
      size: null,
    }),
    backup(1, "pre_migration", at("2026-10-01", "09:00"), {
      previousSchema: true,
    }),
  ];
};

const createProviders = (): ProviderAnswers => {
  const { id: personId, ...account } = PEOPLE.nora;
  const ticketStatus = {
    id: "status",
    name: "Status",
    options: Object.values(STATUSES),
    suggestedFinished: [STATUSES.released.id, STATUSES.dropped.id],
  };
  const noDepartures = { deleted: 0, kept: 0 };
  return {
    gh: {
      path: "/opt/homebrew/bin/gh",
      accounts: [
        { login: ME, active: true, signedIn: true },
        { login: "nora-pottery", active: false, signedIn: true },
        { login: "nora-former", active: false, signedIn: false },
      ],
    },
    github: {
      rateLimit: {
        limit: 5000,
        remaining: 4873,
        resetAt: new Date("2026-12-16T10:41:00Z"),
      },
    },
    notion: {
      account: {
        userId: personId,
        ...account,
        email: "nora@harbor.example",
        workspaceName: "Harbor Labs",
      },
    },
    databases: {
      databases: [
        { dataSourceId: "ds-chantiers", title: "Chantiers" },
        { dataSourceId: "ds-former", title: "Chantiers 2025" },
        { dataSourceId: "ds-ideas", title: "Ideas" },
      ],
      isComplete: true,
    },
    databaseColumns: {
      title: "Chantiers",
      status: [
        {
          id: "ch-status",
          name: "Status",
          options: Object.values(STAGES),
          suggestedFinished: [STAGES.delivered.id],
        },
      ],
      type: [{ id: "ch-type", name: "Type" }],
      lead: [
        { id: "ch-lead", name: "Lead" },
        { id: "ch-sponsor", name: "Sponsor" },
      ],
      due: [{ id: "ch-due", name: "Due date" }],
      ticketCount: [{ id: "ch-count", name: "Tickets in Notion" }],
      suggested: {
        status: "ch-status",
        type: "ch-type",
        lead: "ch-lead",
        due: "ch-due",
        ticketCount: "ch-count",
      },
    },
    otherPages: [
      ...NEW_PAGES,
      chantierPage(4, "Tidy the settings", "doing", {
        type: "Product",
        leads: ["ines"],
      }),
      chantierPage(22, "Status page", "planned", { type: "Tech" }),
      chantierPage(23, "Partner program", "review", {
        type: "Client",
        leads: ["yuki"],
        dueDay: "2027-01-15",
      }),
      chantierPage(24, "", null),
      chantierPage(25, "Dark theme", "delivered", {
        type: "Product",
        leads: ["nora"],
      }),
    ],
    sprintChoices: {
      databases: [
        { dataSourceId: "ds-sprints", name: "Sprints" },
        { dataSourceId: "ds-milestones", name: "Milestones" },
      ],
      dataSourceId: "ds-sprints",
      columns: {
        title: "Sprints",
        dates: [
          { id: "sp-dates", name: "Dates" },
          { id: "sp-review", name: "Review day" },
        ],
        suggested: { start: { id: "sp-dates", name: "Dates" }, end: null },
      },
    },
    foundSprints: [
      {
        name: "Sprint 24",
        startDay: "2026-12-14",
        endDay: "2026-12-25",
        change: "known",
      },
      {
        name: "Sprint 25",
        startDay: "2026-12-28",
        endDay: "2027-01-08",
        change: "known",
      },
      {
        name: "Sprint 26",
        startDay: "2027-01-11",
        endDay: "2027-01-22",
        change: "new",
      },
    ],
    ticketChoices: {
      databases: [
        { dataSourceId: "ds-tickets", name: "Tickets" },
        { dataSourceId: "ds-former-tickets", name: "Tickets 2025" },
      ],
      dataSourceId: "ds-tickets",
      columns: {
        title: "Tickets",
        chantier: [{ id: "chantier", name: "Chantier" }],
        status: [
          ticketStatus,
          {
            id: "priority",
            name: "Priority",
            options: PRIORITIES,
            suggestedFinished: [],
          },
        ],
        people: [
          { id: "people", name: "Assignee" },
          { id: "reviewer", name: "Reviewer" },
        ],
        weight: [{ id: "points", name: "Points" }],
        pullRequests: [{ id: "pulls", name: "Pull requests" }],
        suggested: {
          chantier: "chantier",
          status: "status",
          people: "people",
          weight: "points",
          pullRequests: "pulls",
        },
      },
    },
    teamChoices: {
      columns: [
        { id: "team", name: "Team" },
        { id: "squad", name: "Squad" },
      ],
      column: { id: "team", name: "Team" },
      teams: [
        { id: "tm-core", name: "Core", isMine: true },
        { id: "tm-apps", name: "Apps", isMine: false },
        { id: "tm-growth", name: "Growth", isMine: false },
        { id: "tm-untitled", name: "", isMine: false },
      ],
      groups: [
        { teamIds: ["tm-core"], isMine: true, count: 5 },
        { teamIds: ["tm-core"], isMine: false, count: 9 },
        { teamIds: ["tm-apps"], isMine: false, count: 12 },
        { teamIds: ["tm-core", "tm-growth"], isMine: false, count: 3 },
        { teamIds: ["tm-growth"], isMine: false, count: 7 },
        { teamIds: ["tm-untitled"], isMine: false, count: 1 },
        { teamIds: [], isMine: false, count: 4 },
      ],
      suggested: ["tm-core"],
      suggestsWithoutTeam: true,
    },
    ready: {
      count: 24,
      finished: 6,
      mine: 5,
      elsewhere: 2,
      moving: 3,
      newChantiers: ["Status page", "Partner program", ""],
      deleted: 1,
      left: noDepartures,
      linked: [
        {
          id: idOf("ticket", 28),
          title: "Index the descriptions too",
          completed: false,
          chantierId: null,
          pageId: pageIdOf(0x501),
          pageTitle: "Index the descriptions",
          isPageFinished: false,
        },
        {
          id: idOf("ticket", 29),
          title: "Highlight what was searched",
          completed: false,
          chantierId: null,
          pageId: pageIdOf(0x502),
          pageTitle: "Highlight the results",
          isPageFinished: true,
        },
      ],
    },
    columns: {
      title: "Tickets",
      columns: [
        {
          propertyId: "status",
          name: "Status",
          kind: "status",
          options: Object.values(STATUSES),
        },
        {
          propertyId: "priority",
          name: "Priority",
          kind: "select",
          options: PRIORITIES,
        },
        {
          propertyId: "doc-status",
          name: "Stage",
          kind: "status",
          options: [
            { id: "d-draft", name: "In progress", color: "blue" },
            { id: "d-published", name: "Published", color: "green" },
            { id: "d-archived", name: "Archived", color: "brown" },
          ],
        },
        {
          propertyId: "labels",
          name: "Labels",
          kind: "multi_select",
          options: [
            { id: "l-app", name: "App", color: "blue" },
            { id: "l-site", name: "Website", color: "orange" },
          ],
        },
        {
          propertyId: "approved",
          name: "Approved",
          kind: "checkbox",
          options: [],
        },
      ],
    },
    repository: {
      owner: "harbor-labs",
      name: "planning",
      branch: "main",
      isInternal: true,
      canWrite: true,
      teams: [
        { folder: "teams/crew", name: "Harbor crew" },
        { folder: "teams/sails", name: "Sails" },
      ],
      hasMore: false,
    },
    problems: {},
    obstacle: null,
  };
};

/**
 * What the application starts with:
 * - `full`: a workspace with a bit of everything, connected to GitHub and Notion, and another one that's empty;
 * - `disconnected`: the same, connected to nothing and without a team;
 * - `empty`: only a new workspace;
 * - `none`: no workspace.
 */
export type DataVariant = "full" | "disconnected" | "empty" | "none";

export const createData = (variant: DataVariant = "full"): AppData => {
  restart();
  const [harbor, studio] = createWorkspaces();
  const providers = createProviders();
  if (variant === "none")
    return { workspaces: [], backups: [], contents: {}, providers };
  if (variant === "empty")
    return {
      workspaces: [{ ...studio, isActive: true }],
      backups: [],
      contents: { [studio.id]: emptyContent() },
      providers,
    };

  const content = createHarbor();
  if (variant === "disconnected") {
    harbor.githubLogin = null;
    harbor.notion = undefined;
    const { team, members, teamNotes, conflicts, changes, sync } =
      emptyContent();
    Object.assign(content, {
      team,
      members,
      teamNotes,
      conflicts,
      changes,
      sync,
    });
  }
  return {
    workspaces: [harbor, studio],
    backups: createBackups(),
    contents: { [harbor.id]: content, [studio.id]: emptyContent() },
    providers,
  };
};
