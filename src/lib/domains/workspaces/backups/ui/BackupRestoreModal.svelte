<script lang="ts">
import { untrack } from "svelte";
import Code from "#shared/ui/atoms/Code.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ConfirmDialog from "#shared/ui/organisms/ConfirmDialog.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { formatDateTime } from "#shared/utils/timestamps.ts";
import type { Workspace } from "../../model/types";
import { createRestoreBackupMutation } from "../api/mutations";
import type { WorkspaceBackup } from "../model/types";

/** Confirms restoring a backup into its workspace's database. */
type BackupRestoreModalProps = {
  /** Bindable. */
  show: boolean;
  workspace: Workspace;
  /** One of `workspace`'s. */
  backup: WorkspaceBackup;
};
let {
  show = $bindable(),
  workspace,
  backup,
}: BackupRestoreModalProps = $props();

// Also refreshes the tickets and tags, in case it's the active workspace's
const restore = createRestoreBackupMutation({
  onSuccess: () => (show = false),
});
// A failure is only shown until the modal closes. Untracked, so that resetting doesn't rerun the effect.
$effect(() => {
  if (!show) untrack(() => restore.reset());
});
</script>

<ConfirmDialog
  title="Restore {workspace.name}?"
  bind:show
  confirmLabel="Restore"
  pending={restore.isPending}
  onConfirm={() => restore.mutate(backup)}
>
  {#if restore.isError}
    <ErrorBanner
      title="Could not restore the backup"
      error={restore.error}
      onDismiss={() => restore.reset()}
    />
  {/if}
  {#if workspace.available}
    <Text>
      Its tickets and tags will be replaced by those of its backup from
      <Text as="strong" level="strong">{formatDateTime(backup.createdAt)}</Text>.
    </Text>
    <InlineMessage>
      Its current state is backed up first, as
      <Text as="strong" level="strong">Before restore</Text>: restoring that backup
      undoes this.
    </InlineMessage>
  {:else}
    <Text>
      Its database will be recreated at <Code wrap>{workspace.path}</Code> from its
      backup of
      <Text as="strong" level="strong">{formatDateTime(backup.createdAt)}</Text>.
    </Text>
    <Text size="small" level="muted">
      If a file is still there, nothing is changed: move it away first.
    </Text>
  {/if}
</ConfirmDialog>
