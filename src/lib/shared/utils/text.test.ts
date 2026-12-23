import { describe, expect, it } from "vitest";
import { comparable } from "./text";

describe("comparable", () => {
  it("ignores the case, the accents and the spaces around", () => {
    expect(comparable(" Zoé MARTIN ")).toBe("zoe martin");
    expect(comparable("Zoe\u0301")).toBe(comparable("zoé"));
  });
});
