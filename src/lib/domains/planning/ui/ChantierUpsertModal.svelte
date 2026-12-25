<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldColor from "#shared/ui/molecules/FieldColor.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import {
  createDeleteGroupMutation,
  createSaveChantierMutation,
} from "../api/mutations";
import type { Chantier } from "../model/types";
import ChantierNotionLink from "./ChantierNotionLink.svelte";

/**
 * Creates a chantier, or edits one: not its name if it's linked to Notion, where it comes from. To be mounted while shown
 * only: its fields are set once.
 */
type ChantierUpsertModalProps = {
  /** Bindable. */
  show: boolean;
  existing?: Chantier;
  onDeleted?: () => void;
};
let {
  show = $bindable(),
  existing,
  onDeleted,
}: ChantierUpsertModalProps = $props();

// svelte-ignore state_referenced_locally: edited here, then saved
const initial = existing;
let name = $state(initial?.name ?? "");
let description = $state(initial?.description ?? "");
let color = $state(initial?.color ?? null);
const valid = $derived(name.trim().length > 0 && !!color);

const save = createSaveChantierMutation({ onSuccess: () => (show = false) });
const remove = createDeleteGroupMutation("chantier", {
  onSuccess: () => {
    show = false;
    onDeleted?.();
  },
});
const error = $derived(save.error ?? remove.error);

const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (!valid || !color || save.isPending) return;
  save.mutate({ id: existing?.id, fields: { name, description, color } });
};
</script>

<Modal bind:show>
  {#snippet header()}
    {existing ? `Edit ${existing.name}` : "Create a chantier"}
  {/snippet}
  <form class="form" {onsubmit}>
    {#if existing?.notion}
      <p class="text-sm text-slate-400">
        Its name and its status come from Notion: change them there. Its color
        and its notes are only in todai.
      </p>
    {:else}
      <FieldText bind:value={name} label="Name" autocomplete="off" />
    {/if}
    <FieldTextArea
      bind:value={description}
      label={existing?.notion ? "Notes" : "Description"}
      placeholder="In Markdown, if you like"
      mono
      rows={5}
    />
    <FieldColor bind:value={color} />
    {#if error}
      <ErrorBanner
        title={remove.error ? "Could not delete the chantier" : "Could not save the chantier"}
        {error}
      />
    {/if}
    <Button type="submit" disabled={!valid || save.isPending}>
      {existing ? "Update" : "Create"}
    </Button>
    {#if existing}
      <ConfirmButton
        variant="danger"
        disabled={remove.isPending}
        onclick={() => remove.mutate(existing.id)}
      >
        Delete
      </ConfirmButton>
      <p class="hint">
        Deleting it keeps its tickets, without a
        chantier{existing.notion ? ", and its page in Notion" : ""}.
      </p>
    {/if}
  </form>
  {#if existing}
    <ChantierNotionLink chantier={existing} onDone={() => (show = false)} />
  {/if}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .form {
    @apply flex flex-col gap-4;
  }

  .hint {
    @apply -mt-2 text-center text-xs/5 text-slate-400;
  }
</style>
