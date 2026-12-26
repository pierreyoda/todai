/** What a dot of a `DotPlot` takes on each side of `x`, in pixels, and in lanes: 0 for its own only. */
export type DotSpace = {
  x: number;
  before: number;
  after: number;
  lanes: number;
};

/** 0, 1, -1, 2, -2... */
const laneAt = (i: number): number =>
  i % 2 === 1 ? (i + 1) / 2 : i === 0 ? 0 : -i / 2;

/** The lane of each dot, above or below the line of its row: as close to it as possible, without touching another one. */
export const lanesOf = (dots: readonly DotSpace[]): number[] => {
  const lanes: number[] = [];
  // The largest ones first: they're hard to put elsewhere
  const order = dots
    .map((_, i) => i)
    .sort((a, b) => dots[b].lanes - dots[a].lanes || dots[a].x - dots[b].x);
  const placed: { dot: DotSpace; lane: number }[] = [];
  for (const i of order) {
    const dot = dots[i];
    const near = placed.filter(
      ({ dot: other }) =>
        dot.x - dot.before < other.x + other.after &&
        other.x - other.before < dot.x + dot.after,
    );
    let tries = 0;
    let lane = 0;
    const isTaken = () =>
      near.some(
        (it) => Math.abs(it.lane - lane) <= Math.max(it.dot.lanes, dot.lanes),
      );
    while (isTaken()) {
      tries += 1;
      lane = laneAt(tries);
    }
    lanes[i] = lane;
    placed.push({ dot, lane });
  }
  return lanes;
};

/** More at the same place are a single dot, with their number. */
const MAX_STACK = 5;

/** `dots` by value, in order: each in a stack of its own, or together if they're too many for this. */
export const stacksOf = <Dot extends { value: number }>(
  dots: readonly Dot[],
): Dot[][] => {
  const byValue = Map.groupBy(
    [...dots].sort((a, b) => a.value - b.value),
    ({ value }) => value,
  );
  return [...byValue.values()].flatMap((some) =>
    some.length > MAX_STACK ? [some] : some.map((dot) => [dot]),
  );
};
