<script lang="ts">
import { dateToTodaiDate } from "#core/time";
import Code from "#shared/ui/atoms/Code.svelte";
import IconButton from "#shared/ui/atoms/IconButton.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconArchiveBox from "#shared/ui/icons/IconArchiveBox.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconPencilSquare from "#shared/ui/icons/IconPencilSquare.svelte";
import IconTrash from "#shared/ui/icons/IconTrash.svelte";
import Table from "#shared/ui/organisms/Table.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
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

<!-- Its badge goes under a name that needs the room -->
{#snippet nameCell({ name, previousSchema }: Workspace)}
  <Inline as="span" wrap>
    {name}
    {#if previousSchema}
      <PreviousVersionBadge />
    {/if}
  </Inline>
{/snippet}

{#snippet pathCell({ path }: Workspace)}
  <Code title={path}>{basename(path)}</Code>
{/snippet}

{#snippet never()}
  <Text as="em" level="muted">Never</Text>
{/snippet}

{#snippet lastOpenedAtCell({ lastOpenedAt }: Workspace)}
  {#if lastOpenedAt}
    <Text
      as="time"
      datetime={lastOpenedAt.toISOString()}
      title={lastOpenedAt.toLocaleString()}
    >
      {dateToTodaiDate(lastOpenedAt)}
    </Text>
  {:else}
    {@render never()}
  {/if}
{/snippet}

{#snippet lastBackupAtCell({ lastBackupAt }: Workspace)}
  {#if lastBackupAt}
    <Text
      as="time"
      datetime={lastBackupAt.toISOString()}
      title={formatFullDateTime(lastBackupAt)}
    >
      {formatRelativeTime(lastBackupAt)}
    </Text>
  {:else}
    {@render never()}
  {/if}
{/snippet}

{#snippet actionsCell(workspace: Workspace)}
  <Inline as="span" gap="xs" justify="end">
    <IconButton
      icon={IconFolderOpen}
      label={`Switch to ${workspace.name}`}
      disabled={workspace.isActive ||
        !workspace.available ||
        switchWorkspace.isPending}
      onclick={() => switchWorkspace.mutate(workspace)}
    />
    <IconButton
      icon={IconPencilSquare}
      label={`Edit ${workspace.name}`}
      disabled={!workspace.available}
      onclick={() => onEdit(workspace)}
    />
    <!-- Even when unavailable: one of its backups can recreate its database -->
    <IconButton
      icon={IconArchiveBox}
      label={`Backups of ${workspace.name}`}
      onclick={() => goto(`/settings/backups?workspace=${workspace.id}`)}
    />
    <IconButton
      icon={IconTrash}
      variant="danger"
      label={`Remove ${workspace.name}`}
      onclick={() => onRemove(workspace)}
    />
  </Inline>
{/snippet}

<!-- Fixed height, scrolling past it: the cards above keep the free space whatever the number of workspaces -->
<Table
  framed
  class="h-64 shrink-0"
  label="Workspaces"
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
