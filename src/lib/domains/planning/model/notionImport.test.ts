import { describe, expect, it } from "vitest";
import {
  countChantiers,
  eitherOf,
  firstFilters,
  keptFilters,
  leadsOf,
  NO_LEAD,
  pickedDatabase,
  searchPages,
  typesOf,
} from "./notionImport";
import type {
  ChantierFilters,
  ChantierPage,
  DatabaseColumns,
  ImportablePage,
  NotionDatabase,
  NotionOption,
} from "./notionTypes";

const option = (id: string, name = id): NotionOption => ({
  id,
  name,
  color: "blue",
});
const statuses = [option("todo"), option("doing"), option("done")];

const columns: DatabaseColumns = {
  title: "Projects",
  status: [
    { id: "st", name: "Status", options: statuses, suggestedFinished: [] },
  ],
  type: [{ id: "ty", name: "Type" }],
  lead: [{ id: "le", name: "Lead" }],
  due: [],
  ticketCount: [],
  suggested: {
    status: "st",
    type: null,
    lead: "le",
    due: null,
    ticketCount: null,
  },
};
const database: NotionDatabase = {
  dataSourceId: "ds",
  title: "Projects",
  statusColumn: { id: "st", name: "Status" },
  typeColumn: null,
  leadColumn: { id: "le", name: "Lead" },
  dueColumn: null,
  ticketCountColumn: null,
  finishedOptions: [{ id: "done", name: "done" }],
};

const page = (
  title: string,
  changes: Partial<ChantierPage> = {},
): ImportablePage => ({
  page: {
    pageId: title,
    title,
    status: null,
    types: [],
    leads: [],
    dueDay: null,
    ticketCount: null,
    createdAt: new Date(0),
    lastEditedAt: new Date(0),
    ...changes,
  },
  isImported: false,
  sameName: null,
  matchingTickets: 0,
});
const any: ChantierFilters = { statusIds: [], typeId: null, leadId: null };
const titles = (pages: ImportablePage[]) => pages.map((it) => it.page.title);

describe("pickedDatabase", () => {
  const { suggested } = columns;

  it("has the names of what is picked", () => {
    expect(
      pickedDatabase({ dataSourceId: "ds" }, columns, {
        ...suggested,
        finishedIds: ["done"],
      }),
    ).toEqual(database);
  });

  it("needs a status column and a finished status of this column", () => {
    const pick = (status: string | null, finishedIds: string[]) =>
      pickedDatabase({ dataSourceId: "ds" }, columns, {
        ...suggested,
        status,
        finishedIds,
      });
    expect(pick(null, ["done"])).toBeNull();
    expect(pick("st", [])).toBeNull();
    expect(pick("st", ["of another column"])).toBeNull();
  });
});

describe("the filters", () => {
  it("first show what the user leads that isn't finished", () => {
    expect(firstFilters(database, statuses, "me")).toEqual({
      statusIds: ["todo", "doing"],
      typeId: null,
      leadId: "me",
    });
    const withoutLead = { ...database, leadColumn: null };
    expect(firstFilters(withoutLead, statuses, "me").leadId).toBeNull();
  });

  const withTypes = { ...database, typeColumn: { id: "ty", name: "Type" } };
  const pages = [
    page("1", { types: [option("t")], leads: [{ id: "ada", name: "Ada" }] }),
  ];
  const kept = (saved: Partial<ChantierFilters>) =>
    keptFilters({ ...any, ...saved }, withTypes, statuses, pages, "me");

  it("are kept from the last import", () => {
    const saved = { statusIds: ["doing", null], typeId: "t", leadId: "ada" };
    expect(kept(saved)).toEqual(saved);
    expect(kept({ leadId: "me" }).leadId).toBe("me");
    expect(kept({ leadId: NO_LEAD }).leadId).toBe(NO_LEAD);
    expect(kept({})).toEqual(any);
  });

  it("are kept but for what is gone from Notion", () => {
    expect(
      kept({ statusIds: ["doing", "gone"], typeId: "gone", leadId: "gone" }),
    ).toEqual({ statusIds: ["doing"], typeId: null, leadId: null });
    // Rather than any status
    expect(kept({ statusIds: ["gone"] }).statusIds).toEqual(["todo", "doing"]);
    const without = { ...withTypes, typeColumn: null, leadColumn: null };
    expect(
      keptFilters(
        { statusIds: [], typeId: "t", leadId: "ada" },
        without,
        statuses,
        pages,
        "me",
      ),
    ).toEqual(any);
  });
});

