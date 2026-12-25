import { describe, expect, it } from "vitest";

import { findTypeahead } from "./typeahead";

const labels = ["Edit", "Move to", "Sprint", "Set priority", "Delete"];

describe("findTypeahead", () => {
  it("goes to the next one starting with a letter, whatever its case", () => {
    expect(findTypeahead(labels, "s", -1)).toBe(2);
    expect(findTypeahead(labels, "S", 2)).toBe(3);
  });

  it("goes on from the top after the last one", () => {
    expect(findTypeahead(labels, "e", 4)).toBe(0);
    expect(findTypeahead(labels, "d", 4)).toBe(4);
  });

  it("stays on the current one while more letters match it", () => {
    expect(findTypeahead(labels, "se", 3)).toBe(3);
    expect(findTypeahead(labels, "sp", 3)).toBe(2);
  });

  it("moves on when the same letter is typed again", () => {
    expect(findTypeahead(labels, "ss", 2)).toBe(3);
    expect(findTypeahead(labels, "sss", 3)).toBe(2);
  });

  it("finds nothing without a match", () => {
    expect(findTypeahead(labels, "x", 0)).toBe(-1);
    expect(findTypeahead([], "s", -1)).toBe(-1);
  });
});
