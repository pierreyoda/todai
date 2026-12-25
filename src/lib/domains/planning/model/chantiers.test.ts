import { describe, expect, it } from "vitest";
import {
  chantierOptions,
  chantierSections,
  dismissedChantiers,
  isLate,
  leadOptions,
  ledBy,
} from "./chantiers";
import { chantierPage, notionOption } from "./notionFixtures";
import { NO_LEAD } from "./notionImport";
import type { ChantierPage, NotionDatabaseSetup } from "./notionTypes";
import type { Chantier } from "./types";

const chantier = (
  name: string,
  completedAt: Date | null,
  page?: Partial<ChantierPage> | null,
): Chantier => ({
  id: name as Chantier["id"],
  name,
  description: null,
  color: "#3B82F6",
  completedAt,
  count: 0,
  completedCount: 0,
  almostDoneCount: 0,
  startedCount: 0,
  cancelledCount: 0,
  weights: [],
  notion:
    page === undefined
      ? null
      : {
          pageId: name,
          url: `https://www.notion.so/${name}`,
          page: page && chantierPage(name, page),
          isAvailable: true,
        },
  fromSprint: false,
  isDismissed: false,
});
const dismissed = (it: Chantier): Chantier => ({ ...it, isDismissed: true });
const added = (it: Chantier): Chantier => ({ ...it, fromSprint: true });
const active = chantier("Active", null);
const completed = chantier("Completed", new Date(0));
const old = chantier("Old", new Date(0));

describe("chantierSections", () => {
  const [todo, doing, gone] = ["Todo", "Doing", "Gone"].map((name) =>
    notionOption(name),
  );
  const setup = (statuses: (typeof todo)[] | null) =>
    ({
      lastCheck: { checkedAt: new Date(0), columns: [], statuses },
    }) as Pick<NotionDatabaseSetup, "lastCheck">;
  const titles = (sections: ReturnType<typeof chantierSections>) =>
    sections
      .filter(({ items }) => items.length > 0)
      .map(({ title, items }) => [title, ...items.map(({ name }) => name)]);

  it("only tells the completed ones apart without a database", () => {
    expect(titles(chantierSections([active, completed], null))).toEqual([
      ["In progress", "Active"],
      ["Completed", "Completed"],
    ]);
  });

  it("follows the statuses in the order of Notion", () => {
    const all = [
      active,
      completed,
      chantier("A", null, { status: doing }),
      chantier("B", null, { status: todo }),
      chantier("C", new Date(0), { status: doing }),
      chantier("D", null, { status: null }),
      // Not read yet
      chantier("E", null, null),
    ];
    const sections = chantierSections(all, setup([todo, doing]));
    expect(titles(sections)).toEqual([
      ["Todo", "B"],
      ["Doing", "A"],
      ["No status", "D", "E"],
      ["Only in todai", "Active"],
      ["Finished", "Completed", "C"],
    ]);
    expect(sections.at(-2)?.isClosed).toBe(true);
  });

  it("lists those that a sprint added apart, the completed ones last", () => {
    const all = [
      added(chantier("A", new Date(0), { status: doing })),
      added(chantier("B", null, { status: todo })),
      chantier("C", null, { status: todo }),
      completed,
    ];
    const sections = chantierSections(all, setup([todo, doing]));
    expect(titles(sections)).toEqual([
      ["Todo", "C"],
      ["Finished", "Completed"],
      ["From the sprints", "B", "A"],
    ]);
    expect(sections.at(-1)?.isClosed).toBe(true);
    // E.g. for a teammate
    expect(titles(chantierSections(all.slice(1), null))).toEqual([
      ["In progress", "C"],
      ["Completed", "Completed"],
      ["From the sprints", "B"],
    ]);
  });

  it("leaves out the dismissed ones, but tells that there are some", () => {
    const unwanted = dismissed(added(active));
    // A teammate made it theirs since
    const theirs = dismissed(old);
    const all = [added(completed), unwanted, theirs];
    for (const it of [null, setup(null)]) {
      expect(titles(chantierSections(all, it))).toEqual([
        ["From the sprints", "Completed"],
      ]);
      expect(chantierSections(all, it).at(-1)?.isKept).toBe(true);
      expect(chantierSections([added(active)], it).at(-1)?.isKept).toBe(false);
    }
    expect(dismissedChantiers(all)).toEqual([unwanted, theirs]);
  });

  it("still shows those whose status isn't listed", () => {
    const all = [
      chantier("A", null, { status: gone }),
      chantier("B", null, { status: todo }),
    ];
    const expected = [
      ["Todo", "B"],
      ["Gone", "A"],
    ];
    expect(titles(chantierSections(all, setup([todo])))).toEqual(expected);
    expect(titles(chantierSections(all, setup(null)))).toEqual(
      expected.toReversed(),
    );
    expect(titles(chantierSections(all, { lastCheck: null }))).toEqual(
      expected.toReversed(),
    );
  });
});

describe("the leads of chantiers", () => {
  const led = (name: string, ...ids: string[]) =>
    chantier(name, null, { leads: ids.map((id) => ({ id, name: id })) });
  const all = [
    led("A", "Zoe", "Mona"),
    led("B", "me"),
    led("C"),
    led("D", "Mona"),
    // Not read yet
    chantier("E", null, null),
    active,
  ];
  const names = (chantiers: Chantier[]) => chantiers.map(({ name }) => name);

  it("offers only those with some, the user first", () => {
    const options = (chantiers: Chantier[], userId?: string) =>
      leadOptions(chantiers, userId).map(({ label }) => label);
    expect(options(all, "me")).toEqual([
      "Anyone",
      "Me",
      "Nobody",
      "Mona",
      "Zoe",
    ]);
    expect(options([all[0]], "me")).toEqual(["Anyone", "Mona", "Zoe"]);
    expect(options([all[1]])).toEqual(["Anyone", "me"]);
    expect(options([all[2], all[4], active], "me")).toEqual([]);
  });

  it("shows theirs, also if they aren't alone", () => {
    expect(names(ledBy(all, "Mona"))).toEqual(["A", "D"]);
    expect(names(ledBy(all, NO_LEAD))).toEqual(["C"]);
    expect(ledBy(all, null)).toEqual(all);
  });
});

describe("isLate", () => {
  it("is for those that should be complete by now", () => {
    const due = (dueDay: string | null, completedAt: Date | null = null) =>
      isLate(chantier("A", completedAt, { dueDay }), "2026-12-22");
    expect(due("2026-12-21")).toBe(true);
    expect(due("2026-12-22")).toBe(false);
    expect(due(null)).toBe(false);
    expect(due("2026-12-21", new Date(0))).toBe(false);
    expect(isLate(active, "2026-12-22")).toBe(false);
  });
});

describe("chantierOptions", () => {
  it("leaves out the completed ones, unless selected", () => {
    const all = [active, completed, old];
    expect(chantierOptions(all, null)).toEqual([active]);
    expect(chantierOptions(all, completed.id)).toEqual([active, completed]);
    const fromSprint = added(active);
    expect(chantierOptions([fromSprint, active], null)).toEqual([
      active,
      fromSprint,
    ]);
    const unwanted = dismissed(fromSprint);
    expect(chantierOptions([unwanted, completed], null)).toEqual([]);
    expect(chantierOptions([unwanted], unwanted.id)).toEqual([unwanted]);
  });
});
