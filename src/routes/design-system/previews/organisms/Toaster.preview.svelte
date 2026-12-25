<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "F6", action: "Goes to the last message, or back" },
  { keys: "Escape", action: "Goes back" },
  { keys: "Tab", action: "Goes to the actions of the message" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Toaster from "#shared/ui/organisms/Toaster.svelte";
  import { Toasts } from "#shared/utils/toasts.svelte.ts";
  import Specimen from "../../Specimen.svelte";

  // Not those of the application, whose own toaster is on the page too
  const toasts = new Toasts(3000);
  let undone = $state(0);
</script>

<Specimen title="Messages, at the bottom of the window">
  <Button
    variant="secondary"
    onclick={() =>
      toasts.show("Deleted “Repaint the harbor”", {
        action: { label: "Undo", onClick: () => undone++ },
      })}
  >
    Delete
  </Button>
  <Button
    variant="secondary"
    onclick={() => toasts.show("Could not move it", { tone: "error" })}
  >
    Fail
  </Button>
  <Text data-undone>Undone {undone} times</Text>
</Specimen>
<Toaster {toasts} />
