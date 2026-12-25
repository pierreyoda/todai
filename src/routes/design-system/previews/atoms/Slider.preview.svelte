<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Arrows", action: "Change the value by one step" },
  { keys: "Home, End", action: "Go to the limits" },
];
</script>

<script lang="ts">
  import Slider from "#shared/ui/atoms/Slider.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Specimen from "../../Specimen.svelte";

  let value = $state(40);
</script>

<Specimen title="Value">
  <Slider bind:value step={5} class="w-60" aria-label="Light" />
  <Text as="span" role="status">{value}</Text>
</Specimen>

<Specimen title="Limits">
  <Slider value={0} class="w-40" aria-label="At its minimum" />
  <Slider value={100} class="w-40" aria-label="At its maximum" />
  <Slider value={30} disabled class="w-40" aria-label="Disabled" />
</Specimen>
