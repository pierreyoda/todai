import { describe, expect, it } from "vitest";
import {
  describeConflict,
  describeSide,
  fieldLabel,
  sideOwners,
} from "./conflicts";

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

  it("tells the Notion page of a chantier by its address", () => {
    expect(describeLocal("notionPageId", "0b7c")).toBe("notion.so/0b7c");
    expect(describeLocal("notionPageId", null)).toBeNull();
  });

  it("tells what differs between two setups of the same Notion database", () => {
    const named = (name: string) => ({ id: name.toLowerCase(), name });
    const database = {
      dataSourceId: "0b7c1f7a-2f0e-4a57-9d6c-3f1f0c5a9e11",
      title: "Chantiers",
      statusColumn: named("Stage"),
      typeColumn: null,
      leadColumn: named("Owner"),
      dueColumn: null,
      ticketCountColumn: null,
      finishedOptions: [named("Delivered"), named("Abandoned")],
    };
    expect(describeLocal("database", database)).toBe(
      "Chantiers\nStatus: Stage\nLead: Owner\nFinished: Delivered, Abandoned",
    );
    expect(describeLocal("database", { ...database, title: "" })).toContain(
      "(untitled)",
    );
    expect(describeLocal("database", null)).toBeNull();
  });

  it("tells what differs between two setups of the database of the tickets", () => {
    const named = (name: string) => ({ id: name.toLowerCase(), name });
    const tickets = {
      dataSourceId: "7e2b9c40-5d1a-4f6e-8b3c-2a9d0e4f7c11",
      title: "Tickets",
      chantierColumn: named("Chantiers"),
      statusColumn: named("Stage"),
      peopleColumn: null,
      weightColumn: named("Points"),
      pullRequestColumn: named("PRs"),
      finishedOptions: [named("Released")],
    };
    expect(describeLocal("tickets", tickets)).toBe(
      "Tickets\nChantier: Chantiers\nStatus: Stage\nWeight: Points\nPull requests: PRs\nFinished: Released",
    );
  });

  it("tells what differs between two setups of the database of the sprints", () => {
    const sprints = {
      dataSourceId: "3c5d8e21-7a4b-4c19-9e06-1f2a3b4c5d6e",
      title: "Sprints",
      startColumn: { id: "s", name: "From" },
      endColumn: { id: "e", name: "To" },
    };
    expect(describeLocal("sprints", sprints)).toBe(
      "Sprints\nStart: From\nEnd: To",
    );
    expect(describeLocal("sprints", { ...sprints, endColumn: null })).toBe(
      "Sprints\nDays: From",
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

describe("describeConflict", () => {
  it("names the item, and what of it", () => {
    expect(
      describeConflict({ kind: "ticket", name: "Export", field: "title" }),
    ).toEqual({ name: "Export", detail: "Title of the ticket" });
    expect(
      describeConflict({ kind: "tag", name: "", field: "color" }).name,
    ).toBe("(untitled)");
  });

  it("tells the database of the tickets from the one of the chantiers", () => {
    const tickets = { name: "Chantiers", field: "tickets" };
    expect(
      describeConflict({ kind: "Notion database", ...tickets }).detail,
    ).toBe("Of the team's tickets");
    expect(
      describeConflict({
        kind: "Notion database",
        name: "Chantiers",
        field: "sprints",
      }).detail,
    ).toBe("Of the team's sprints");
  });

  it("names the Notion database for what it is, as each side can have another", () => {
    const conflict = { name: "Chantiers", field: "database" };
    expect(describeConflict({ kind: "Notion database", ...conflict })).toEqual({
      name: "Notion database",
      detail: "Of the team's chantiers",
    });
  });

  it("names a note by its day", () => {
    const day = "2026-12-22";
    expect(describeConflict({ kind: "note", name: day, field: day })).toEqual({
      name: "Tuesday, December 22, 2026",
      detail: "Your note",
    });
  });
});

describe("sideOwners", () => {
  it("tells who changed the item in the team, unless it's a note", () => {
    expect(sideOwners({ kind: "ticket" }, "Mona").team).toBe(
      "Your team, by Mona",
    );
    expect(sideOwners({ kind: "ticket" }, null).team).toBe("Your team");
    expect(sideOwners({ kind: "note" }, null)).toEqual({
      local: "On this computer",
      team: "Shared from another computer",
    });
  });
});
