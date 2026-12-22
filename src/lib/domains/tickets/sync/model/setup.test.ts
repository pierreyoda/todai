import { describe, expect, it } from "vitest";
import { pickedTickets, suggestedFinished } from "./setup";
import type { TicketColumns } from "./types";

const columns: TicketColumns = {
  title: "Tickets",
  chantier: [{ id: "c", name: "Chantiers" }],
  status: [
    {
      id: "s",
      name: "Status",
      options: [
        { id: "todo", name: "To do", color: "gray" },
        { id: "done", name: "Released", color: "green" },
      ],
      suggestedFinished: ["done"],
    },
  ],
  people: [{ id: "p", name: "Assignee" }],
  weight: [],
  pullRequests: [{ id: "pr", name: "Pull Requests" }],
  suggested: {
    chantier: "c",
    status: "s",
    people: "p",
    weight: null,
    pullRequests: "pr",
  },
};
const picked = { ...columns.suggested, finishedIds: ["done"] };

describe("pickedTickets", () => {
  it("gives the setup, with the names of what's picked", () => {
    expect(pickedTickets("ds", columns, picked)).toEqual({
      dataSourceId: "ds",
      title: "Tickets",
      chantierColumn: { id: "c", name: "Chantiers" },
      statusColumn: { id: "s", name: "Status" },
      peopleColumn: { id: "p", name: "Assignee" },
      weightColumn: null,
      pullRequestColumn: { id: "pr", name: "Pull Requests" },
      finishedOptions: [{ id: "done", name: "Released" }],
    });
  });

  it("needs the relation, a status column and a finished status", () => {
    for (const missing of [
      { chantier: null },
      { status: null },
      { finishedIds: [] },
      { finishedIds: ["gone"] },
    ])
      expect(
        pickedTickets("ds", columns, { ...picked, ...missing }),
      ).toBeNull();
  });
});

describe("suggestedFinished", () => {
  it("is of the status column, if there's one", () => {
    expect(suggestedFinished(columns, "s")).toEqual(["done"]);
    expect(suggestedFinished(columns, null)).toEqual([]);
  });
});
