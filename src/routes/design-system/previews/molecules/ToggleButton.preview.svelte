<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Turns the option on or off" },
];
</script>

<script lang="ts">
  import IconBolt from "#shared/ui/icons/IconBolt.svelte";
  import ToggleButton from "#shared/ui/molecules/ToggleButton.svelte";
  import Specimen from "../../Specimen.svelte";

  const SIZES = ["xs", "sm", "md", "lg"] as const;
  let urgent = $state(false);
</script>

<Specimen title="States">
  <ToggleButton icon={IconBolt} bind:pressed={urgent}>Urgent only</ToggleButton>
  <ToggleButton icon={IconBolt} pressed>On</ToggleButton>
  <ToggleButton disabled>Disabled</ToggleButton>
  <ToggleButton disabled pressed>Disabled, on</ToggleButton>
</Specimen>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <ToggleButton {size} icon={IconBolt}>{size}</ToggleButton>
  {/each}
</Specimen>
