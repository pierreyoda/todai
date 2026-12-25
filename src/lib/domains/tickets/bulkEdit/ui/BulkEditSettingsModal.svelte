<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { SvelteMap } from "svelte/reactivity";
import { NotionColorDot } from "#core/integrations";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import ListItem from "#shared/ui/molecules/ListItem.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import List from "#shared/ui/organisms/List.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import { notionColumnsQueryOptions } from "../../links/api/queries";
import { createSetBulkEditMutation } from "../api/mutations";
import { bulkEditQueryOptions } from "../api/queries";
import { editableColumns, lostFrom } from "../model/settings";

/** Picks what a bulk edit changes in Notion: a column, and what it can be set to. To be mounted while shown only. */
type BulkEditSettingsModalProps = {
  /** Bindable. */
  show: boolean;
};
let { show = $bindable() }: BulkEditSettingsModalProps = $props();

const uid = $props.id();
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
const submit = () => {
  if (!column || save.isPending) return;
  save.mutate({
    column: { id: column.propertyId, name: column.name },
    options: picked,
  });
};

const error = $derived(schema.error ?? saved.error ?? database.error);
</script>

<Modal title="Bulk edit" bind:show onSubmit={submit}>
  <Text level="muted">
    What you can change in Notion for several tickets at once, from a sprint
    or a chantier. Only for you, in this workspace.
  </Text>
  {#if error}
    <ErrorBanner
      title="Could not read the columns in Notion"
      {error}
      action={{ label: "Try again", onClick: () => schema.refetch() }}
    />
  {:else if !schema.data || !saved.data}
    <LoadingState size="sm" label="Reading the columns in Notion…" />
  {:else}
    {#if lost}
      <InlineMessage tone="warning">{lost}</InlineMessage>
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
      <FieldSet legend="Can be set to">
        <!-- Its padding is for the focus indicators -->
        <ScrollArea
          contained
          padding="xs"
          class="-m-1 max-h-[clamp(8rem,100dvh-26rem,28rem)]"
        >
          <List
            items={column.options}
            gap="xs"
            empty="This column has no options in Notion."
          >
            {#snippet item(option)}
              {@const id = `${uid}-${option.id}`}
              {#snippet leading()}
                <Inline as="span" gap="sm">
                  <Checkbox
                    {id}
                    checked={pickedIds.includes(option.id)}
                    onchange={() => toggle(option.id)}
                  />
                  <NotionColorDot color={option.color} />
                </Inline>
              {/snippet}
              <ListItem
                variant="card"
                size="sm"
                for={id}
                title={option.name}
                {leading}
              />
            {/snippet}
          </List>
        </ScrollArea>
      </FieldSet>
    {/if}
  {/if}
  {#if save.isError}
    <ErrorBanner
      title="Could not save the bulk edit"
      error={save.error}
      onDismiss={() => save.reset()}
    />
  {/if}
  {#snippet actions()}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" disabled={!column} pending={save.isPending}>
      Save
    </Button>
  {/snippet}
</Modal>
