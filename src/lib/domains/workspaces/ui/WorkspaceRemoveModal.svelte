<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import Button from "#shared/ui/atoms/Button.svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import { formatFileSize } from "#shared/utils/files.ts";
import { workspaceBackupsQueryOptions } from "../backups/api/queries";
import type { Workspace } from "../model/types";

/** To be typed by the user, to allow the deletion. */
const CONFIRMATION = "Delete";

type WorkspaceRemoveModalProps = {
  /** Bindable. */
  show: boolean;
  workspace: Workspace;
  /** With whether its backups are to be deleted too. */
  onDelete: (deleteBackups: boolean) => void;
};
let {
  show = $bindable(),
  workspace,
  onDelete,
}: WorkspaceRemoveModalProps = $props();

const backups = createQuery(() => ({
  ...workspaceBackupsQueryOptions(workspace.id),
  enabled: show,
}));
const backupsCount = $derived(backups.data?.length ?? 0);
const backupsSize = $derived(
  (backups.data ?? []).reduce((total, { size }) => total + (size ?? 0), 0),
);

let typed = $state("");
const confirmed = $derived(typed.trim() === CONFIRMATION);
// Kept by default: they can still be restored as a new workspace, from the files
let deleteBackups = $state(false);
$effect(() => {
  if (!show) {
    typed = "";
    deleteBackups = false;
  }
});
</script>

<Modal
  title={workspace.name}
  bind:show
  onSubmit={() => {
    if (confirmed) onDelete(deleteBackups && backupsCount > 0);
  }}
>
  <Text>
    <Text as="strong" level="strong">{workspace.name}</Text> will be removed from
    your workspaces.
  </Text>
  <Text>
    Its database is kept at <Code wrap>{workspace.path}</Code>: you can import it
    again later.
  </Text>
  {#if workspace.isActive}
    <Text>
      As it's the active workspace, you'll then switch to another one, or create
      one.
    </Text>
  {/if}
  {#if backupsCount > 0}
    <Card padding="md">
      <FieldCheckbox
        label={`Also delete its ${backupsCount} ${backupsCount === 1 ? "backup" : "backups"} (${formatFileSize(backupsSize)})`}
        description="Otherwise they're kept in the app's data folder, no longer listed."
        bind:checked={deleteBackups}
      />
    </Card>
  {/if}
  <FieldText
    bind:value={typed}
    label={`Type "${CONFIRMATION}" to confirm`}
    placeholder={CONFIRMATION}
    autocomplete="off"
    spellcheck={false}
  />
  {#snippet actions()}
    <Button variant="secondary" onclick={() => (show = false)}>Cancel</Button>
    <Button type="submit" variant="danger" disabled={!confirmed}>Delete</Button>
  {/snippet}
</Modal>
