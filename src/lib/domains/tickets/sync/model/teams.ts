import type { SprintTeamChoices, SprintTeams, TicketGroup } from "./types";

/** The teams picked for a sprint: the IDs of their pages. */
export type TeamPick = {
  readonly teamIds: ReadonlySet<string>;
  readonly withoutTeam: boolean;
};

/** What's picked first. */
export const suggestedPick = ({
  suggested,
  suggestsWithoutTeam,
}: SprintTeamChoices): TeamPick => ({
  teamIds: new Set(suggested),
  withoutTeam: suggestsWithoutTeam,
});

export const isNothingPicked = ({ teamIds, withoutTeam }: TeamPick): boolean =>
  teamIds.size === 0 && !withoutTeam;

/** Whether no ticket is left out. */
export const isEverythingPicked = (
  { teams }: SprintTeamChoices,
  { teamIds, withoutTeam }: TeamPick,
): boolean => withoutTeam && teams.every(({ id }) => teamIds.has(id));

export const pickEverything = ({ teams }: SprintTeamChoices): TeamPick => ({
  teamIds: new Set(teams.map(({ id }) => id)),
  withoutTeam: true,
});

export const PICK_NOTHING: TeamPick = {
  teamIds: new Set(),
  withoutTeam: false,
};

/** Picks the team `id`, or not anymore: `null` for the tickets without a team. */
export const togglePick = (pick: TeamPick, id: string | null): TeamPick => {
  if (id === null) return { ...pick, withoutTeam: !pick.withoutTeam };
  const teamIds = new Set(pick.teamIds);
  if (!teamIds.delete(id)) teamIds.add(id);
  return { ...pick, teamIds };
};

const sum = (groups: readonly TicketGroup[]): number =>
  groups.reduce((total, { count }) => total + count, 0);

/** How many tickets the team `id` has: `null` for those without a team. One with two teams counts for both. */
export const countOfTeam = (
  groups: readonly TicketGroup[],
  id: string | null,
): number =>
  sum(
    groups.filter(({ teamIds }) =>
      id === null ? teamIds.length === 0 : teamIds.includes(id),
    ),
  );

/** How many tickets are synced with `pick`, with those of the user, out of how many. */
export const countPicked = (
  groups: readonly TicketGroup[],
  pick: TeamPick,
): { picked: number; all: number } => ({
  picked: sum(
    groups.filter(
      ({ teamIds, isMine }) =>
        isMine ||
        (teamIds.length === 0
          ? pick.withoutTeam
          : teamIds.some((id) => pick.teamIds.has(id))),
    ),
  ),
  all: sum(groups),
});

/** As it's saved with the sprint: `null` if Notion has no teams to pick. All of them include the later ones. */
export const toSprintTeams = (
  { column, teams }: SprintTeamChoices,
  pick: TeamPick,
): SprintTeams | null => {
  if (!column) return null;
  const picked = teams.filter(({ id }) => pick.teamIds.has(id));
  const areAll = teams.length > 0 && picked.length === teams.length;
  return {
    column,
    picked: areAll ? null : picked.map(({ id, name }) => ({ id, name })),
    withoutTeam: pick.withoutTeam,
  };
};

/** Whose tickets a sprint has: `null` for all of them. */
export const describeTeams = (teams: SprintTeams | null): string => {
  if (!teams || (!teams.picked && teams.withoutTeam)) return "All the teams";
  if (!teams.picked) return "All the teams, without the tickets that have none";
  const names = teams.picked.map(({ name }) => name || "Untitled");
  names.sort((a, b) => a.localeCompare(b));
  if (teams.withoutTeam) names.push("tickets without a team");
  const last = names.pop() ?? "No team";
  const text = names.length > 0 ? `${names.join(", ")} and ${last}` : last;
  return text.charAt(0).toUpperCase() + text.slice(1);
};
