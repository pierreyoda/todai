<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { SvelteMap } from "svelte/reactivity";
import { NotionColorDot } from "#core/integrations";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import { notionColumnsQueryOptions } from "../../links/api/queries";
import { createSetBulkEditMutation } from "../api/mutations";
import { bulkEditQueryOptions } from "../api/queries";
import { editableColumns, lostFrom } from "../model/settings";
import SelectionBox from "./SelectionBox.svelte";

/** Picks what a bulk edit changes in Notion: a column, and what it can be set to. To be mounted while shown only. */
type BulkEditSettingsModalProps = {
  /** Bindable. */
  show: boolean;
};
let { show = $bindable() }: BulkEditSettingsModalProps = $props();

const formId = $props.id();
const saved = createQuery(() => bulkEditQueryOptions);
const database = createQuery(() => notionDatabaseQueryOptions);
const dataSourceId = $derived(database.data?.tickets?.dataSourceId);
const schema = createQuery(() => ({
  ...notionColumnsQueryOptions(dataSourceId ?? ""),
  enabled: !!dataSourceId,
}));

const columns = $derived(editableColumns(schema.data?.columns ?? []));
/** `null` until another one is picked. */
let pickedColumnId = $state<string | null>(null);
const column = $derived(
  columns.find(
    ({ propertyId }) =>
      propertyId === (pickedColumnId ?? saved.data?.column.id),
  ),
);
/** The options as changed here, by column. */
const changed = new SvelteMap<string, readonly string[]>();
const pickedIds = $derived.by((): readonly string[] => {
  if (!column) return [];
  const ofSaved =
    saved.data?.column.id === column.propertyId ? saved.data.options : [];
  return changed.get(column.propertyId) ?? ofSaved.map(({ id }) => id);
});
const picked = $derived(
  column?.options.filter(({ id }) => pickedIds.includes(id)) ?? [],
);
const lost = $derived(
  saved.data && schema.data ? lostFrom(saved.data, columns) : null,
);

const toggle = (id: string) => {
  if (!column) return;
  changed.set(
    column.propertyId,
    pickedIds.includes(id)
      ? pickedIds.filter((it) => it !== id)
      : [...pickedIds, id],
  );
};

const close = () => (show = false);
const save = createSetBulkEditMutation({ onSuccess: close });
const onsubmit = (event: SubmitEvent) => {
  event.preventDefault();
  if (!column || save.isPending) return;
  save.mutate({
    column: { id: column.propertyId, name: column.name },
    options: picked,
  });
};

const error = $derived(schema.error ?? saved.error ?? database.error);
</script>

<Modal bind:show>
  {#snippet header()}
    Bulk edit
  {/snippet}
  <form id={formId} class="form" {onsubmit}>
    <p class="intro">
      What you can change in Notion for several tickets at once, from a sprint
      or a chantier. Only for you, in this workspace.
    </p>
    {#if error}
      <ErrorBanner
        title="Could not read the columns in Notion"
        {error}
        action={{ label: "Try again", onClick: () => schema.refetch() }}
      />
    {:else if !schema.data || !saved.data}
      <p class="intro" role="status">Reading the columns in Notion…</p>
    {:else}
      {#if lost}
        <p class="lost" role="status">{lost}</p>
      {/if}
      <FieldSelect
        label="Column"
        options={columns.map(({ propertyId, name }) => ({
          value: propertyId,
          label: name,
        }))}
        bind:value={() => column?.propertyId ?? null, (id) => (pickedColumnId = id)}
      />
      {#if column}
        <fieldset class="options">
          <legend class="legend">Can be set to</legend>
          <div class="scroll-area">
            {#each column.options as option (option.id)}
              <label class="option">
                <SelectionBox
                  checked={pickedIds.includes(option.id)}
                  onchange={() => toggle(option.id)}
                />
                <NotionColorDot color={option.color} />
                <span class="name">{option.name}</span>
              </label>
            {:else}
              <p class="intro">This column has no options in Notion.</p>
            {/each}
          </div>
        </fieldset>
      {/if}
    {/if}
    {#if save.isError}
      <ErrorBanner
        title="Could not save the bulk edit"
        error={save.error}
        onDismiss={() => save.reset()}
      />
    {/if}
  </form>
  {#snippet actions()}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" form={formId} disabled={!column || save.isPending}>
      Save
    </Button>
  {/snippet}
</Modal>

<style lang="postcss">
  @reference "tailwindcss";

  .form {
    @apply flex flex-col gap-4;
  }

  .intro {
    @apply text-sm/6 text-slate-400;
  }

  .lost {
    @apply text-sm/6 text-amber-200;
  }

  .legend {
    @apply mb-1.5 text-sm font-medium text-slate-300;
  }

  /* Its padding is for the outlines */
  .scroll-area {
    @apply -m-1 flex max-h-[clamp(8rem,100dvh-26rem,28rem)] flex-col gap-1 overflow-y-auto overscroll-contain p-1;
  }

  .option {
    @apply flex shrink-0 cursor-pointer items-center gap-2.5 rounded-lg bg-white/3 px-3 py-2 ring-1 ring-white/10 ring-inset hover:bg-white/6;
  }

  .name {
    @apply min-w-0 flex-1 truncate text-sm/5 text-white;
  }
</style>
