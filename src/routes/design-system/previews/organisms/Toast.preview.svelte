<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to its actions" },
  { keys: "Enter, Space", action: "Activates them" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import Toast from "#shared/ui/organisms/Toast.svelte";
  import Specimen from "../../Specimen.svelte";

  let last = $state("nothing");
</script>

<Specimen title="Tones" stacked>
  <Toast
    message="Deleted “Repaint the harbor”"
    action={{ label: "Undo", onClick: () => (last = "undone") }}
    onDismiss={() => (last = "dismissed")}
  />
  <Toast tone="danger" message="Could not move “Oil the lamp”" onDismiss={() => {}} />
  <Toast tone="warning" message="The lighthouse is offline" />
  <Toast tone="success" message="Everything is pushed" />
  <Toast tone="info" message="A very long message that doesn't fit in the width of a toast, which cuts it" />
  <Text data-last>Last: {last}</Text>
</Specimen>
