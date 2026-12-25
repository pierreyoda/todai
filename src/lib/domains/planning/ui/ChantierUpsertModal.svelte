<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ConfirmButton from "#shared/ui/molecules/ConfirmButton.svelte";
import FieldColor from "#shared/ui/molecules/FieldColor.svelte";
import FieldText from "#shared/ui/molecules/FieldText.svelte";
import FieldTextArea from "#shared/ui/molecules/FieldTextArea.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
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

const formId = $props.id();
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

const submit = () => {
  if (!valid || !color) return;
  save.mutate({ id: existing?.id, fields: { name, description, color } });
};
</script>

<Modal
  title={existing ? `Edit ${existing.name}` : "Create a chantier"}
  bind:show
>
  <!-- Beside the link to Notion, which has its own form -->
  <Form id={formId} onSubmit={submit} pending={save.isPending}>
    {#if existing?.notion}
      <Text level="muted">
        Its name and its status come from Notion: change them there. Its color
        and its notes are only in todai.
      </Text>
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
    <FieldColor hideLabel bind:value={color} />
  </Form>
  {#if existing}
    <ChantierNotionLink chantier={existing} onDone={() => (show = false)} />
    <Text size="small" level="muted">
      Deleting it keeps its tickets, without a
      chantier{existing.notion ? ", and its page in Notion" : ""}.
    </Text>
  {/if}
  {#if error}
    <ErrorBanner
      title={remove.error ? "Could not delete the chantier" : "Could not save the chantier"}
      {error}
    />
  {/if}
  {#snippet actions()}
    {#if existing}
      <ConfirmButton
        variant="danger"
        class="mr-auto"
        disabled={remove.isPending}
        onclick={() => remove.mutate(existing.id)}
      >
        Delete
      </ConfirmButton>
    {/if}
    <Button
      type="submit"
      form={formId}
      disabled={!valid}
      pending={save.isPending}
    >
      {existing ? "Update" : "Create"}
    </Button>
  {/snippet}
</Modal>
