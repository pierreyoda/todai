import { describe, expect, it } from "vitest";
import { pageLinks } from "./pages";

describe("pageLinks", () => {
  it.each([
    [1, 0, []],
    [1, 1, [1]],
    [4, 7, [1, 2, 3, 4, 5, 6, 7]],
    [1, 8, [1, 2, 3, 4, 5, "gap", 8]],
    [4, 8, [1, 2, 3, 4, 5, "gap", 8]],
    [5, 8, [1, "gap", 4, 5, 6, 7, 8]],
    [5, 9, [1, "gap", 4, 5, 6, "gap", 9]],
    [9, 9, [1, "gap", 5, 6, 7, 8, 9]],
  ])("shows page %i of %i", (page, total, links) => {
    expect(pageLinks(page, total)).toEqual(links);
  });

  it("never hides a single page, and always shows the current one", () => {
    for (let page = 1; page <= 20; page++) {
      const links = pageLinks(page, 20);
      expect(links).toHaveLength(7);
      expect(links).toContain(page);
      links.forEach((link, i) => {
        if (link !== "gap") return;
        const [before, after] = [links[i - 1], links[i + 1]];
        expect(Number(after) - Number(before)).toBeGreaterThan(2);
      });
    }
  });
});
