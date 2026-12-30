import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import type { WorkspaceMatches } from "#domains/agenda";
import type { TeamPerson } from "#domains/people";
import type { Chantier, Sprint } from "#domains/planning";
import type { Ticket } from "#domains/tickets";
import type { Workspace } from "#domains/workspaces";
import { textOf } from "#shared/utils/textParts.ts";
import { PAGES } from "./pages";
import {
  type PaletteSource,
  type ResultGroup,
  searchGroups,
  startGroups,
} from "./results";

const NO_PROGRESS = {
  count: 0,
  completedCount: 0,
  almostDoneCount: 0,
  startedCount: 0,
  cancelledCount: 0,
  weights: [],
};

const sprint = (
  name: string,
  startDay: string,
  endDay: string,
  values: Partial<Sprint> = {},
): Sprint => ({
  ...NO_PROGRESS,
  id: name as UUID,
  name,
  goal: null,
  startDay,
  endDay,
  leftCount: 0,
  syncTickets: false,
  notion: null,
  ...values,
});

const chantier = (name: string, values: Partial<Chantier> = {}): Chantier => ({
  ...NO_PROGRESS,
  id: name as UUID,
  name,
  description: null,
  color: "#5B7083",
  completedAt: null,
  notion: null,
  fromSprint: false,
  isDismissed: false,
  ...values,
});

const person = (name: string): TeamPerson => ({
  id: name,
  name,
  isMe: false,
  githubLogin: name.toLowerCase().replace(" ", "-"),
});

const ticket = (title: string, values: Partial<Ticket> = {}): Ticket => ({
  id: title as UUID,
  day: null,
  sprintId: null,
  chantierId: null,
  assignee: null,
  title,
  description: null,
  estimate: null,
  completedAt: null,
  deletedAt: null,
  startedAt: null,
  completed: false,
  position: "a",
  createdAt: new Date(0),
  updatedAt: new Date(0),
  urgent: false,
  tagIds: [],
  links: [],
  ...values,
});

const SOURCE: PaletteSource = {
  today: "2026-12-16",
  isUsable: true,
  pages: PAGES,
  sprints: [
    sprint("Sprint 22", "2026-11-16", "2026-11-27"),
    sprint("Sprint 23", "2026-11-30", "2026-12-11"),
    sprint("Sprint 24", "2026-12-14", "2026-12-25"),
    sprint("Sprint 25", "2026-12-28", "2027-01-08"),
  ],
  chantiers: [
    chantier("Backlog tidy up", { completedAt: new Date(0) }),
    chantier("Faster search"),
    chantier("Offline mode", {
      count: 4,
      completedCount: 1,
      weights: [
        { state: "completed", weight: null, count: 1 },
        { state: "left", weight: null, count: 3 },
      ],
    }),
    chantier("Search of the notes", { isDismissed: true }),
  ],
  people: [person("Nora Lind"), person("Milo Arden")],
  canRefresh: true,
  workspaces: [{ id: "pottery" as UUID, name: "Pottery studio" } as Workspace],
  themes: ["system", "light"],
};

type Match = WorkspaceMatches["tickets"][number];
const found = (
  tickets: Ticket[],
  values: Partial<Match> = {},
): WorkspaceMatches => ({
  tickets: tickets.map((it) => ({
    ticket: it,
    title: [{ text: it.title, match: false }],
    excerpt: undefined,
    isByNotionId: false,
    isCancelled: false,
    ...values,
  })),
  hasMoreTickets: false,
  notes: [],
});

const rows = (groups: readonly ResultGroup[]) =>
  Object.fromEntries(
    groups.map(({ title, items }) => [
      title,
      items.map(({ label, detail }) =>
        detail ? `${textOf(label)} | ${detail}` : textOf(label),
      ),
    ]),
  );
const titles = (groups: readonly ResultGroup[]) =>
  groups.map(({ title }) => title);

