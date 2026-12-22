import type { TeamLocation, TeamRepository } from "./types";

/** The path of a folder as typed by the user, without the slashes around it: empty for the root of the repository. */
export const folderPath = (typed: string): string =>
  typed.trim().replace(/^\/+|\/+$/g, "");

/** The page of the team folder on GitHub. */
export const locationUrl = ({
  owner,
  name,
  branch,
  folder,
}: TeamLocation): string => {
  const path = [owner, name, "tree", ...branch.split("/")];
  if (folder) path.push(...folder.split("/"));
  return `https://github.com/${path.map(encodeURIComponent).join("/")}`;
};

/** The folder `folder` of `repository`, as typed by the user. */
export const locationIn = (
  { owner, name, branch }: TeamRepository,
  folder: string,
): TeamLocation => ({
  kind: "github",
  owner,
  name,
  branch,
  folder: folderPath(folder),
});

/** The team already in the folder `folder` of `repository`, as typed by the user, if any. */
export const teamIn = (
  repository: TeamRepository,
  folder: string,
): TeamRepository["teams"][number] | undefined =>
  repository.teams.find((team) => team.folder === folderPath(folder));
