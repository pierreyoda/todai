import { describe, expect, it } from "vitest";
import { matchingOptions, newValue, stepOption } from "./options";

const option = (label: string) => ({ value: label.toLowerCase(), label });
const OPTIONS = ["Old harbor", "Harbor", "Jetée", "Lighthouse"].map(option);
const labels = (typed: string) =>
  matchingOptions(OPTIONS, typed).map(({ label }) => label);

describe("matchingOptions", () => {
  it("returns all of them, in their order, as long as nothing is typed", () => {
    expect(labels(" ")).toEqual(OPTIONS.map(({ label }) => label));
  });

  it("first returns those that start with what's typed", () => {
    expect(labels("har")).toEqual(["Harbor", "Old harbor"]);
  });

  it("ignores the case and the accents", () => {
    expect(labels("JETEE")).toEqual(["Jetée"]);
    expect(labels("pier")).toEqual([]);
  });
});

describe("newValue", () => {
  it("is what's typed, without the spaces around it", () => {
    expect(newValue(OPTIONS, " Pier ")).toBe("Pier");
    expect(newValue(OPTIONS, "Harb")).toBe("Harb");
  });

  it("is null for nothing, or for what already exists", () => {
    expect(newValue(OPTIONS, "  ")).toBeNull();
    expect(newValue(OPTIONS, "jetee")).toBeNull();
    expect(newValue([{ value: "h1", label: "Harbor" }], "H1")).toBeNull();
  });
});

describe("stepOption", () => {
  const items = [{ disabled: true }, {}, { disabled: true }, {}];

  it("skips the disabled ones, and goes back to the other end", () => {
    expect(stepOption(items, 1, 1)).toBe(3);
    expect(stepOption(items, 3, 1)).toBe(1);
    expect(stepOption(items, 1, -1)).toBe(3);
  });

  it("starts from an end", () => {
    expect(stepOption(items, -1, 1)).toBe(1);
    expect(stepOption(items, -1, -1)).toBe(3);
  });

  it("returns -1 if there is nothing to go to", () => {
    expect(stepOption([], -1, 1)).toBe(-1);
    expect(stepOption([{ disabled: true }], 0, 1)).toBe(-1);
  });
});
