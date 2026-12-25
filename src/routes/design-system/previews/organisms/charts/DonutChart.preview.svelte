<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import ChartLegend from "#shared/ui/organisms/charts/ChartLegend.svelte";
import DonutChart from "#shared/ui/organisms/charts/DonutChart.svelte";
import type { ChartItem } from "#shared/ui/organisms/charts/types.ts";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import Specimen from "../../../Specimen.svelte";

/** Chosen by the user. */
const [{ color: COLOR }] = RGB_COLOR_PRESETS.slice(6);
const ITEMS: ChartItem[] = [
  { key: "completed", label: "completed", value: 5, color: COLOR },
  {
    key: "started",
    label: "in progress",
    value: 3,
    color: COLOR,
    fill: "striped",
  },
  {
    key: "left",
    label: "to do",
    value: 6,
    color: "var(--color-fill-strong)",
  },
];
const WITH_CANCELLED: ChartItem[] = [
  ...ITEMS,
  {
    key: "cancelled",
    label: "cancelled",
    value: 3,
    color: "var(--color-content-muted)",
    fill: "dotted",
  },
];
let active = $state<string>();
</script>

<Specimen title="With its legend">
  <DonutChart
    items={ITEMS}
    bind:active
    center={{ value: "35%", label: "completed" }}
  />
  <ChartLegend label="Progress" items={ITEMS} bind:active />
</Specimen>

<Specimen title="With what's out of it">
  <DonutChart
    items={WITH_CANCELLED}
    bind:active
    center={{ value: "35%", label: "completed" }}
  />
  <ChartLegend label="Progress, with what's cancelled" items={WITH_CANCELLED} bind:active />
</Specimen>

<Specimen title="A spot, and no value">
  <Inline gap="xl">
    <DonutChart
      items={ITEMS}
      spot={{ key: "started", start: 1, size: 1, total: 3, color: COLOR }}
    />
    <DonutChart items={[]}>
      {#snippet center()}<Text size="small" level="muted">Empty</Text>{/snippet}
    </DonutChart>
  </Inline>
</Specimen>
