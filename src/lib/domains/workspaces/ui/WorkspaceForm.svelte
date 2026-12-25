<script lang="ts" module>
export type WorkspaceFormData = Pick<Workspace, "name" | "path">;
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import type { Workspace } from "../model/types";
  import FieldText from "#shared/ui/molecules/FieldText.svelte";
  import Form from "#shared/ui/organisms/Form.svelte";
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

<Form
  stacked
  onSubmit={() => {
    if (valid) onSubmit({ name: editedName, path: editedPath });
  }}
>
  <FieldText bind:value={editedName} label="Name" />
  {#if !data}
    <WorkspacePathField
      bind:path={editedPath}
      bind:picking={editingPath}
      name={editedName}
    />
  {/if}
  {#snippet actions()}
    <Button type="submit" disabled={!valid}>
      {submitLabel ?? (data ? "Update" : "Create")}
    </Button>
  {/snippet}
</Form>
