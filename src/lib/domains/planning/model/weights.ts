import type {
  Progress,
  ProgressSpot,
  ProgressState,
  WeightCount,
} from "./types";

/**
 * How far tickets are, by their weights in points rather than by their number: whatever shows it goes through here.
 *
 * A ticket without a weight counts as the median of those of its group, i.e. of its sprint or of its chantier. The
 * cancelled ones are told next to the progress of the others, never as a part of it.
 */

/** From the closest to being completed, then those that won't be. */
const STATES = [
  "completed",
  "almostDone",
  "started",
  "left",
  "cancelled",
] as const satisfies ProgressState[];

/** A number for each state, 0 at first. */
const byState = (): Record<ProgressState, number> => ({
  completed: 0,
  almostDone: 0,
  started: 0,
  left: 0,
  cancelled: 0,
});

/** Of tickets of which none has a weight: they're all worth the same. */
const ANY_WEIGHT = 1;

/** Each one is for `count` tickets, or else for one. */
type Weights = readonly { weight: number | null; count?: number }[];
type Weighed = Pick<Progress, "weights">;

const totalCount = (tickets: readonly Pick<WeightCount, "count">[]): number =>
  tickets.reduce((sum, { count }) => sum + count, 0);

/** What a ticket without a weight counts as among `weights`: the median of the others. */
export const typicalWeight = (weights: Weights): number => {
  const known = weights
    .flatMap(({ weight, count = 1 }) =>
      weight === null ? [] : [{ weight, count }],
    )
    .sort((a, b) => a.weight - b.weight);
  const total = totalCount(known);
  /** The one at `index`, from 0, had they been listed one by one. */
  const at = (index: number): number => {
    let end = 0;
    for (const { weight, count } of known) {
      end += count;
      if (index < end) return weight;
    }
    return ANY_WEIGHT;
  };
  // Both are the same one when there's one in the middle
  return (at(Math.floor((total - 1) / 2)) + at(Math.floor(total / 2))) / 2;
};

/** Gives `typical` to the `items` without a weight, e.g. for some of a group to weigh the same as in the whole of it. */
export const withWeights = <T extends { weight: number | null }>(
  items: readonly T[],
  typical: number,
): (T & { weight: number })[] =>
  items.map((item) => ({ ...item, weight: item.weight ?? typical }));

/** What tells the progress of an item of any kind. */
export type Weighing<T> = {
  stateOf: (item: T) => ProgressState;
  /** `null` for one without a weight. */
  weightOf: (item: T) => number | null;
};
/** For items that each stand for several tickets. */
type Counting<T> = { countOf?: (item: T) => number };

/** How far `items` are, as the backend tells it of a sprint or of a chantier. */
export const progressAmong = <T>(
  items: readonly T[],
  { stateOf, weightOf }: Weighing<T>,
): Progress => {
  const weights = new Map<string, WeightCount>();
  const counts = byState();
  for (const item of items) {
    const state = stateOf(item);
    const weight = weightOf(item);
    const key = `${state} ${weight}`;
    const count = (weights.get(key)?.count ?? 0) + 1;
    weights.set(key, { state, weight, count });
    counts[state] += 1;
  }
  return {
    count: items.length - counts.cancelled,
    completedCount: counts.completed,
    almostDoneCount: counts.almostDone,
    startedCount: counts.started,
    cancelledCount: counts.cancelled,
    weights: [...weights.values()],
  };
};

/** The tickets of a `Progress` that are as far: each ticket is in one part only. */
export type ProgressPart = {
  state: ProgressState;
  /** How many they are. */
  count: number;
  /** What they weigh together. */
  weight: number;
  /**
   * What it is of the weight of all those that aren't cancelled, in percents. For the cancelled ones too: that's more than
   * 100 if they weigh more than the others, and 100 if there are no others.
   */
  share: number;
};

/** All of them, even empty, from the closest to being completed. The cancelled ones are last. */
export const progressParts = ({ weights }: Weighed): ProgressPart[] => {
  const weighed = withWeights(weights, typicalWeight(weights));
  const weightOf = (tickets: typeof weighed) =>
    tickets.reduce((sum, { weight, count }) => sum + weight * count, 0);
  const total =
    weightOf(weighed.filter(({ state }) => state !== "cancelled")) ||
    weightOf(weighed);
  return STATES.map((state) => {
    const alike = weighed.filter((it) => it.state === state);
    const weight = weightOf(alike);
    return {
      state,
      count: totalCount(alike),
      weight,
      // In this order, for whole percents to be exact
      share: total === 0 ? 0 : (weight * 100) / total,
    };
  });
};

/** Rounded down: 100 only once all are completed. */
export const completedPercent = (progress: Weighed): number =>
  Math.floor(progressParts(progress)[0]?.share ?? 0);

/** What the cancelled tickets are of the weight of all of them, them included, in percents. */
export const cancelledPercent = (progress: Weighed): number => {
  const parts = progressParts(progress);
  const total = parts.reduce((sum, { weight }) => sum + weight, 0);
  const cancelled = parts.find(({ state }) => state === "cancelled");
  return total === 0 || !cancelled ? 0 : (cancelled.weight * 100) / total;
};

/**
 * What the tickets without a weight count as, e.g. "3 tickets without a weight count as 5 points each". `undefined` if it
 * doesn't matter: they all have one, or none has.
 */
export const describeUnweighted = ({
  weights,
}: Weighed): string | undefined => {
  if (weights.every(({ weight }) => weight === null)) return undefined;
  const without = weights.filter(
    ({ state, weight }) => weight === null && state !== "cancelled",
  );
  if (without.length === 0) return undefined;
  const typical = typicalWeight(weights);
  const points = `${typical} ${typical === 1 ? "point" : "points"}`;
  const count = totalCount(without);
  return count === 1
    ? `1 ticket without a weight counts as ${points}`
    : `${count} tickets without a weight count as ${points} each`;
};

/** What some of the tickets weigh among those as far as them: from 0 to 1. */
export type LitShares = Record<ProgressState, number>;

/** What those of `items` that are `isLit` take of each part of their progress. */
export const litShares = <T>(
  items: readonly T[],
  isLit: (item: T) => boolean,
  { stateOf, weightOf, countOf = () => 1 }: Weighing<T> & Counting<T>,
): LitShares => {
  const typical = typicalWeight(
    items.map((it) => ({ weight: weightOf(it), count: countOf(it) })),
  );
  const all = byState();
  const lit = byState();
  for (const item of items) {
    const state = stateOf(item);
    const weight = (weightOf(item) ?? typical) * countOf(item);
    all[state] += weight;
    if (isLit(item)) lit[state] += weight;
  }
  for (const state of STATES) if (all[state] > 0) lit[state] /= all[state];
  return lit;
};

/** Where `item` is in the progress of `items`, which have it: in their order. */
export const spotAmong = <T>(
  items: readonly T[],
  item: T,
  { stateOf, weightOf }: Weighing<T>,
): ProgressSpot => {
  const typical = typicalWeight(items.map((it) => ({ weight: weightOf(it) })));
  const sizeOf = (it: T) => weightOf(it) ?? typical;
  const state = stateOf(item);
  const alike = items.filter((it) => stateOf(it) === state);
  const sum = (some: readonly T[]) =>
    some.reduce((total, it) => total + sizeOf(it), 0);
  return {
    state,
    start: sum(alike.slice(0, alike.indexOf(item))),
    size: sizeOf(item),
    total: sum(alike),
  };
};
