<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a time, e.g. 930 or 9:30 pm" },
  { keys: "Up, Down", action: "Change it by one step" },
  { keys: "Page Up, Page Down", action: "Change it by ten steps" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldTime from "#shared/ui/molecules/FieldTime.svelte";
  import Specimen from "../../Specimen.svelte";

  let time = $state<string | null>("09:30");
</script>

<Specimen title="Variants" stacked>
  <FieldTime label="Departure" bind:value={time} />
  <Text role="status">{time ?? "None"}</Text>
  <FieldTime label="High tide" step={5} value={null} hint="By 5 minutes" />
  <FieldTime label="Disabled" disabled value="18:00" />
</Specimen>
