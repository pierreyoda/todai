<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a duration, e.g. 1h30 or 90min" },
  { keys: "Up, Down", action: "Change it by one step" },
  { keys: "Page Up, Page Down", action: "Change it by ten steps" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldDuration from "#shared/ui/molecules/FieldDuration.svelte";
  import Specimen from "../../Specimen.svelte";

  let minutes = $state<number | null>(90);
</script>

<Specimen title="Variants" stacked>
  <FieldDuration label="Crossing" bind:value={minutes} />
  <Text role="status">{minutes ?? "No"} minutes</Text>
  <FieldDuration
    label="Estimate"
    units={["d", "h"]}
    hoursPerDay={7}
    step={60}
    value={510}
    hint="A day has 7 hours"
  />
  <FieldDuration label="Disabled" disabled value={45} />
</Specimen>