describe("searchGroups", () => {
  it("shows what has the same words, in groups", () => {
    const matches = found([ticket("Draw the mode switch")]);
    const groups = searchGroups(SOURCE, "mode", {
      ...matches,
      notes: [
        { day: "2026-12-15", excerpt: [{ text: "The mode", match: true }] },
      ],
    });
    expect(rows(groups)).toEqual({
      Tickets: ["Draw the mode switch"],
      Chantiers: ["Offline mode | 25%"],
      Notes: ["The mode | Yesterday"],
      Actions: ["Create the ticket “mode” | Today"],
    });
    expect(groups[0].items[0].label).toEqual([
      { text: "Offline ", match: false },
      { text: "mode", match: true },
    ]);
  });

  it("shows the chantiers, then the sprints, before the tickets", () => {
    const source = {
      ...SOURCE,
      chantiers: [chantier("Plan of the next sprint")],
    };
    const matches = found([ticket("Sprint review")]);
    expect(titles(searchGroups(source, "sprint", matches))).toEqual([
      "Chantiers",
      "Sprints",
      // Named as what's typed: still after them
      "Pages",
      "Tickets",
      "Actions",
    ]);
  });

  it("shows the people and the pages before the tickets when their name starts with the text", () => {
    const matches = found([ticket("Sort the backlog")]);
    expect(titles(searchGroups(SOURCE, "BACKL", matches))).toEqual([
      "Chantiers",
      "Pages",
      "Tickets",
      "Actions",
    ]);
    // Only one of its words
    expect(titles(searchGroups(SOURCE, "arden", matches))).toEqual([
      "Tickets",
      "People",
      "Actions",
    ]);
    expect(titles(searchGroups(SOURCE, "milo", matches))[0]).toBe("People");
  });

  it("shows first the ticket whose Notion ID is typed", () => {
    const matches = found([ticket("Sort")], { isByNotionId: true });
    expect(titles(searchGroups(SOURCE, "backlog", matches))[0]).toBe("Tickets");
  });

  it("puts the current sprint first, and what's over last", () => {
    expect(rows(searchGroups(SOURCE, "sprint", undefined)).Sprints).toEqual([
      "Sprint 24 | Current sprint",
      expect.stringMatching(/^Sprint 25 \| .*Dec.*Jan/),
      expect.stringMatching(/^Sprint 23/),
      expect.stringMatching(/^Sprint 22/),
    ]);
    const chantiers = [
      chantier("Search 1", { completedAt: new Date(0) }),
      chantier("Faster search"),
    ];
    const [group] = searchGroups({ ...SOURCE, chantiers }, "search", undefined);
    expect(group.items.map(({ label }) => textOf(label))).toEqual([
      "Faster search",
      "Search 1",
    ]);
  });

  it("leaves the dismissed chantiers out", () => {
    expect(rows(searchGroups(SOURCE, "search", undefined))).toEqual({
      Chantiers: ["Faster search"],
      Actions: ["Create the ticket “search” | Today"],
    });
  });

  it("tells who has a ticket, else its sprint, and how it ended", () => {
    const [group] = searchGroups(
      SOURCE,
      "x",
      found([
        ticket("Hers", {
          assignee: "nora-lind",
          sprintId: "Sprint 24" as UUID,
        }),
        ticket("Planned", { sprintId: "Sprint 24" as UUID, completed: true }),
        ticket("Alone", { sprintId: "gone" as UUID }),
      ]),
    );
    expect(rows([group]).Tickets).toEqual([
      "Hers | Nora Lind",
      "Planned | Sprint 24",
      "Alone",
    ]);
    expect(group.items.map(({ iconLabel }) => iconLabel)).toEqual([
      undefined,
      "Completed",
      undefined,
    ]);
    const cancelled = found([ticket("Dropped", { completed: true })], {
      isCancelled: true,
    });
    const [dropped] = searchGroups(SOURCE, "x", cancelled);
    expect(dropped.items[0]).toMatchObject({
      iconLabel: "Cancelled",
      muted: true,
    });
  });

  it("tells when there are more tickets", () => {
    const matches = { ...found([ticket("One")]), hasMoreTickets: true };
    expect(searchGroups(SOURCE, "one", matches)[0].note).toBe(
      "More tickets agree. Type more words.",
    );
  });
});

describe("the actions", () => {
  const actionsFor = (query: string, values: Partial<PaletteSource> = {}) =>
    rows(searchGroups({ ...SOURCE, ...values }, query, undefined)).Actions;

  it("come last, and the one that creates a ticket after the others", () => {
    expect(rows(searchGroups(SOURCE, "refresh", undefined))).toEqual({
      Actions: [
        "Refresh from Notion | Sprints and chantiers",
        "Create the ticket “refresh” | Today",
      ],
    });
    // Even when their name starts with the text
    const matches = found([ticket("Refresh the logo")]);
    expect(titles(searchGroups(SOURCE, "refresh", matches))).toEqual([
      "Tickets",
      "Actions",
    ]);
  });

  it("find the other workspaces and the other themes", () => {
    expect(actionsFor("pottery")).toEqual([
      "Open “Pottery studio” | Workspace",
      "Create the ticket “pottery” | Today",
    ]);
    expect(actionsFor("theme")).toEqual([
      "Use the theme of the system | Appearance",
      "Use the light theme | Appearance",
      "Create the ticket “theme” | Today",
    ]);
  });

  it("don't refresh without anything to get from Notion", () => {
    expect(actionsFor("refresh", { canRefresh: false })).toEqual([
      "Create the ticket “refresh” | Today",
    ]);
  });

  it("are few without a usable workspace, and shown at first", () => {
    const source = { ...SOURCE, isUsable: false };
    const groups = rows(startGroups(source, []));
    expect(groups.Pages).toHaveLength(
      PAGES.filter(({ isSetting }) => isSetting).length,
    );
    expect(groups.Actions).toEqual([
      "Open “Pottery studio” | Workspace",
      "Use the theme of the system | Appearance",
      "Use the light theme | Appearance",
    ]);
    expect(rows(searchGroups(source, "calendar", undefined))).toEqual({});
  });
});

describe("startGroups", () => {
  it("shows the last 5 items that still exist, then all the pages", () => {
    const groups = startGroups(SOURCE, [
      undefined,
      { kind: "note", day: "2026-12-15" },
      { kind: "sprint", sprint: SOURCE.sprints[2] },
      { kind: "chantier", chantier: SOURCE.chantiers[1] },
      { kind: "ticket", ticket: ticket("One"), isCancelled: false },
      { kind: "ticket", ticket: ticket("Two"), isCancelled: true },
      { kind: "ticket", ticket: ticket("Three"), isCancelled: false },
    ]);
    expect(titles(groups)).toEqual(["Recent", "Pages"]);
    expect(rows(groups).Recent).toEqual([
      expect.stringMatching(/15.* \| Note$/),
      "Sprint 24 | Current sprint",
      "Faster search",
      "One",
      "Two",
    ]);
    expect(groups[1].items).toHaveLength(PAGES.length);
  });

  it("shows only the pages at first", () => {
    expect(titles(startGroups(SOURCE, []))).toEqual(["Pages"]);
  });
});
