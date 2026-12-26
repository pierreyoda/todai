<script lang="ts">
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import BarList from "#shared/ui/organisms/charts/BarList.svelte";
import type { ChartBar } from "#shared/ui/organisms/charts/types.ts";
import Specimen from "../../../Specimen.svelte";

/** Chosen by the user. */
const [{ color: BLUE }, { color: GREEN }] = RGB_COLOR_PRESETS.slice(6);
const barOf = (
  label: string,
  color: string,
  [done, almost, started, left]: readonly number[],
  values: Partial<ChartBar> = {},
): ChartBar => ({
  key: label,
  label,
  color,
  swatch: true,
  value: done + almost + started + left,
  text: String(done + almost + started + left),
  parts: [
    { key: "done", size: done },
    { key: "almost", size: almost, fill: "soft" },
    { key: "started", size: started, fill: "striped" },
  ],
  description: `${done} done, ${almost} almost done, ${started} in progress, ${left} to do`,
  ...values,
});
</script>

<Specimen title="With their parts" stacked>
  <BarList
    label="Points by dock"
    items={[
      barOf("Harbor map with a very long name", BLUE, [30, 12, 8, 4], { href: "#map" }),
      barOf("Cranes", GREEN, [8, 5, 3, 1], { href: "#cranes" }),
      barOf("Without a dock", "var(--color-content-muted)", [0, 0, 1, 1], { swatch: false }),
    ]}
  />
</Specimen>

<Specimen title="With a detail, and without a value" stacked>
  <BarList
    label="Usual time by step"
    items={[
      { key: "a", label: "In progress", detail: "18 of 24", value: 4.5, text: "4.5 days", color: "var(--color-accent)" },
      { key: "b", label: "In review", detail: "16 of 24", value: 2, text: "2 days", color: "var(--color-accent)" },
      { key: "c", label: "Ready", detail: "3 of 24", value: 0, text: "Not enough repairs", missing: true, color: "var(--color-accent)" },
    ]}
  />
</Specimen>
