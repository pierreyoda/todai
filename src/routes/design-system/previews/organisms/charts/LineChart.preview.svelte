<script lang="ts" module>
import type { PreviewKey } from "../../../previews";

export const keys: PreviewKey[] = [
  { keys: "← →", action: "Moves to the previous or the next value" },
  { keys: "Home, End", action: "Moves to the first or the last value" },
  { keys: "Escape", action: "Hides the details" },
];
</script>

<script lang="ts">
  import LineChart from "#shared/ui/organisms/charts/LineChart.svelte";
  import type { ChartLine } from "#shared/ui/organisms/charts/types.ts";
  import Specimen from "../../../Specimen.svelte";

  const DAYS = Array.from({ length: 14 }, (_, day) => ({
    at: day,
    until: day + 1,
    label: `Day ${day + 1}`,
    short: String(day + 1),
  }));
  const DONE = [8, 16, 16, 27, 73, 88, 88, 101, 112, 124];
  const ALMOST = [8, 24, 30, 46, 90, 104, 110, 131, 153, 160];
  const TOTAL = [186, 186, 186, 194, 201, 208, 208, 208, 214, 214];

  const linesOf = (count: number): ChartLine[] => [
    {
      key: "total",
      label: "Total",
      color: "var(--color-content)",
      values: TOTAL.slice(0, count),
      shape: "steps",
      estimatedUntil: 3,
    },
    {
      key: "almost",
      label: "With almost done",
      color: "color-mix(in oklab, var(--color-accent) 55%, transparent)",
      values: ALMOST.slice(0, count),
    },
    {
      key: "done",
      label: "Done",
      color: "var(--color-accent)",
      values: DONE.slice(0, count),
      main: true,
    },
  ];
  const pointsOf = (count: number) =>
    DONE.slice(0, count).map((done, i) => ({
      at: i,
      details: {
        title: i === 0 ? "Before day 1" : `Day ${i}`,
        lines: [
          { text: "Done", value: String(done), color: "var(--color-accent)" },
          { text: "Total", value: String(TOTAL[i]), color: "var(--color-content)" },
        ],
      },
    }));
  const pace = {
    label: "Even pace",
    path: [
      { at: 0, value: 0 },
      { at: 5, value: 107 },
      { at: 7, value: 107 },
      { at: 12, value: 214 },
      { at: 14, value: 214 },
    ],
  };
</script>

<Specimen title="With a reference and bands" stacked>
  <LineChart
    label="Points done by day"
    from={0}
    to={14}
    points={pointsOf(9)}
    lines={linesOf(9)}
    ticks={DAYS}
    reference={pace}
    bands={[{ from: 5, to: 7 }, { from: 12, to: 14 }]}
  />
</Specimen>

<Specimen title="With a likely end and a mark" stacked>
  <LineChart
    label="Points done by day, with their likely end"
    from={0}
    to={14}
    points={pointsOf(8)}
    lines={linesOf(8).filter(({ key }) => key !== "almost")}
    ticks={DAYS}
    range={{ from: 10, to: 12, value: 208, label: "Day 11 to 13" }}
    mark={{ at: 13, label: "Due day 14" }}
  />
</Specimen>

<Specimen title="Up to its end" stacked>
  <LineChart
    label="Points done by day, up to the end"
    from={0}
    to={9}
    points={pointsOf(10)}
    lines={linesOf(10)}
    ticks={DAYS.slice(0, 9)}
    reference={{ label: "Even pace", path: [{ at: 0, value: 0 }, { at: 9, value: 214 }] }}
  />
</Specimen>

<Specimen title="With little room" stacked>
  <div class="w-full max-w-80">
    <LineChart
      label="Points done by day, in a small chart"
      from={0}
      to={14}
      points={pointsOf(9)}
      lines={linesOf(9)}
      ticks={DAYS}
      reference={pace}
    />
  </div>
</Specimen>
