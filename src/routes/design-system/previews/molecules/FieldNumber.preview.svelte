<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a number" },
  { keys: "Up, Down", action: "Change the value by one step" },
  { keys: "Page Up, Page Down", action: "Change it by ten steps" },
];
</script>

<script lang="ts">
  import FieldNumber from "#shared/ui/molecules/FieldNumber.svelte";
  import FieldTyped from "#shared/ui/molecules/FieldTyped.svelte";
  import Specimen from "../../Specimen.svelte";

  let crew = $state<number | null>(4);
  let sails = $state<number | null>(null);
</script>

<Specimen title="Variants" stacked>
  <FieldNumber label="Crew" min={1} max={12} bind:value={crew} />
  <FieldNumber label="Length" unit="m" step={0.5} value={12.5} />
  <FieldNumber label="Empty" placeholder="None" bind:value={sails} />
  <FieldNumber label="Disabled" disabled value={3} />
</Specimen>

<Specimen title="Another way to write a number" stacked>
  <FieldTyped
    label="Dozens"
    value={24}
    step={12}
    parse={(text) => (/^\d+$/.test(text) ? Number(text) * 12 : null)}
    format={(value) => `${value / 12}`}
    invalidMessage="Enter a number of dozens"
    unit="dozens"
  />
</Specimen>
