import { expect, it } from "vitest";
import { chantierPage, notionOption } from "./notionFixtures";
import { isPast, nameSome, pageDetails, pageValues } from "./notionPages";
import type { NotionDatabaseSetup } from "./notionTypes";

const full = chantierPage("1", {
  status: notionOption("Doing"),
  types: [notionOption("Product"), notionOption("Data")],
  leads: [
    { id: "me", name: "Mona" },
    { id: "other", name: null },
  ],
  dueDay: "2027-01-15",
  ticketCount: 0,
});

it("tells what a page has, and nothing of what it doesn't", () => {
  expect(pageDetails(full)).toBe(
    "Product, Data · Mona, Someone · due Jan 15, 2027",
  );
  expect(pageDetails(chantierPage("2"))).toBe("");
});

it("tells the values under the current names of their columns", () => {
  const column = (id: string) => ({ id, name: `Old ${id}` });
  const setup = {
    database: {
      statusColumn: column("status"),
      typeColumn: column("type"),
      leadColumn: column("lead"),
      dueColumn: column("due"),
      ticketCountColumn: column("count"),
    },
    lastCheck: { columns: [{ id: "type", name: "Kind" }] },
  } as unknown as NotionDatabaseSetup;
  expect(
    pageValues(full, setup, true).map(({ label, value }) => [label, value]),
  ).toEqual([
    ["Old status", "Doing"],
    ["Kind", "Product, Data"],
    ["Old lead", "Mona, Someone"],
    ["Old due", "Jan 15, 2027"],
    // A number, even none
    ["Old count", "0"],
  ]);
  expect(pageValues(chantierPage("2"), setup, false)).toEqual([]);
});

it("names a few pages", () => {
  const pages = ["A", "B", "C", "D", "E"].map((title) =>
    chantierPage(title, { title }),
  );
  expect(nameSome(pages)).toBe("A, B, C and 2 others");
  // Rather than "and 1 others"
  expect(nameSome(pages.slice(0, 4))).toBe("A, B, C and D");
  expect(nameSome(pages.slice(0, 1))).toBe("A");
  expect(nameSome([chantierPage("1", { title: "" })])).toBe("Untitled");
});

it("knows the days in the past", () => {
  expect(isPast("2026-12-21", "2026-12-22")).toBe(true);
  expect(isPast("2026-12-22", "2026-12-22")).toBe(false);
  expect(isPast(null, "2026-12-22")).toBe(false);
});
