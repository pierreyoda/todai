<script lang="ts">
import Modal from "#shared/ui/organisms/Modal.svelte";
import {
  createAddTagMutation,
  createDeleteTagMutation,
  createUpdateTagMutation,
} from "../api/mutations";
import type { Tag } from "../model/types";
import TagForm from "./TagForm.svelte";

type TagUpsertModalProps = {
  show: boolean;
} & (
  | {
      existingTag: Tag;
      mode?: "all" | "color";
    }
  | {
      existingTag?: never;
      mode?: "all";
    }
);
let {
  show = $bindable(),
  existingTag,
  mode = "all",
}: TagUpsertModalProps = $props();

const close = () => (show = false);
const createTag = createAddTagMutation({ onSuccess: close });
const updateTag = createUpdateTagMutation({ onSuccess: close });
const deleteTag = createDeleteTagMutation({ onSuccess: close });

const title = $derived.by(() => {
  if (!existingTag) return "Create a new tag";
  return mode === "color"
    ? `Edit ${existingTag.name} color`
    : `Edit ${existingTag.name}`;
});
</script>

<Modal {title} size="sm" bind:show>
  {#if existingTag}
    <TagForm
      {mode}
      data={{ name: existingTag.name, color: existingTag.color }}
      onSubmit={(name, color) =>
        updateTag.mutate({ id: existingTag.id, name, color })}
      onDelete={() => deleteTag.mutate(existingTag.id)}
    />
  {:else}
    <TagForm
      mode="all"
      onSubmit={(name, color) => createTag.mutate({ name, color })}
    />
  {/if}
</Modal>
