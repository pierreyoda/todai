<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space", action: "Changes the value" },
];
</script>

<script lang="ts">
  import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
  import Specimen from "../../Specimen.svelte";

  let accepted = $state(false);
</script>

<Specimen title="Variants" stacked>
  <FieldCheckbox label="Keep the light on" checked />
  <FieldCheckbox
    label="Sound the horn"
    description="In the fog only, and never at night: the harbor is asleep."
  />
  <FieldCheckbox label="Urgent" tone="danger" checked />
  <FieldCheckbox label="Moored" shape="round" checked />
  <FieldCheckbox label="Some of the crew" indeterminate />
</Specimen>

<Specimen title="States" stacked>
  <FieldCheckbox
    label="I know the reefs"
    required
    bind:checked={accepted}
    error={accepted ? null : "Needed to sail"}
  />
  <FieldCheckbox label="Disabled" description="Not today" disabled checked />
</Specimen>
