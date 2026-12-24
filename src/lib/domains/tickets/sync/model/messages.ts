import { FROM_SPRINTS } from "#domains/planning";
import type {
  Departures,
  LinkedTicket,
  SyncObstacle,
  SyncScope,
  SyncStop,
} from "./types";

/** E.g. "3 tickets". */
export const countTickets = (count: number): string =>
  `${count} ${count === 1 ? "ticket" : "tickets"}`;

/** E.g. "80 chantiers". */
const countChantiers = (count: number): string =>
  `${count} ${count === 1 ? "chantier" : "chantiers"}`;

/** The chantiers that the start of a sprint adds. */
export const describeAdded = (count: number): string =>
  `${countChantiers(count)} will be added, in “${FROM_SPRINTS}”`;

/** The tickets that go to a sprint, from another one in todai. */
export const describeMoving = (count: number): string =>
  `${countTickets(count)} ${count === 1 ? "moves" : "move"} here from another sprint`;

const titleOf = (database: string): string => database || "Untitled";

/** E.g. `"Status" and "Points"`. */
const quoted = (names: readonly string[]): string => {
  const all = names.map((name) => `"${name}"`);
  const last = all.pop() ?? "";
  return all.length > 0 ? `${all.join(", ")} and ${last}` : last;
};

/** Why the database of the tickets can't be used, and what to do. */
export const describeObstacle = (obstacle: SyncObstacle): string => {
  const database = titleOf(obstacle.database);
  if (obstacle.kind === "noAccess")
    return `todai can't read the ${database} database. Tickets keep their last values`;
  if (obstacle.kind === "noSprints")
    return `The ${database} database has no relation to your sprints anymore. Tickets keep their last values`;
  if (obstacle.kind === "noTeams")
    return `todai can't read the teams of "${obstacle.column}" in the ${database} database. Tickets keep their last values`;
  const isOne = obstacle.columns.length === 1;
  return `${quoted(obstacle.columns)} ${isOne ? "is" : "are"} no longer in the ${database} database. Choose ${
    isOne ? "another column" : "other columns"
  }`;
};

/** What became of the tickets that left a chantier or a sprint in Notion: `null` if none did. */
export const describeLeft = (
  { deleted, kept }: Departures,
  kind: SyncScope["kind"],
): string | null => {
  const count = deleted + kept;
  if (count === 0) return null;
  // The teams of a sprint can also have changed in todai
  const where = kind === "sprint" ? "this sprint" : "this chantier in Notion";
  const left = `${countTickets(count)} left ${where}`;
  if (kept === 0)
    return `${left}. ${count === 1 ? "It was" : "They were"} removed, as nobody used ${count === 1 ? "it" : "them"}`;
  if (deleted === 0)
    return `${left}. ${count === 1 ? "It was" : "They were"} kept, as you used ${count === 1 ? "it" : "them"}`;
  return `${left}. ${kept === 1 ? "The one you used was" : `The ${kept} you used were`} kept`;
};

/** What other teams for a synced sprint do to its current tickets: `null` if they all stay. */
export const describeTeamsLeft = ({
  deleted,
  kept,
}: Departures): string | null => {
  const count = deleted + kept;
  if (count === 0) return null;
  const left = `${countTickets(count)} of other teams ${count === 1 ? "leaves" : "leave"} this sprint`;
  if (kept === 0)
    return `${left}, and ${count === 1 ? "is" : "are"} removed: nobody used ${count === 1 ? "it" : "them"}`;
  if (deleted === 0)
    return `${left}, but ${count === 1 ? "is" : "are"} kept: you used ${count === 1 ? "it" : "them"}`;
  return `${left}. ${kept === 1 ? "The one you used is" : `The ${kept} you used are`} kept`;
};

/** Those that Notion doesn't give anymore. */
export const describeUnavailable = (count: number): string =>
  `${countTickets(count)} can't be read in Notion anymore`;

/** The tickets of a sprint that ended which Notion has in a later one: fewer are left in it then. */
export const describeContinued = (count: number): string =>
  `${countTickets(count)} ${count === 1 ? "continues" : "continue"} in a later sprint`;

/** Where the tickets of a sprint are refreshed once it's over. */
export const SPRINT_OVER =
  "This sprint ended: its tickets don't refresh on their own anymore";

/** What a stop does to the synced tickets of a chantier or of a sprint. */
export const describeStop = (
  { deleted, kept, synced }: SyncStop,
  kind: SyncScope["kind"],
): string[] => [
  ...(deleted > 0
    ? [
        `${countTickets(deleted)} that nobody used ${deleted === 1 ? "goes" : "go"} away. ${
          deleted === 1 ? "It comes" : "They come"
        } back if you start again.`,
      ]
    : []),
  ...(kept > 0
    ? [
        `${countTickets(kept)} ${kept === 1 ? "stays" : "stay"} in the ${kind}, without following Notion anymore.`,
      ]
    : []),
  ...(synced > 0
    ? [
        `${countTickets(synced)} ${synced === 1 ? "stays" : "stay"} synced, with another chantier or sprint.`,
      ]
    : []),
  ...(deleted + kept + synced === 0 ? ["It has no synced ticket."] : []),
];

/** What changes of `ticket` if it becomes the one of its page, synced with `scope`. */
export const describeChanges = (
  ticket: LinkedTicket,
  scope: SyncScope,
): string[] => {
  const { title, completed, pageTitle, isPageFinished } = ticket;
  const changes: string[] = [];
  // An untitled page leaves the title as it is
  if (pageTitle && pageTitle !== title) changes.push(`renamed “${pageTitle}”`);
  if (completed && !isPageFinished) changes.push("becomes incomplete");
  if (!completed && isPageFinished) changes.push("becomes complete");
  if (
    scope.kind === "chantier" &&
    ticket.chantierId &&
    ticket.chantierId !== scope.id
  )
    changes.push("moves to this chantier");
  return changes;
};

const alternatives = new Intl.ListFormat("en-GB", { type: "disjunction" });

/** "STABLE, PREPROD or PROD": the names of these options. */
export const anyOf = (options: readonly { name: string }[]): string =>
  alternatives.format(options.map(({ name }) => name));
