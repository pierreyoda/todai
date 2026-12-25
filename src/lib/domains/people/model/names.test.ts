import { describe, expect, it } from "vitest";
import { shortNames } from "./names";

describe("shortNames", () => {
  it("keeps the names of those with the same first name", () => {
    const people = ["Mona Petit", "Zoe Martin", "Zoe Faure", " Ada "];
    const names = shortNames(people.map((name) => ({ id: name, name })));
    expect([...names.values()]).toEqual([
      "Mona",
      "Zoe Martin",
      "Zoe Faure",
      "Ada",
    ]);
  });
});
