import type { Holders } from "./holders";
import { shortNames } from "./names";
import type { PeopleTickets, TeamPerson } from "./types";

/** The user, whatever their ID: also when they're not one of the people of the team. */
export const ME = "me";
/** The tickets that nobody of the team has, last. */
const NOBODY_IN_TEAM = [
  { key: "others", name: "Others" },
  { key: "nobody", name: "Nobody" },
  { key: "unknown", name: "Not known yet" },
] as const;

/** `ME`, the ID of someone else, or why nobody of the team has a ticket: what can be pressed in the row of people. */
export type GroupKey = string;

const keyOf = ({ id, isMe }: Pick<TeamPerson, "id" | "isMe">): GroupKey =>
  isMe ? ME : id;

/** In which groups the tickets of `holders` are. */
export const keysOf = (
  holders: Holders<Pick<TeamPerson, "id" | "isMe">>,
): GroupKey[] => (typeof holders === "string" ? [holders] : holders.map(keyOf));

/** The tickets of someone, among those of a page. */
export type PeopleGroup = {
  key: GroupKey;
  /** `null` for those of nobody in the team. */
  person: TeamPerson | null;
  /** E.g. their first name. */
  name: string;
  /** Without the cancelled ones. */
  count: number;
  completedCount: number;
  cancelledCount: number;
  /** How far they are, by weight. */
  percent: number;
};

/** Tickets to put in groups: `weight` is that of each one. */
export type Counted = {
  keys: readonly GroupKey[];
  count: number;
  weight: number;
  state: PeopleTickets["state"];
};

/** Rounded down: 100 only once all are completed. */
const percentOf = (part: number, whole: number): number =>
  whole > 0 ? Math.floor((part * 100) / whole) : 0;

/** How far those of `tickets` that are in one of the groups `keys` are, together. */
export const totalOf = (
  tickets: readonly Counted[],
  isIn: (keys: readonly GroupKey[]) => boolean,
): Pick<
  PeopleGroup,
  "count" | "completedCount" | "cancelledCount" | "percent"
> => {
  const total = {
    count: 0,
    completedCount: 0,
    cancelledCount: 0,
    weight: 0,
    completedWeight: 0,
  };
  for (const { keys, count, weight, state } of tickets) {
    if (!isIn(keys)) continue;
    if (state === "cancelled") {
      total.cancelledCount += count;
      continue;
    }
    total.count += count;
    total.weight += count * weight;
    if (state !== "completed") continue;
    total.completedCount += count;
    total.completedWeight += count * weight;
  }
  const { completedWeight, weight, ...counts } = total;
  return {
    ...counts,
    percent: percentOf(completedWeight, weight),
  };
};

/** The groups to choose from, in the order of `people`: those with some of `tickets`, and those that are `pressed`. */
export const groupsOf = (
  tickets: readonly Counted[],
  people: readonly TeamPerson[],
  pressed: ReadonlySet<GroupKey>,
): PeopleGroup[] => {
  const byKey = new Map<GroupKey, Counted[]>();
  for (const alike of tickets) {
    for (const key of alike.keys) {
      const theirs = byKey.get(key);
      if (theirs) theirs.push(alike);
      else byKey.set(key, [alike]);
    }
  }
  const names = shortNames(people);
  return [
    ...people.map((person) => ({
      key: keyOf(person),
      person,
      name: names.get(person.id) ?? person.name,
    })),
    ...NOBODY_IN_TEAM.map((group) => ({ ...group, person: null })),
  ]
    .filter(({ key }) => byKey.has(key) || pressed.has(key))
    .map((group) => ({
      ...group,
      ...totalOf(byKey.get(group.key) ?? [], () => true),
    }));
};

/** Those of `keys` that can still be pressed: not someone who was removed from the team since. */
export const validKeys = (
  keys: readonly GroupKey[],
  people: readonly TeamPerson[],
): GroupKey[] => {
  const valid = new Set<GroupKey>([
    ME,
    ...people.map(keyOf),
    ...NOBODY_IN_TEAM.map(({ key }) => key),
  ]);
  return keys.filter((key) => valid.has(key));
};

/** `people`, after the user if they aren't one of them: what they have never is lost among the others'. */
export const withUser = (
  people: readonly TeamPerson[],
  user: {
    id: string | undefined;
    name: string | undefined;
    login: string | null;
  },
): TeamPerson[] => {
  if (people.some(({ isMe }) => isMe)) return [...people];
  return [
    {
      id: user.id ?? ME,
      name: user.name || "You",
      isMe: true,
      githubLogin: user.login,
    },
    ...people,
  ];
};
