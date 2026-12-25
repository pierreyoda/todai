<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter", action: "Stays, or leaves" },
  { keys: "Escape", action: "Stays" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import UnsavedLeaveModal from "#shared/ui/organisms/UnsavedLeaveModal.svelte";
  import Specimen from "../../Specimen.svelte";

  let show = $state(false);
  let left = $state(false);
</script>

<Specimen title="A change that couldn't be saved">
  <Button variant="secondary" onclick={() => (show = true)}>Leave</Button>
  <Text as="span" role="status">{left ? "Left" : "Still here"}</Text>
</Specimen>

<UnsavedLeaveModal
  bind:show
  name="The note of the harbor"
  error="The file /harbor/lighthouse/notes.db can't be written"
  onLeave={() => {
    left = true;
    show = false;
  }}
/>
