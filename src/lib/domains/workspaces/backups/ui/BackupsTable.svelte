<script lang="ts">
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconArrowUturnLeft from "#shared/ui/icons/IconArrowUturnLeft.svelte";
import IconDocumentDuplicate from "#shared/ui/icons/IconDocumentDuplicate.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconTrash from "#shared/ui/icons/IconTrash.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import Table from "#shared/ui/organisms/Table.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { formatFileSize } from "#shared/utils/files.ts";
import { basename } from "#shared/utils/paths.ts";
import { SHOW_IN_FILE_MANAGER } from "#shared/utils/platform.ts";
import {
  formatDateTime,
  formatFullDateTime,
} from "#shared/utils/timestamps.ts";
import { PREVIOUS_VERSION } from "../../model/previousVersion";
import PreviousVersionBadge from "../../ui/PreviousVersionBadge.svelte";
import type { WorkspaceBackup } from "../model/types";
import BackupKindBadge from "./BackupKindBadge.svelte";

type BackupsTableProps = {
  /** Most recent first. */
  backups: readonly WorkspaceBackup[];
  /** Of the workspace they're the backups of. */
  workspaceName: string;
  /** Whether that workspace is backed up daily. */
  autoBackup: boolean;
  /** Into its workspace's database. */
  onRestore: (backup: WorkspaceBackup) => void;
  onRestoreAsNew: (backup: WorkspaceBackup) => void;
  onDelete: (backup: WorkspaceBackup) => void;
};
const {
  backups,
  workspaceName,
  autoBackup,
  onRestore,
  onRestoreAsNew,
  onDelete,
}: BackupsTableProps = $props();
</script>

{#snippet createdAtCell({ createdAt, path }: WorkspaceBackup)}
  <Text
    as="time"
    level="strong"
    datetime={createdAt.toISOString()}
    title={`${formatFullDateTime(createdAt)} · ${basename(path)}`}
  >
    {formatDateTime(createdAt)}
  </Text>
{/snippet}

{#snippet kindCell({ kind, previousSchema }: WorkspaceBackup)}
  <Inline as="span">
    <BackupKindBadge {kind} />
    {#if previousSchema}
      <PreviousVersionBadge />
    {/if}
  </Inline>
{/snippet}

{#snippet sizeCell({ available, size }: WorkspaceBackup)}
  {#if available && size !== undefined}
    {formatFileSize(size)}
  {:else}
    <!-- Its file was deleted or moved outside of the app -->
    <Text as="em" level="muted" title="Its file is missing">Missing</Text>
  {/if}
{/snippet}

{#snippet actionsCell(backup: WorkspaceBackup)}
  {@const label = `backup of ${formatDateTime(backup.createdAt)}`}
  {@const restorable = backup.available && !backup.previousSchema}
  <!-- A disabled button has no tooltip of its own -->
  {@const refusal = backup.previousSchema
    ? PREVIOUS_VERSION.description
    : undefined}
  <Inline as="span" gap="xs" justify="end">
    <IconButton
      icon={IconArrowUturnLeft}
      label={`Restore the ${label}`}
      title={refusal}
      disabled={!restorable}
      onclick={() => onRestore(backup)}
    />
    <IconButton
      icon={IconDocumentDuplicate}
      label={`Restore the ${label} as a new workspace`}
      title={refusal}
      disabled={!restorable}
      onclick={() => onRestoreAsNew(backup)}
    />
    <IconButton
      icon={IconFolderOpen}
      label={`${SHOW_IN_FILE_MANAGER}: ${label}`}
      disabled={!backup.available}
      onclick={() =>
        revealItemInDir(backup.path).catch((error) =>
          console.error(`Could not reveal ${backup.path}:`, error),
        )}
    />
    <ConfirmButton
      variant="ghost"
      size="sm"
      icon={IconTrash}
      title="Delete"
      aria-label={`Delete the ${label}`}
      onclick={() => onDelete(backup)}
    />
  </Inline>
{/snippet}

{#snippet emptyHint()}
  Backups are copies of {workspaceName}'s tickets and tags, kept in the app's
  data folder.
  {#if autoBackup}
    One is made automatically each day it's open.
  {/if}
{/snippet}

{#snippet empty()}
  <EmptyState
    size="sm"
    icon={IconArchiveBox}
    title="No backups yet"
    hint={emptyHint}
  />
{/snippet}

<!-- Fills the page, scrolling past it -->
<Table
  framed
  class="flex-1"
  label="Backups of {workspaceName}"
  rows={backups}
    columns={[
      {
        key: "createdAt",
        label: "Created",
        cell: createdAtCell,
      },
      {
        key: "kind",
        label: "Type",
        cell: kindCell,
      },
      {
        key: "size",
        label: "Size",
        align: "end",
        cell: sizeCell,
      },
      {
        id: "actions",
        label: "Actions",
        hideLabel: true,
        align: "end",
        cell: actionsCell,
      },
    ]}
  rowKey="id"
  {empty}
/>
