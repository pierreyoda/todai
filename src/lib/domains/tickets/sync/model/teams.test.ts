import { describe, expect, it } from "vitest";
import {
  countOfTeam,
  countPicked,
  describeTeams,
  isEverythingPicked,
  isNothingPicked,
  PICK_NOTHING,
  pickEverything,
  suggestedPick,
  togglePick,
  toSprintTeams,
} from "./teams";
import type { SprintTeamChoices, SprintTeams } from "./types";

const column = { id: "tM", name: "Teams" };
const choices: SprintTeamChoices = {
  columns: [column],
  column,
  teams: [
    { id: "b", name: "Team B", isMine: true },
    { id: "a", name: "Team A", isMine: false },
  ],
  groups: [
    { teamIds: [], isMine: false, count: 4 },
    { teamIds: [], isMine: true, count: 1 },
    { teamIds: ["a"], isMine: false, count: 10 },
    { teamIds: ["a", "b"], isMine: false, count: 2 },
    { teamIds: ["b"], isMine: false, count: 20 },
  ],
  suggested: ["b"],
  suggestsWithoutTeam: false,
};
const { groups } = choices;

describe("the count of the tickets", () => {
  it("counts a ticket with two teams for both, but only once in all", () => {
    expect(countOfTeam(groups, "a")).toBe(12);
    expect(countOfTeam(groups, "b")).toBe(22);
    expect(countOfTeam(groups, null)).toBe(5);
    expect(countPicked(groups, pickEverything(choices))).toEqual({
      picked: 37,
      all: 37,
    });
  });

  it("always has those of the user", () => {
    expect(countPicked(groups, suggestedPick(choices)).picked).toBe(23);
    expect(countPicked(groups, PICK_NOTHING).picked).toBe(1);
  });
});

describe("the picked teams", () => {
  it("can be changed one at a time", () => {
    const first = suggestedPick(choices);
    const none = togglePick(first, "b");
    expect(isNothingPicked(none)).toBe(true);
    expect(isNothingPicked(togglePick(none, null))).toBe(false);
    const all = togglePick(togglePick(first, "a"), null);
    expect(isEverythingPicked(choices, all)).toBe(true);
    expect(isEverythingPicked(choices, first)).toBe(false);
    // What it's from doesn't change
    expect([...first.teamIds]).toEqual(["b"]);
  });

  it("are saved with their names, or as all of them", () => {
    expect(toSprintTeams(choices, suggestedPick(choices))).toEqual({
      column,
      picked: [{ id: "b", name: "Team B" }],
      withoutTeam: false,
    });
    expect(toSprintTeams(choices, pickEverything(choices))).toEqual({
      column,
      picked: null,
      withoutTeam: true,
    });
    const without = { ...PICK_NOTHING, withoutTeam: true };
    expect(toSprintTeams({ ...choices, teams: [] }, without)?.picked).toEqual(
      [],
    );
    expect(
      toSprintTeams({ ...choices, column: null }, PICK_NOTHING),
    ).toBeNull();
  });
});

describe("describeTeams", () => {
  const teams = (names: string[] | null, withoutTeam = false): SprintTeams => ({
    column,
    picked: names?.map((name) => ({ id: name, name })) ?? null,
    withoutTeam,
  });
  it.each([
    [null, "All the teams"],
    [teams(null, true), "All the teams"],
    [teams(null), "All the teams, without the tickets that have none"],
    [teams(["Team B", "Team A"]), "Team A and Team B"],
    [teams(["Team A"], true), "Team A and tickets without a team"],
    [teams([], true), "Tickets without a team"],
    [teams([""]), "Untitled"],
  ])("%j: %s", (picked, text) => {
    expect(describeTeams(picked)).toBe(text);
  });
});
