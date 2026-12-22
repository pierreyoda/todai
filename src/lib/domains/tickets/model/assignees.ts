import type { Member } from "#domains/team";
import type { Ticket } from "./types";

/** Only the tickets of a member, or only those of nobody: `assignee` is then `null`. */
export type AssigneeFilter = Pick<Ticket, "assignee">;

export const isAssignedAs = (
  { assignee }: Pick<Ticket, "assignee">,
  filter: AssigneeFilter | null,
): boolean => filter === null || filter.assignee === assignee;

/** `filter` if it can be applied among `members`: not in a local workspace, nor by someone who isn't in the team. */
export const validFilter = (
  filter: AssigneeFilter | null,
  members: readonly Member[],
): AssigneeFilter | null => {
  if (!filter || members.length === 0) return null;
  const { assignee } = filter;
  return assignee === null || members.some(({ login }) => login === assignee)
    ? filter
    : null;
};
