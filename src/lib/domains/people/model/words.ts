import type { ChantierInTeam, PersonInTeam, TeamAtWork } from "./constellation";
import type { PeopleGroup } from "./groups";

/** E.g. "1 ticket", "3 tickets". */
export const plural = (count: number, one: string, many = `${one}s`): string =>
  `${count} ${count === 1 ? one : many}`;

/** E.g. "4 of 6 linked to GitHub · 1 to confirm". */
export const describeLinks = (
  people: readonly { githubLogin: string | null }[],
  suggested: number,
): string => {
  const linked = people.filter(({ githubLogin }) => githubLogin).length;
  return [
    `${linked} of ${people.length} linked to GitHub`,
    suggested > 0 && `${suggested} to confirm`,
  ]
    .filter(Boolean)
    .join(" · ");
};

/** The first `max` of `names`, and how many others there are: e.g. "Harbor map, Crane planning +2". */
const some = (names: readonly string[], max: number): string => {
  const others = names.length - max;
  return names.slice(0, max).join(", ") + (others > 0 ? ` +${others}` : "");
};

/** As the end of what's counted, e.g. ", 1 cancelled": nothing without any. */
export const alsoCancelled = (cancelled: number): string =>
  cancelled > 0 ? `, ${cancelled} cancelled` : "";

/** What someone does, next to their name. `where` ends what's counted: e.g. " in Sprint 24". */
export const describePerson = (
  { tickets, completed, cancelled, chantierNames }: PersonInTeam,
  where: string,
): string =>
  [
    `${plural(tickets, "ticket")}${where}`,
    completed > 0 && `${completed} completed`,
    cancelled > 0 && `${cancelled} cancelled`,
    chantierNames.length > 0 && some(chantierNames, 3),
  ]
    .filter(Boolean)
    .join(" · ");

/** Who does a chantier, next to its name. */
export const describeChantier = (
  { chantiers, people, tickets, cancelled, percent }: ChantierInTeam,
  where: string,
): string =>
  [
    percent === undefined && plural(chantiers, "chantier"),
    plural(people.length, "person", "people"),
    `${plural(tickets, "ticket")}${where}`,
    cancelled > 0 && `${cancelled} cancelled`,
    percent !== undefined && `${percent}% completed`,
  ]
    .filter(Boolean)
    .join(" · ");

/** What everyone does, and what the drawing doesn't show of it. */
export const describeTeam = (
  { people, total }: TeamAtWork,
  where: string,
): string => {
  const hidden = total.people - people.length;
  return [
    `${plural(total.people, "person", "people")} on ${plural(total.chantiers, "chantier")}`,
    `${plural(total.tickets, "ticket")}${where}`,
    total.cancelled > 0 && `${total.cancelled} cancelled`,
    total.withoutChantier > 0 && `${total.withoutChantier} without a chantier`,
    hidden > 0 &&
      `${plural(hidden, "more person isn't", "more people aren't")} shown`,
  ]
    .filter(Boolean)
    .join(" · ");
};

/** E.g. "Nora, Milo and Zoe". */
export const nameList = (names: readonly string[]): string =>
  names.length < 2
    ? names.join("")
    : `${names.slice(0, -1).join(", ")} and ${names.at(-1)}`;

/** How far the tickets of those who are pressed are, e.g. "Zoe: 33% completed, 1 of 3 tickets". */
export const describeTotal = ({
  names,
  percent,
  completedCount,
  cancelledCount,
  count,
}: {
  names: string;
  percent: number;
  completedCount: number;
  cancelledCount: number;
  count: number;
}): string => {
  if (count > 0)
    return `${names}: ${percent}% completed, ${completedCount} of ${plural(count, "ticket")}${alsoCancelled(cancelledCount)}`;
  return cancelledCount > 0
    ? `${names}: ${plural(cancelledCount, "cancelled ticket")}`
    : `${names}: no ticket here`;
};

/** That no ticket is of `groups`, e.g. "Zoe has no ticket here". */
export const describeAbsence = (
  groups: readonly Pick<PeopleGroup, "name" | "person">[],
): string => {
  const names = nameList(groups.map(({ name }) => name));
  if (groups.some(({ person }) => !person))
    return `No ticket here for “${names}”`;
  const isOne = groups.length === 1 && names !== "You";
  return `${names} ${isOne ? "has" : "have"} no ticket here`;
};
