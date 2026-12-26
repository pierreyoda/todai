<script lang="ts" module>
import type { PreviewKey } from "../../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the chart, or leaves it" },
  { keys: "← → ↑ ↓", action: "Moves to the previous or the next dot" },
  { keys: "Home, End", action: "Moves to the first or the last dot" },
  { keys: "Enter, Space", action: "Opens it, or the list of several ones" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import DotPlot from "#shared/ui/organisms/charts/DotPlot.svelte";
  import type { ChartDotRow } from "#shared/ui/organisms/charts/types.ts";
  import Specimen from "../../../Specimen.svelte";

  const rowOf = (label: string, values: readonly number[]): ChartDotRow => ({
    key: label,
    label,
    dots: values.map((value, i) => ({
      key: `${label} ${i + 1}`,
      value,
      tone: value > 10 ? "warning" : "neutral",
      details: {
        title: `${label} ${i + 1}`,
        lines: [{ text: `${value} days` }],
      },
    })),
  });
  const ROWS = [
    rowOf("Harbor map", [1, 1, 2, 3, 3, 5, 9, 26]),
    rowOf("Cranes", [2, 2, 2, 2, 2, 2, 2, 4, 14]),
    rowOf("A dock with a long name", [0, 6, 45]),
  ];
  let opened = $state<string>();
</script>

<Specimen title="Several rows" stacked>
  <DotPlot
    label="Repairs by days"
    rows={ROWS}
    max={30}
    unit="days"
    shadedFrom={10}
    onOpen={(key) => (opened = key)}
  />
  <Text role="status" level="muted">Opened: {opened ?? "none"}</Text>
</Specimen>

<Specimen title="With little room" stacked>
  <div class="w-full max-w-80">
    <DotPlot
      label="Repairs by days, in a small chart"
      rows={ROWS}
      max={30}
      unit="days"
      shadedFrom={10}
      onOpen={(key) => (opened = key)}
    />
  </div>
</Specimen>