describe("searchPages", () => {
  const pages = [
    page("Réécrire l'export", {
      status: option("doing"),
      types: [option("a"), option("b")],
      leads: [{ id: "me", name: "Mona" }],
    }),
    page("Export of reports", { status: option("todo") }),
    page("Backups"),
  ];
  const shown = (filters: Partial<ChantierFilters>, text = "") =>
    titles(searchPages(pages, { ...any, ...filters }, text).matching);

  it("shows them all without a filter", () => {
    expect(shown({})).toHaveLength(3);
  });

  it("finds each word of the text, whatever its case and accents", () => {
    expect(shown({}, " EXPORT ")).toHaveLength(2);
    expect(shown({}, "export reecrire")).toEqual(["Réécrire l'export"]);
  });

  it("filters by status, having none being one", () => {
    expect(shown({ statusIds: ["todo", null] })).toEqual([
      "Export of reports",
      "Backups",
    ]);
  });

  it("filters by any of the types, and by lead", () => {
    expect(shown({ typeId: "b" })).toEqual(["Réécrire l'export"]);
    expect(shown({ leadId: "me" })).toEqual(["Réécrire l'export"]);
    expect(shown({ leadId: NO_LEAD })).toHaveLength(2);
  });

  it("needs all of the filters to match", () => {
    expect(shown({ statusIds: ["todo"], leadId: "me" })).toEqual([]);
  });

  it("also finds those that the filters hide, once there's a text", () => {
    const others = (text: string) =>
      titles(searchPages(pages, { ...any, leadId: "me" }, text).others);
    expect(others("export")).toEqual(["Export of reports"]);
    expect(others("  ")).toEqual([]);
  });

  it("finds a page by its address", () => {
    const pageId = "0b7c1f7a2f0e4a579d6c3f1f0c5a9e22";
    const one = page("Export", { pageId });
    const found = (text: string) =>
      titles(searchPages([one, ...pages], any, text).matching);
    expect(found(`https://app.notion.com/p/Cafe-${pageId}?pvs=204`)).toEqual([
      "Export",
    ]);
    expect(
      found("https://www.notion.so/0B7C1F7A-2f0e-4a57-9d6c-3f1f0c5a9e22"),
    ).toEqual(["Export"]);
  });
});

it("lists the types and the leads of pages once each, by name", () => {
  const pages = [
    page("1", {
      types: [option("b", "Zed"), option("a", "Alpha")],
      leads: [
        { id: "me", name: "Mona" },
        { id: "x", name: null },
      ],
    }),
    page("2", {
      types: [option("a", "Alpha")],
      leads: [{ id: "y", name: "Ada" }],
    }),
  ];
  expect(typesOf(pages).map(({ name }) => name)).toEqual(["Alpha", "Zed"]);
  expect(
    leadsOf(
      pages.map(({ page }) => page),
      "me",
    ).map(({ name }) => name),
  ).toEqual(["Ada", "Someone"]);
});

it("words the counts and the statuses", () => {
  expect([1, 2].map(countChantiers)).toEqual(["1 chantier", "2 chantiers"]);
  expect(eitherOf([option("A")])).toBe("A");
  expect(eitherOf([option("A"), option("B"), option("C")])).toBe("A, B or C");
});
