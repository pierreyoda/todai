import { describe, expect, it } from "vitest";
import { nextSort, sortRows } from "./tableSort";

describe("nextSort", () => {
  it("sorts by a column, then the other way around, then back", () => {
    const first = nextSort(null, "name");
    expect(first).toEqual({ column: "name", direction: "ascending" });
    const second = nextSort(first, "name");
    expect(second).toEqual({ column: "name", direction: "descending" });
    expect(nextSort(second, "name")).toEqual(first);
  });

  it("starts over on another column", () => {
    expect(
      nextSort({ column: "name", direction: "ascending" }, "size"),
    ).toEqual({ column: "size", direction: "ascending" });
  });
});

describe("sortRows", () => {
  const rows = [
    { id: "a", size: 2 },
    { id: "b", size: 1 },
    { id: "c", size: 2 },
  ];
  const bySize = (a: { size: number }, b: { size: number }) => a.size - b.size;
  const ids = (sorted: { id: string }[]) => sorted.map(({ id }) => id).join("");

  it("keeps the order of equal rows, either way", () => {
    expect(ids(sortRows(rows, bySize, "ascending"))).toBe("bac");
    expect(ids(sortRows(rows, bySize, "descending"))).toBe("acb");
  });

  it("leaves the given rows as they are", () => {
    sortRows(rows, bySize, "ascending");
    expect(ids(rows)).toBe("abc");
  });
});
