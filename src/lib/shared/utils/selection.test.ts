import { describe, expect, it } from "vitest";
import { Selection } from "./selection.svelte";

describe("Selection", () => {
  const selection = (listed: { ids: string[] }) =>
    new Selection(() => listed.ids);
  const list = () => ({ ids: ["a", "b", "c", "d", "e"] });

  it("gives the picked items in the order of the list", () => {
    const it = selection(list());
    it.toggle("d");
    it.toggle("b");
    expect(it.ids).toEqual(["b", "d"]);
    it.toggle("d");
    expect(it.ids).toEqual(["b"]);
    expect([it.has("b"), it.has("d")]).toEqual([true, false]);
  });

  it("picks a range from the last one, either way", () => {
    const it = selection(list());
    it.toggle("b", { range: true });
    expect(it.ids).toEqual(["b"]);
    it.toggle("d", { range: true });
    expect(it.ids).toEqual(["b", "c", "d"]);
    it.toggle("a", { range: true });
    expect(it.ids).toEqual(["a", "b", "c", "d"]);
    // As the one that was clicked: not picked anymore
    it.toggle("c", { range: true });
    expect(it.ids).toEqual(["d"]);
    it.clear();
    it.toggle("e", { range: true });
    expect(it.ids).toEqual(["e"]);
  });

  it("starts no range from an item that isn't listed anymore", () => {
    const listed = list();
    const it = selection(listed);
    it.toggle("a");
    listed.ids = ["b", "c", "d"];
    it.toggle("d", { range: true });
    expect(it.ids).toEqual(["d"]);
  });

  it("picks all, then none", () => {
    const it = selection(list());
    it.toggle("c");
    expect(it.isAll).toBe(false);
    it.toggleAll();
    expect([it.ids.length, it.isAll]).toEqual([5, true]);
    it.toggleAll();
    expect([it.ids.length, it.isAll]).toEqual([0, false]);
    expect(selection({ ids: [] }).isAll).toBe(false);
  });
});
