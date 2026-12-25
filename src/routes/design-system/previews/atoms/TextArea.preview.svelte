<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Letters", action: "Types a text" },
  { keys: "Enter", action: "Adds a line" },
  { keys: "Tab", action: "Leaves the field" },
];
</script>

<script lang="ts">
  import TextArea from "#shared/ui/atoms/TextArea.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  let text = $state("It grows\nwith its lines");
</script>

<Specimen title="Variants" stacked>
  <TextArea aria-label="Text" placeholder="What the lighthouse should do" />
  <TextArea aria-label="Monospace" mono rows={2} value="- [ ] Paint the **door**" />
  <TextArea aria-label="Growing" autoGrow rows={2} bind:value={text} />
</Specimen>

<Specimen title="In the height of its container" stacked>
  <Stack class="h-40">
    <TextArea aria-label="Filling" fill value="A writing area" />
  </Stack>
</Specimen>

<Specimen title="States" stacked>
  <TextArea aria-label="Invalid" invalid rows={1} value="Not this" />
  <TextArea aria-label="Read-only" readonly rows={1} value="Read-only" />
  <TextArea aria-label="Disabled" disabled rows={1} value="Disabled" />
</Specimen>
