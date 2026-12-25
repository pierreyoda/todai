import { readdirSync } from "node:fs";
import { describe, expect, it } from "vitest";
import { browsePreviews, partsOf } from "./browse";

const names = [
  "organisms/charts/DonutChart",
  "organisms/FieldDate",
  "atoms/Button",
  "molecules/FieldText",
  "atoms/Badge",
];
const labels = (query: string) =>
  browsePreviews(names, query).map(({ title, items }) => [
    title,
    ...items.map(({ label }) => label),
  ]);

describe("browsePreviews", () => {
  it("groups the previews by level", () => {
    expect(labels("")).toEqual([
      ["Atoms", "Badge", "Button"],
      ["Molecules", "FieldText"],
      ["Organisms", "DonutChart", "FieldDate"],
    ]);
    expect(browsePreviews(names, "")[2].items[0].name).toBe(
      "organisms/charts/DonutChart",
    );
  });

  it("finds each word, anywhere in the path", () => {
    expect(labels("field")).toEqual([
      ["Molecules", "FieldText"],
      ["Organisms", "FieldDate"],
    ]);
    expect(labels(" date FIELD ")).toEqual([["Organisms", "FieldDate"]]);
    expect(labels("charts")).toEqual([["Organisms", "DonutChart"]]);
    expect(labels("nothing")).toEqual([]);
  });

  it("finds a preview by what it shows, which has none of its own", () => {
    const source = `
      import Button from "#shared/ui/atoms/Button.svelte";
      import CalendarCell from "#shared/ui/organisms/CalendarCell.svelte";
      import IconSun from "#shared/ui/icons/IconSun.svelte";
      import Specimen from "../../Specimen.svelte";`;
    expect(partsOf(source, names)).toEqual(["CalendarCell"]);

    const parts = new Map([["organisms/FieldDate", ["CalendarCell"]]]);
    const [group] = browsePreviews(names, "cell", parts);
    expect(group.items).toEqual([
      { name: "organisms/FieldDate", label: "FieldDate", part: "CalendarCell" },
    ]);
    expect(browsePreviews(names, "date", parts)[0].items[0].part).toBe(
      undefined,
    );
  });

  it("has a level for each folder of the previews", () => {
    const folders = readdirSync(new URL("./previews", import.meta.url));
    const groups = browsePreviews(
      folders.map((folder) => `${folder}/Any`),
      "",
    );
    expect(groups).toHaveLength(folders.length);
  });
});
