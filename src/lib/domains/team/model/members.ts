import type { Member, SharedScope, Team } from "./types";

/** How `member` is called: by their GitHub username if they have no name there. */
export const memberName = ({
  name,
  login,
}: Pick<Member, "name" | "login">): string => name?.trim() || login;

/** Up to two letters standing for `name`, in its avatar. */
export const initials = (name: string): string => {
  const words = name.split(/[\s_-]+/).filter((word) => word !== "");
  const first = [...(words[0] ?? "?")][0] ?? "?";
  const last = words.length > 1 ? ([...(words.at(-1) ?? "")][0] ?? "") : "";
  return `${first}${last}`.toUpperCase();
};

/** By name, the user `me` first. */
export const sortedMembers = (
  members: readonly Member[],
  me: string | undefined,
): Member[] =>
  members.toSorted(
    (a, b) =>
      Number(b.login === me) - Number(a.login === me) ||
      memberName(a).localeCompare(memberName(b), "en"),
  );

/**
 * The account a workspace is now connected to with GitHub, if it's not the one its team knows the user by: nothing is
 * synchronized until they confirm it. `connected` is `null` if there's none anymore.
 */
export const accountChange = (
  team: Pick<Team, "login"> | null | undefined,
  workspace: { githubLogin?: string | null } | null | undefined,
): { linked: string; connected: string | null } | undefined => {
  if (!team || !workspace) return undefined;
  const connected = workspace.githubLogin ?? null;
  if (connected?.toLowerCase() === team.login) return undefined;
  return { linked: team.login, connected };
};

const count = (value: number, word: string) =>
  `${value.toLocaleString("en-US")} ${word}${value === 1 ? "" : "s"}`;

/** What the first push shares, e.g. "12 tickets, 1 sprint and 3 tags": always its tickets, even without any. */
export const describeScope = (scope: SharedScope): string => {
  const parts = [
    count(scope.tickets, "ticket"),
    ...(
      [
        [scope.sprints, "sprint"],
        [scope.chantiers, "chantier"],
        [scope.tags, "tag"],
      ] as const
    )
      .filter(([value]) => value > 0)
      .map(([value, word]) => count(value, word)),
  ];
  const last = parts.pop() ?? "";
  return parts.length > 0 ? `${parts.join(", ")} and ${last}` : last;
};
