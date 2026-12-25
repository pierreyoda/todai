<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Moves between the buttons" },
  { keys: "Enter", action: "Activates the button" },
  { keys: "Escape", action: "Closes it without confirming" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import ConfirmDialog from "#shared/ui/organisms/ConfirmDialog.svelte";
  import Specimen from "../../Specimen.svelte";

  let showNeutral = $state(false);
  let showDanger = $state(false);
  let showDisabled = $state(false);
  let showPending = $state(false);
  let confirmed = $state(0);
</script>

<Specimen title="Tones and states">
  <Button variant="secondary" onclick={() => (showNeutral = true)}>
    Neutral
  </Button>
  <Button variant="secondary" onclick={() => (showDanger = true)}>
    Danger
  </Button>
  <Button variant="secondary" onclick={() => (showDisabled = true)}>
    Disabled
  </Button>
  <Button variant="secondary" onclick={() => (showPending = true)}>
    Pending
  </Button>
  <Text as="span" role="status">Confirmed {confirmed} times</Text>
</Specimen>

<ConfirmDialog
  bind:show={showNeutral}
  title="Open the harbor?"
  confirmLabel="Open"
  onConfirm={() => {
    confirmed++;
    showNeutral = false;
  }}
/>
<ConfirmDialog
  bind:show={showDanger}
  title="Delete the lighthouse?"
  tone="danger"
  confirmLabel="Delete"
  onConfirm={() => {
    confirmed++;
    showDanger = false;
  }}
>
  <Text>Its notes are deleted too. This can't be undone.</Text>
</ConfirmDialog>
<ConfirmDialog
  bind:show={showDisabled}
  title="Close the harbor?"
  confirmLabel="Close"
  disabled
  onConfirm={() => confirmed++}
>
  <Text>The boats in it are being counted.</Text>
</ConfirmDialog>
<ConfirmDialog
  bind:show={showPending}
  title="Restoring the harbor"
  confirmLabel="Restore"
  pending
  onConfirm={() => confirmed++}
>
  <Button variant="ghost" size="sm" onclick={() => (showPending = false)}>
    End it
  </Button>
</ConfirmDialog>
