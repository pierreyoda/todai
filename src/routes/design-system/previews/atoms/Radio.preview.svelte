<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the group, on the value picked" },
  { keys: "Arrows", action: "Change the value" },
];
</script>

<script lang="ts">
  import Radio from "#shared/ui/atoms/Radio.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Specimen from "../../Specimen.svelte";

  const BOATS = ["Sloop", "Ketch", "Yawl"];
  let boat = $state("Ketch");
</script>

<Specimen title="Group">
  {#each BOATS as value (value)}
    <Radio name="boat" {value} bind:group={boat} aria-label={value} />
  {/each}
  <Text as="span" role="status">{boat}</Text>
</Specimen>

<Specimen title="States">
  <Radio name="invalid" value="a" group="b" invalid aria-label="Invalid" />
  <Radio name="disabled" value="a" group="b" disabled aria-label="Disabled" />
  <Radio
    name="picked"
    value="a"
    group="a"
    disabled
    aria-label="Disabled, picked"
  />
</Specimen>
