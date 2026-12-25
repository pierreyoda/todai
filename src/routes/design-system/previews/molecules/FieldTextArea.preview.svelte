<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Adds a line" },
  { keys: "Tab", action: "Leaves the field" },
];
</script>

<script lang="ts">
  import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Variants" stacked>
  <FieldTextArea label="Goal" placeholder="What it should achieve" rows={2} />
  <FieldTextArea label="Log" autoGrow rows={1} hint="Grows with its text" />
  <FieldTextArea label="Notes" mono error="Too short" value="# Fog" />
</Specimen>

<Specimen title="In the height of its container" stacked>
  <Stack class="h-48">
    <FieldTextArea label="Description" fill value="A writing area" />
  </Stack>
</Specimen>
