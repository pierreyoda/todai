import { expect, it } from "vitest";
import type { NotionOption, NotionSchemaColumn } from "../../links/model/types";
import { editableColumns, lostFrom } from "./settings";

const option = (id: string): NotionOption => ({ id, name: id, color: "blue" });
const column = (
  propertyId: string,
  kind: NotionSchemaColumn["kind"],
  ...options: string[]
): NotionSchemaColumn => ({
  propertyId,
  name: propertyId,
  kind,
  options: options.map(option),
});

it("only offers the columns with one option at a time", () => {
  const columns = [
    column("a", "checkbox"),
    column("b", "status", "x"),
    column("c", "multi_select", "x"),
    column("d", "select", "x"),
  ];
  expect(editableColumns(columns).map((it) => it.name)).toEqual(["b", "d"]);
});

it("tells what isn't in Notion anymore", () => {
  const edit = (...ids: string[]) => ({
    column: { id: "st", name: "Status" },
    options: ids.map(option),
  });
  const columns = [column("st", "status", "Doing", "Ready")];
  expect(lostFrom(edit("Doing"), columns)).toBeNull();
  expect(lostFrom(edit("Doing", "QA"), columns)).toBe(
    "“QA” isn't in Notion anymore, and can't be picked.",
  );
  expect(lostFrom(edit("Doing"), [])).toBe(
    "“Status” isn't in Notion anymore: choose another column.",
  );
});
