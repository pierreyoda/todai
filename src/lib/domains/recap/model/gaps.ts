import type { Sprint } from "#domains/planning";
import { totalOf } from "./recap";
import type { Recap } from "./types";

/** Why there's nothing to show. */
export type RecapGap =
  /** Nobody is picked. */
  | "people"
  /** Nobody can be known: the workspace has no synced ticket. */
  | "syncedTickets"
  | "sprint"
  /** The tickets of the sprint are only in Notion. */
  | "sprintSync"
  /** The workspace isn't connected to Notion, to ask it. */
  | "connection"
  /** Nothing tells who has a ticket in Notion. */
  | "peopleColumn";

/** What's missing first for Team Recap to show something, if anything. */
export const findGap = ({
  sprint,
  recap,
  hasSynced,
  isConnected,
  hasPeopleColumn,
}: {
  sprint: Pick<Sprint, "notion" | "syncTickets"> | undefined;
  recap: Recap;
  /** Whether the workspace has a synced ticket. */
  hasSynced: boolean;
  /** Whether it's connected to Notion. */
  isConnected: boolean;
  /** Whether the database of the tickets has a column that tells who has them. */
  hasPeopleColumn: boolean;
}): RecapGap | null => {
  const { columns, total, outside, unknown } = recap;
  const people = columns.filter(({ person }) => person);
  if (people.length === 0) return "people";
  const shown = totalOf(total.counts);
  if (shown + outside + unknown === 0) {
    if (!hasSynced) return "syncedTickets";
    if (!sprint) return "sprint";
    if (sprint.notion?.isAvailable && !sprint.syncTickets)
      return isConnected ? "sprintSync" : "connection";
    return null;
  }
  if (shown === 0 && unknown > 0 && !isConnected) return "connection";
  const isKnown = outside > 0 || people.some(({ tickets }) => tickets.length);
  return hasPeopleColumn || isKnown || !hasSynced ? null : "peopleColumn";
};
