<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Asks to confirm, then does the action" },
  { keys: "Escape, Tab", action: "Gives up" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconTrash from "#shared/ui/icons/IconTrash.svelte";
  import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
  import Specimen from "../../Specimen.svelte";

  let count = $state(0);
  const remove = () => count++;
</script>

<Specimen title="Variants">
  <ConfirmButton variant="danger" onclick={remove}>Delete</ConfirmButton>
  <ConfirmButton variant="secondary" confirmLabel="Leave it?" onclick={remove}>
    Leave the team
  </ConfirmButton>
  <ConfirmButton
    variant="ghost"
    size="sm"
    icon={IconTrash}
    aria-label="Delete the backup"
    onclick={remove}
  />
  <Text as="span" data-count>Done {count} times</Text>
</Specimen>

<Specimen title="States">
  <ConfirmButton variant="danger" disabled>Disabled</ConfirmButton>
  <ConfirmButton variant="danger" pending>Pending</ConfirmButton>
</Specimen>
