<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { untrack } from "svelte";
import { NotionColorDot } from "#core/integrations";
import Badge from "#shared/ui/atoms/Badge.svelte";
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldRadio from "#shared/ui/molecules/FieldRadio.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import LoadingState from "#shared/ui/organisms/LoadingState.svelte";
import Modal from "#shared/ui/organisms/Modal.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import {
  createDeleteNotionDoneRuleMutation,
  createSetNotionDoneRuleMutation,
} from "../api/mutations";
import {
  notionColumnsQueryOptions,
  notionDoneRulesQueryOptions,
} from "../api/queries";
import {
  columnKindName,
  DEFAULT_RULE,
  preselectedColumn,
  preselectedOptions,
  ruleFor,
} from "../model/rules";

/** Sets which values of which column of a Notion database mean its pages are done. */
type NotionDoneRuleModalProps = {
  /** Bindable. */
  show: boolean;
  /** The database's data source, in Notion's terms. */
  dataSourceId: string;
  /** Its title as known, until Notion tells it. */
  databaseTitle?: string;
};
let {
  show = $bindable(),
  dataSourceId,
  databaseTitle,
}: NotionDoneRuleModalProps = $props();

const columnsQuery = createQuery(() => ({
  ...notionColumnsQueryOptions(dataSourceId),
  enabled: show,
}));
const rules = createQuery(() => notionDoneRulesQueryOptions);
const rule = $derived(
  rules.data?.find((rule) => rule.dataSourceId === dataSourceId),
);
const close = () => (show = false);
const save = createSetNotionDoneRuleMutation({ onSuccess: close });
const reset = createDeleteNotionDoneRuleMutation({ onSuccess: close });

const columns = $derived(columnsQuery.data?.columns ?? []);
const title = $derived(
  columnsQuery.data?.title || databaseTitle || "this database",
);

/** The column picked, by its property's ID. */
let pickedId = $state<string | null>(null);
/** The options meaning done, by their ID. */
let doneIds = $state<string[]>([]);
const picked = $derived(
  columns.find((column) => column.propertyId === pickedId),
);

// Fresh each time it's opened: the database's columns may have changed in Notion
$effect(() => {
  if (!show) {
    pickedId = null;
    return;
  }
  untrack(() => {
    save.reset();
    reset.reset();
  });
});
// Preselected once the columns are known: the rule's, if any
$effect(() => {
  if (!show || columns.length === 0) return;
  untrack(() => {
    if (pickedId !== null) return;
    const column = preselectedColumn(columns, rule);
    pickedId = column?.propertyId ?? null;
    doneIds = column ? preselectedOptions(column, rule) : [];
  });
});

const pick = (propertyId: string) => {
  pickedId = propertyId;
  const column = columns.find((column) => column.propertyId === propertyId);
  doneIds = column ? preselectedOptions(column, rule) : [];
};

const setDone = (optionId: string, done: boolean) => {
  doneIds = done
    ? [...doneIds, optionId]
    : doneIds.filter((id) => id !== optionId);
};

const next = $derived(picked && ruleFor(dataSourceId, title, picked, doneIds));
const busy = $derived(save.isPending || reset.isPending);

const submit = () => {
  if (next && !busy) save.mutate(next);
};
</script>

<Modal
  title="When is a page of {title} done?"
  bind:show
  onSubmit={submit}
>
  <Text level="muted">
    By default, a page is done once {DEFAULT_RULE}. Pick another column, and
    the values meaning done: the tickets linked to its pages then offer “mark as
    done” once they hold one. Nothing is ever completed on its own.
  </Text>

  {#if columnsQuery.isPending}
    <LoadingState size="sm" label="Asking Notion for its columns…" />
  {:else if columnsQuery.isError}
    <ErrorBanner
      title="Could not ask Notion for its columns"
      error={columnsQuery.error}
    />
  {:else if columns.length === 0}
    <Text level="muted">
      {title} has no status, select, multi-select or checkbox column: its
      pages can only be done as Notion's Status tells.
    </Text>
  {:else}
    <FieldRadio
      label="Column"
      variant="card"
      options={columns.map(({ propertyId, name }) => ({
        value: propertyId,
        label: name,
      }))}
      bind:value={
        () => pickedId ?? "",
        (propertyId) => pick(propertyId)
      }
    >
      {#snippet trailing(_, index)}
        <Badge variant="outline" size="sm">
          {columnKindName(columns[index].kind)}
        </Badge>
      {/snippet}
    </FieldRadio>

    {#if picked?.kind === "checkbox"}
      <Text level="muted">Its pages are done once {picked.name} is checked.</Text>
    {:else if picked && picked.options.length === 0}
      <Text level="muted">{picked.name} has no options yet.</Text>
    {:else if picked}
      <FieldSet legend={`Done when ${picked.name} is`}>
        <!-- Two columns of options, as a board's columns are often a handful -->
        <div class="grid grid-cols-2 gap-x-4 gap-y-1">
          {#each picked.options as option (option.id)}
            <FieldCheckbox
              bind:checked={
                () => doneIds.includes(option.id),
                (done) => setDone(option.id, done)
              }
            >
              {#snippet label()}
                <Inline as="span" gap="sm" class="min-h-6">
                  <NotionColorDot color={option.color} />
                  <Text as="span" truncate>{option.name}</Text>
                </Inline>
              {/snippet}
            </FieldCheckbox>
          {/each}
        </div>
      </FieldSet>
    {/if}
  {/if}

  {#if save.isError}
    <ErrorBanner
      title="Could not save the rule"
      error={save.error}
      onDismiss={() => save.reset()}
    />
  {/if}
  {#if reset.isError}
    <ErrorBanner
      title="Could not reset the rule"
      error={reset.error}
      onDismiss={() => reset.reset()}
    />
  {/if}
  {#snippet actions()}
    {#if rule}
      <Button
        variant="ghost"
        class="mr-auto"
        disabled={busy}
        onclick={() => reset.mutate(dataSourceId)}
      >
        Use Notion's Status
      </Button>
    {/if}
    <Button variant="ghost" onclick={close}>Cancel</Button>
    <Button type="submit" disabled={!next || busy} pending={save.isPending}>
      Save
    </Button>
  {/snippet}
</Modal>
