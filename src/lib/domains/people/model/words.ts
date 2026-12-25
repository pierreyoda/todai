import type { ChantierInTeam, PersonInTeam, TeamAtWork } from "./constellation";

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

/** What someone does, next to their name. `where` ends what's counted: e.g. " in Sprint 24". */
export const describePerson = (
  { tickets, completed, chantierNames }: PersonInTeam,
  where: string,
): string =>
  [
    `${plural(tickets, "ticket")}${where}`,
    completed > 0 && `${completed} completed`,
    chantierNames.length > 0 && some(chantierNames, 3),
  ]
    .filter(Boolean)
    .join(" · ");

/** Who does a chantier, next to its name. */
export const describeChantier = (
  { chantiers, people, tickets, percent }: ChantierInTeam,
  where: string,
): string =>
  [
    percent === undefined && plural(chantiers, "chantier"),
    plural(people.length, "person", "people"),
    `${plural(tickets, "ticket")}${where}`,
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
    total.withoutChantier > 0 && `${total.withoutChantier} without a chantier`,
    hidden > 0 &&
      `${plural(hidden, "more person isn't", "more people aren't")} shown`,
  ]
    .filter(Boolean)
    .join(" · ");
};
