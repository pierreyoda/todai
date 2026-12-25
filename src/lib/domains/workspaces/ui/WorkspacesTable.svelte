<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import Button from "#shared/ui/atoms/Button.svelte";
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconTrash from "#shared/ui/icons/IconTrash.svelte";
import Table from "#shared/ui/organisms/Table.svelte";
import { basename } from "#shared/utils/paths.ts";
import {
  formatFullDateTime,
  formatRelativeTime,
} from "#shared/utils/timestamps.ts";
import { goto } from "$app/navigation";
import { createSwitchWorkspaceMutation } from "../api/mutations";
import type { Workspace } from "../model/types";
import PreviousVersionBadge from "./PreviousVersionBadge.svelte";

type WorkspacesTableProps = {
  workspaces: readonly Workspace[];
  onEdit: (workspace: Workspace) => void;
  onRemove: (workspace: Workspace) => void;
};
const { workspaces, onEdit, onRemove }: WorkspacesTableProps = $props();

const switchWorkspace = createSwitchWorkspaceMutation();
</script>

{#snippet nameCell({ name, previousSchema }: Workspace)}
  <span class="name">
    {name}
    {#if previousSchema}
      <PreviousVersionBadge />
    {/if}
  </span>
{/snippet}

{#snippet pathCell({ path }: Workspace)}
  <span class="path" title={path}>{basename(path)}</span>
{/snippet}

{#snippet lastOpenedAtCell({ lastOpenedAt }: Workspace)}
  {#if lastOpenedAt}
    <time
      datetime={lastOpenedAt.toISOString()}
      title={lastOpenedAt.toLocaleString()}
    >
      {dateToTodaiDate(lastOpenedAt)}
    </time>
  {:else}
    <span class="never">Never</span>
  {/if}
{/snippet}

{#snippet lastBackupAtCell({ lastBackupAt }: Workspace)}
  {#if lastBackupAt}
    <time
      datetime={lastBackupAt.toISOString()}
      title={formatFullDateTime(lastBackupAt)}
    >
      {formatRelativeTime(lastBackupAt)}
    </time>
  {:else}
    <span class="never">Never</span>
  {/if}
{/snippet}

{#snippet actionsCell(workspace: Workspace)}
  <div class="actions">
    <Button
      variant="ghost"
      size="sm"
      title="Switch to this workspace"
      aria-label={`Switch to ${workspace.name}`}
      disabled={workspace.isActive ||
        !workspace.available ||
        switchWorkspace.isPending}
      onclick={() => switchWorkspace.mutate(workspace)}
    >
      <IconFolderOpen />
    </Button>
    <Button
      variant="ghost"
      size="sm"
      title="Edit"
      aria-label={`Edit ${workspace.name}`}
      disabled={!workspace.available}
      onclick={() => onEdit(workspace)}
    >
      <IconPencilSquare />
    </Button>
    <!-- Even when unavailable: one of its backups can recreate its database -->
    <Button
      variant="ghost"
      size="sm"
      title="Backups"
      aria-label={`Backups of ${workspace.name}`}
      onclick={() => goto(`/settings/backups?workspace=${workspace.id}`)}
    >
      <IconArchiveBox />
    </Button>
    <Button
      variant="ghost"
      size="sm"
      title="Remove"
      aria-label={`Remove ${workspace.name}`}
      onclick={() => onRemove(workspace)}
    >
      <IconTrash class="text-red-500" />
    </Button>
  </div>
{/snippet}

<!-- Fixed height, scrolling past it: the add area above keeps the free space whatever the number of workspaces -->
<div class="sizer">
  <Table
    rows={workspaces}
    columns={[
      {
        key: "name",
        label: "Name",
        cell: nameCell,
      },
      {
        key: "path",
        label: "Path",
        cell: pathCell,
      },
      {
        key: "lastOpenedAt",
        label: "Last opened",
        cell: lastOpenedAtCell,
      },
      {
        key: "lastBackupAt",
        label: "Last backup",
        cell: lastBackupAtCell,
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
  />
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .sizer {
    /* Layout */
    @apply h-64 w-full shrink-0 overflow-y-auto;
    /* Frame */
    @apply rounded-xl ring-1 ring-white/10;
  }

  /* Its badge goes under a name that needs the room */
  .name {
    @apply flex flex-wrap items-center gap-x-2 gap-y-1;
  }

  .path {
    @apply font-mono text-xs text-slate-400;
  }

  .never {
    @apply text-slate-500 italic;
  }

  .actions {
    @apply inline-flex items-center gap-1;
  }
</style>
