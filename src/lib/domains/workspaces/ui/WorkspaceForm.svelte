<script lang="ts" module>
export type WorkspaceFormData = Pick<Workspace, "name" | "path">;
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import type { Workspace } from "../model/types";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import { isValidPath } from "#shared/utils/paths.ts";
  import WorkspacePathField from "./WorkspacePathField.svelte";

  type WorkspaceFormProps = (
    | {
        /** Editing an existing Workspace. */
        data: WorkspaceFormData;
        initialName?: never;
      }
    | {
        /** Creating a new Workspace. */
        data?: never;
        /** Its name to start with, e.g. suggested from the backup it's restored from. */
        initialName?: string;
      }
  ) & {
    /** "Update" or "Create" by default. */
    submitLabel?: string;
    onSubmit: (submittedData: WorkspaceFormData) => void;
  };
  const { data, initialName, submitLabel, onSubmit }: WorkspaceFormProps =
    $props();

  let editedName = $state(data?.name ?? initialName ?? "");
  let editedPath = $state(data?.path ?? "");
  let editingPath = $state(false);
  const valid = $derived(
    editedName.trim().length > 0 && !editingPath && isValidPath(editedPath),
  );
</script>

<div class="container">
  <FieldText bind:value={editedName} label="Name" />
  {#if !data}
    <WorkspacePathField
      bind:path={editedPath}
      bind:picking={editingPath}
      name={editedName}
    />
  {/if}
  <Button
    type="submit"
    disabled={!valid}
    onclick={() => {
      if (!valid) return;
      onSubmit({
        name: editedName,
        path: editedPath,
      });
    }}
  >
    {#if submitLabel}
      {submitLabel}
    {:else if data}
      Update
    {:else}
      Create
    {/if}
  </Button>
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .container {
    @apply flex flex-col gap-4 w-full;
  }
</style>
