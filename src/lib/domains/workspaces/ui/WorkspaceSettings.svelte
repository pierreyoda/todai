<script lang="ts">
import { open } from "@tauri-apps/plugin-dialog";
import IconTile from "#shared/ui/atoms/IconTile.svelte";
import Pressable from "#shared/ui/atoms/Pressable.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import IconFolderOpen from "#shared/ui/icons/IconFolderOpen.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import SettingsPage from "#shared/ui/wrappers/SettingsPage.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import {
  createImportWorkspaceMutation,
  createRemoveWorkspaceMutation,
} from "../api/mutations";
import { PREVIOUS_VERSION } from "../model/previousVersion";
import type { Workspace } from "../model/types";
import WorkspaceRemoveModal from "./WorkspaceRemoveModal.svelte";
import WorkspacesTable from "./WorkspacesTable.svelte";
import WorkspaceUpsertModal from "./WorkspaceUpsertModal.svelte";

type WorkspaceSettingsProps = {
  activeWorkspace: Workspace | null;
  workspaces: readonly Workspace[];
};
const { activeWorkspace, workspaces }: WorkspaceSettingsProps = $props();
const onlyNew = $derived(!activeWorkspace || workspaces.length === 0);

const importWorkspaceMutation = createImportWorkspaceMutation();
const removeWorkspaceMutation = createRemoveWorkspaceMutation({
  onSuccess: () => (showRemoveDialog = false),
});

let showUpsertDialog = $state(false);
/** Created if `null`. */
let editedWorkspace = $state<Workspace | null>(null);
const openUpsertDialog = (workspace: Workspace | null) => {
  editedWorkspace = workspace;
  showUpsertDialog = true;
};

let importingWorkspace = $state(false);
const importWorkspace = async () => {
  if (importingWorkspace || importWorkspaceMutation.isPending) return;
  importingWorkspace = true;
  const path = await open({
    filters: [{ name: "Todai Workspace", extensions: ["sqlite3"] }],
  });
  importingWorkspace = false;
  if (!path) return;
  importWorkspaceMutation.mutate(path);
};

let showRemoveDialog = $state(false);
/** Kept once closed, so that the modal doesn't lose its content while closing. */
let removedWorkspace = $state<Workspace | null>(null);
const openRemoveDialog = (workspace: Workspace) => {
  removedWorkspace = workspace;
  showRemoveDialog = true;
};
</script>

<SettingsPage width="full" title={onlyNew ? "Create a Workspace" : "Workspaces"}>
  <!-- Why the app opened on this page -->
  {#if activeWorkspace?.previousSchema}
    <ErrorBanner
      title={`Can't open “${activeWorkspace.name}”`}
      error={PREVIOUS_VERSION.description}
      hint="Until then, create or select another workspace."
    />
  {/if}
  <!-- Centered together. Fixed width: otherwise an error banner's long message would widen it. -->
  <Stack gap="md" class="my-auto w-72 self-center">
    <Pressable shape="card" onclick={() => openUpsertDialog(null)}>
      <span class="my-7 flex flex-col items-center gap-4">
        <IconTile icon={IconPlus} tone="accent" shape="circle" size="lg" />
        <Text as="span" size="control" level="strong" weight="medium">
          Create a new Workspace
        </Text>
      </span>
    </Pressable>
    <Pressable
      shape="card"
      title="Import an existing Workspace"
      aria-label="Import an existing Workspace"
      disabled={importingWorkspace || importWorkspaceMutation.isPending}
      onclick={importWorkspace}
    >
      <Inline as="span" gap="md" justify="center">
        <IconTile icon={IconFolderOpen} tone="info" shape="circle" size="md" />
        <Text as="span" size="control" level="strong" weight="medium">Import</Text>
      </Inline>
    </Pressable>
    {#if importWorkspaceMutation.isError}
      <ErrorBanner
        title="Could not import the workspace"
        error={importWorkspaceMutation.error}
        onDismiss={() => importWorkspaceMutation.reset()}
      />
    {/if}
  </Stack>
  {#if workspaces.length > 0}
    <WorkspacesTable
      {workspaces}
      onEdit={openUpsertDialog}
      onRemove={openRemoveDialog}
    />
  {/if}
</SettingsPage>
{#if removedWorkspace}
  {@const workspace = removedWorkspace}
  <WorkspaceRemoveModal
    bind:show={showRemoveDialog}
    {workspace}
    onDelete={(deleteBackups) =>
      removeWorkspaceMutation.mutate({ workspace, deleteBackups })}
  />
{/if}
<!-- Recreated for each workspace, as the form only reads its initial data -->
{#key editedWorkspace}
  {#if editedWorkspace}
    <WorkspaceUpsertModal
      bind:show={showUpsertDialog}
      existing={editedWorkspace}
    />
  {:else}
    <WorkspaceUpsertModal bind:show={showUpsertDialog} />
  {/if}
{/key}
