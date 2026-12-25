import type { UUID } from "node:crypto";
import { createFindHolders } from "./holders";
import type { PeopleTickets, TeamPerson } from "./types";

/** What the drawing of the team tells of a chantier. */
export type TeamChantier = {
  id: UUID;
  name: string;
  isDismissed: boolean;
  /** How far it is as a whole. */
  percent: number;
};

/** Which tickets it's about: those of the sprint, or those of the chantiers. */
export type Scope = "sprint" | "chantiers";

/** Tickets that someone has, or that are in a chantier. */
type Count = { tickets: number; completed: number };

export type PersonInTeam = TeamPerson & Count & { chantierNames: string[] };

/** `others` stands for those that aren't drawn on their own. */
export type ChantierInTeam = Count & {
  key: UUID | typeof OTHERS;
  name: string;
  percent: number | undefined;
  /** How many it stands for. */
  chantiers: number;
  /** Only those who are drawn. */
  people: TeamPerson[];
};

export type LineInTeam = Count & {
  personId: string;
  chantierKey: ChantierInTeam["key"];
};

export type TeamAtWork = {
  people: PersonInTeam[];
  chantiers: ChantierInTeam[];
  lines: LineInTeam[];
  /** Of everyone in the team, drawn or not. */
  total: {
    people: number;
    tickets: number;
    chantiers: number;
    /** Tickets that no line shows. */
    withoutChantier: number;
  };
};

const OTHERS = "others";
/** More of them can't be read. */
const MAX_PEOPLE = 12;
const MAX_CHANTIERS = 8;

const add = (to: Count, { count, state }: PeopleTickets) => {
  to.tickets += count;
  if (state === "completed") to.completed += count;
};
const entryOf = <Key, Value>(
  map: Map<Key, Value>,
  key: Key,
  create: () => Value,
): Value => {
  const value = map.get(key) ?? create();
  map.set(key, value);
  return value;
};

/** Who does what among `tickets`: only what fits in a drawing, and how much there is in all. */
export const teamAtWork = (
  tickets: readonly PeopleTickets[],
  people: readonly TeamPerson[],
  chantiers: readonly TeamChantier[],
  { scope, hasTeam }: { scope: Scope; hasTeam: boolean },
): TeamAtWork => {
  const findHolders = createFindHolders(people, hasTeam);
  const byId = new Map(chantiers.map((chantier) => [chantier.id, chantier]));
  const drawn = new Set(people.slice(0, MAX_PEOPLE).map(({ id }) => id));

  // First by chantier, whatever it is, with who of those who are drawn has its tickets
  type Work = { count: Count; byPerson: Map<string, Count> };
  const none = (): Count => ({ tickets: 0, completed: 0 });
  const works = new Map<UUID, Work>();
  const counts = new Map([...drawn].map((id) => [id, none()]));
  const total = { people: people.length, tickets: 0, withoutChantier: 0 };
  const allChantiers = new Set<UUID>();
  for (const alike of tickets) {
    const chantier = alike.chantierId ? byId.get(alike.chantierId) : undefined;
    if (scope === "sprint" ? !alike.isInSprint : !chantier) continue;
    const holders = findHolders(alike);
    if (typeof holders === "string") continue;
    total.tickets += alike.count;
    if (chantier) allChantiers.add(chantier.id);
    else total.withoutChantier += alike.count;

    const drawnHolders = holders.filter(({ id }) => drawn.has(id));
    for (const { id } of drawnHolders) add(entryOf(counts, id, none), alike);
    if (!chantier || drawnHolders.length === 0) continue;
    const work = entryOf(works, chantier.id, () => ({
      count: none(),
      byPerson: new Map(),
    }));
    add(work.count, alike);
    for (const { id } of drawnHolders)
      add(entryOf(work.byPerson, id, none), alike);
  }

  const isShown = ([id]: [UUID, Work]) => !byId.get(id)?.isDismissed;
  const sorted = [...works].sort(
    ([, a], [, b]) => b.count.tickets - a.count.tickets,
  );
  const biggest = new Set(
    sorted
      .filter(isShown)
      .slice(0, MAX_CHANTIERS)
      .map(([id]) => id),
  );
  /** In the order of the chantiers rather than of their tickets: they don't move when a ticket is completed. */
  const alone = chantiers.filter(({ id }) => biggest.has(id));
  const others = sorted.filter(([id]) => !biggest.has(id));

  const lines: LineInTeam[] = [];
  const draw = (
    { key, name, percent }: Pick<ChantierInTeam, "key" | "name" | "percent">,
    some: readonly Work[],
  ): ChantierInTeam => {
    const count = none();
    const byPerson = new Map<string, Count>();
    const sum = (to: Count, of: Count) => {
      to.tickets += of.tickets;
      to.completed += of.completed;
    };
    for (const work of some) {
      sum(count, work.count);
      for (const [id, theirs] of work.byPerson)
        sum(entryOf(byPerson, id, none), theirs);
    }
    for (const [personId, theirs] of byPerson)
      lines.push({ personId, chantierKey: key, ...theirs });
    return {
      key,
      name,
      percent,
      ...count,
      chantiers: some.length,
      people: people.filter(({ id }) => byPerson.has(id)),
    };
  };
  const groups = alone.map(({ id, name, percent }) => {
    const work = works.get(id);
    return draw({ key: id, name, percent }, work ? [work] : []);
  });
  if (others.length > 0)
    groups.push(
      draw(
        { key: OTHERS, name: "Other chantiers", percent: undefined },
        others.map(([, work]) => work),
      ),
    );

  const namesOf = (personId: string) =>
    groups
      .filter((group) => group.people.some(({ id }) => id === personId))
      .map(({ name }) => name);
  return {
    people: people
      .filter(({ id }) => drawn.has(id))
      .map((person) => ({
        ...person,
        ...(counts.get(person.id) ?? none()),
        chantierNames: namesOf(person.id),
      })),
    chantiers: groups,
    lines,
    total: { ...total, chantiers: allChantiers.size },
  };
};

/** How many lights show `completed` tickets on a line: more would hide it. */
const MAX_LIGHTS = 5;
export const lightsOf = ({ completed }: Pick<Count, "completed">): number =>
  Math.min(completed, MAX_LIGHTS);
