import { describe, expect, it } from "vitest";
import { describeSide, fieldLabel } from "./conflicts";

const nameOf = (login: string) => (login === "octocat" ? "Mona" : login);
const describeLocal = (field: string, local: unknown) =>
  describeSide({ field, local, team: null }, "local", nameOf);

describe("fieldLabel", () => {
  it("names the fields as the interface does", () => {
    expect(fieldLabel("title")).toBe("Title");
    expect(fieldLabel("sprintId")).toBe("Sprint");
    expect(fieldLabel("startDay")).toBe("First day");
  });
});

describe("describeSide", () => {
  it("tells the value of each kind of field", () => {
    expect(describeLocal("title", "A")).toBe("A");
    expect(describeLocal("urgent", false)).toBe("No");
    expect(describeLocal("assignee", "octocat")).toBe("Mona");
    expect(describeLocal("day", "2026-12-22")).toBe(
      "Tuesday, December 22, 2026",
    );
    expect(describeLocal("endDay", "2026-12-22")).toBe(
      "Tuesday, December 22, 2026",
    );
    expect(describeLocal("estimate", { unit: "minutes", value: 30 })).toBe(
      "30 minutes",
    );
    expect(describeLocal("estimate", { unit: "points", value: 1 })).toBe(
      "1 point",
    );
  });

  it("tells when there's none", () => {
    expect(describeLocal("description", null)).toBeNull();
    expect(describeLocal("description", "")).toBeNull();
  });

  it("offers to keep or delete an item that one side deleted", () => {
    const conflict = {
      field: "deletedAt",
      local: null,
      team: "2026-12-22T00:00:00Z",
    };
    expect(describeSide(conflict, "local", nameOf)).toBe("Keep it");
    expect(describeSide(conflict, "team", nameOf)).toBe("Delete it");
  });
});
