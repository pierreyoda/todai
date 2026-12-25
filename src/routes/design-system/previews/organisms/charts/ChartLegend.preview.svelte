<script lang="ts" module>
import type { PreviewKey } from "../../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Highlights the next item, also in the chart" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import ChartLegend from "#shared/ui/organisms/charts/ChartLegend.svelte";
  import type { ChartItem } from "#shared/ui/organisms/charts/types.ts";
  import Specimen from "../../../Specimen.svelte";

  const ITEMS: ChartItem[] = [
    { key: "done", label: "done", value: 12, color: "var(--color-success)" },
    {
      key: "started",
      label: "in progress",
      value: 3,
      color: "var(--color-info)",
      fill: "striped",
    },
    { key: "left", label: "to do", value: 0, color: "var(--color-fill-strong)" },
  ];
  let active = $state<string>();
</script>

<Specimen title="Items" stacked>
  <ChartLegend label="Tickets" items={ITEMS} bind:active />
  <Text role="status" level="muted">Highlighted: {active ?? "none"}</Text>
</Specimen>
