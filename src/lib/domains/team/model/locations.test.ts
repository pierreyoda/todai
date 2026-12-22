import { describe, expect, it } from "vitest";
import { folderPath, locationIn, locationUrl, teamIn } from "./locations";
import type { TeamRepository } from "./types";

const repository: TeamRepository = {
  owner: "acme",
  name: "tickets",
  branch: "teams/main",
  isInternal: false,
  canWrite: true,
  teams: [{ folder: "shared/todai", name: "Core" }],
  hasMore: false,
};

describe("folderPath", () => {
  it("ignores the spaces and slashes around it", () => {
    expect(folderPath(" /shared/todai/ ")).toBe("shared/todai");
    expect(folderPath("/")).toBe("");
  });
});

describe("locationUrl", () => {
  it("leads to the folder, on its branch", () => {
    expect(locationUrl(locationIn(repository, "/shared/my folder"))).toBe(
      "https://github.com/acme/tickets/tree/teams/main/shared/my%20folder",
    );
  });

  it("leads to the root of the repository without a folder", () => {
    expect(locationUrl(locationIn(repository, ""))).toBe(
      "https://github.com/acme/tickets/tree/teams/main",
    );
  });
});

describe("teamIn", () => {
  it("finds the team of a folder, however it's typed", () => {
    expect(teamIn(repository, "shared/todai/")?.name).toBe("Core");
    expect(teamIn(repository, "shared")).toBeUndefined();
  });
});
