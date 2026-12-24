import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import {
  anyOf,
  describeAdded,
  describeChanges,
  describeContinued,
  describeLeft,
  describeMoving,
  describeObstacle,
  describeStop,
  describeTeamsLeft,
  describeUnavailable,
} from "./messages";
import type { LinkedTicket, SyncScope } from "./types";

describe("describeObstacle", () => {
  it("tells which columns are gone", () => {
    const missing = (columns: string[]) =>
      describeObstacle({
        kind: "missingColumns",
        database: "Tickets",
        columns,
      });
    expect(missing(["Status"])).toBe(
      '"Status" is no longer in the Tickets database. Choose another column',
    );
    expect(missing(["Status", "Points"])).toBe(
      '"Status" and "Points" are no longer in the Tickets database. Choose other columns',
    );
  });

  it("tells that the database lost its relation to the sprints", () => {
    expect(describeObstacle({ kind: "noSprints", database: "Tickets" })).toBe(
      "The Tickets database has no relation to your sprints anymore. Tickets keep their last values",
    );
  });

  it("tells that the teams can't be read", () => {
    expect(
      describeObstacle({
        kind: "noTeams",
        database: "Tickets",
        column: "Teams",
      }),
    ).toBe(
      'todai can\'t read the teams of "Teams" in the Tickets database. Tickets keep their last values',
    );
  });

  it("tells that the database can't be read", () => {
    expect(describeObstacle({ kind: "noAccess", database: "Tickets" })).toBe(
      "todai can't read the Tickets database. Tickets keep their last values",
    );
  });
});

describe("describeTeamsLeft", () => {
  it.each([
    [{ deleted: 0, kept: 0 }, null],
    [
      { deleted: 1, kept: 0 },
      "1 ticket of other teams leaves this sprint, and is removed: nobody used it",
    ],
    [
      { deleted: 0, kept: 2 },
      "2 tickets of other teams leave this sprint, but are kept: you used them",
    ],
    [
      { deleted: 4, kept: 1 },
      "5 tickets of other teams leave this sprint. The one you used is kept",
    ],
  ])("%j", (left, text) => {
    expect(describeTeamsLeft(left)).toBe(text);
  });
});

describe("describeLeft", () => {
  it.each([
    [{ deleted: 0, kept: 0 }, null],
    [
      { deleted: 2, kept: 1 },
      "3 tickets left this chantier in Notion. The one you used was kept",
    ],
    [
      { deleted: 1, kept: 2 },
      "3 tickets left this chantier in Notion. The 2 you used were kept",
    ],
    [
      { deleted: 1, kept: 0 },
      "1 ticket left this chantier in Notion. It was removed, as nobody used it",
    ],
    [
      { deleted: 0, kept: 2 },
      "2 tickets left this chantier in Notion. They were kept, as you used them",
    ],
  ])("tells what became of %o", (left, expected) => {
    expect(describeLeft(left, "chantier")).toBe(expected);
  });

  it("names the sprint", () => {
    expect(describeLeft({ deleted: 2, kept: 1 }, "sprint")).toBe(
      "3 tickets left this sprint. The one you used was kept",
    );
  });
});

describe("describeContinued", () => {
  it("counts them", () => {
    expect(describeContinued(24)).toBe("24 tickets continue in a later sprint");
    expect(describeContinued(1)).toBe("1 ticket continues in a later sprint");
  });
});

describe("describeStop", () => {
  it("only tells about the tickets there are", () => {
    expect(
      describeStop({ deleted: 12, kept: 1, synced: 0 }, "chantier"),
    ).toEqual([
      "12 tickets that nobody used go away. They come back if you start again.",
      "1 ticket stays in the chantier, without following Notion anymore.",
    ]);
    expect(describeStop({ deleted: 1, kept: 0, synced: 0 }, "sprint")).toEqual([
      "1 ticket that nobody used goes away. It comes back if you start again.",
    ]);
    expect(describeStop({ deleted: 0, kept: 2, synced: 1 }, "sprint")).toEqual([
      "2 tickets stay in the sprint, without following Notion anymore.",
      "1 ticket stays synced, with another chantier or sprint.",
    ]);
    expect(
      describeStop({ deleted: 0, kept: 0, synced: 0 }, "chantier"),
    ).toEqual(["It has no synced ticket."]);
  });
});

describe("describeUnavailable", () => {
  it("counts them", () => {
    expect(describeUnavailable(2)).toBe(
      "2 tickets can't be read in Notion anymore",
    );
  });
});

describe("describeAdded", () => {
  it("counts the chantiers", () => {
    expect(describeAdded(80)).toBe(
      "80 chantiers will be added, in “From the sprints”",
    );
    expect(describeAdded(1)).toMatch(/^1 chantier will/);
  });
});

describe("describeMoving", () => {
  it("counts the tickets", () => {
    expect(describeMoving(1)).toBe("1 ticket moves here from another sprint");
    expect(describeMoving(3)).toMatch(/^3 tickets move here/);
  });
});

describe("describeChanges", () => {
  const chantier = (id: string) =>
    ({ kind: "chantier", id }) as unknown as SyncScope;
  const ticket: LinkedTicket = {
    id: "t" as UUID,
    title: "Mine",
    completed: true,
    chantierId: "c2" as UUID,
    pageId: "p",
    pageTitle: "Theirs",
    isPageFinished: false,
  };

  it("tells the new title, completion and chantier", () => {
    expect(describeChanges(ticket, chantier("c1"))).toEqual([
      "renamed “Theirs”",
      "becomes incomplete",
      "moves to this chantier",
    ]);
  });

  it("doesn't tell the chantier for a sprint, as each page has its own", () => {
    const sprint = { ...chantier("s1"), kind: "sprint" } as SyncScope;
    expect(describeChanges(ticket, sprint)).toEqual([
      "renamed “Theirs”",
      "becomes incomplete",
    ]);
  });

  it("tells nothing of what stays, as the title for an untitled page", () => {
    const same = { ...ticket, pageTitle: "", isPageFinished: true };
    expect(describeChanges(same, chantier("c2"))).toEqual([]);
  });
});

describe("anyOf", () => {
  it.each([
    [["PROD"], "PROD"],
    [["PREPROD", "PROD"], "PREPROD or PROD"],
    [["STABLE", "PREPROD", "PROD"], "STABLE, PREPROD or PROD"],
  ])("lists %j", (names, expected) => {
    expect(anyOf(names.map((name) => ({ name })))).toBe(expected);
  });
});
