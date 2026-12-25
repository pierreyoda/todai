<script lang="ts">
import { NotionColorDot } from "#core/integrations";
import type { NotionName } from "#domains/planning";
import Text from "#shared/ui/atoms/Text.svelte";
import DescriptionList from "#shared/ui/molecules/DescriptionList.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
import { pickedTickets, suggestedFinished } from "../model/setup";
import type { NotionTickets, TicketColumns } from "../model/types";

/** Which columns of a Notion database tell what of a ticket. Starts from those suggested. */
type TicketColumnsFormProps = {
  id: string;
  dataSourceId: string;
  columns: TicketColumns;
  /** Each time what's picked changes: `null` while something is missing. */
  onPicked: (setup: NotionTickets | null) => void;
  onSubmit: () => void;
};
const {
  id,
  dataSourceId,
  columns,
  onPicked,
  onSubmit,
}: TicketColumnsFormProps = $props();

// svelte-ignore state_referenced_locally: changed here
let picked = $state({ ...columns.suggested });
// svelte-ignore state_referenced_locally: the same
let finishedIds = $state(suggestedFinished(columns, picked.status));
const status = $derived(
  columns.status.find((column) => column.id === picked.status),
);

$effect(() => {
  onPicked(pickedTickets(dataSourceId, columns, { ...picked, finishedIds }));
});

const setFinished = (optionId: string, isFinished: boolean) => {
  finishedIds = isFinished
    ? [...finishedIds, optionId]
    : finishedIds.filter((id) => id !== optionId);
};

const optionsOf = (names: readonly NotionName[], none?: string) => [
  ...(none === undefined ? [] : [{ value: null, label: none }]),
  ...names.map(({ id, name }) => ({ value: id, label: name })),
];

/** Those that can be left out. */
const OTHERS = [
  { key: "people", label: "People" },
  { key: "weight", label: "Weight, in points" },
  { key: "pullRequests", label: "Pull requests" },
] as const;
</script>

<Form {id} {onSubmit}>
  <Card padding="md">
    <DescriptionList
      items={[{ label: "Database", value: columns.title || "Untitled" }]}
    />
  </Card>
  <!-- Only one in most databases -->
  {#if columns.chantier.length > 1 || !picked.chantier}
    <FieldSelect
      label="Chantiers of a ticket"
      options={optionsOf(
        columns.chantier,
        picked.chantier ? undefined : "Pick a column…",
      )}
      bind:value={picked.chantier}
    />
  {/if}
  {#if columns.status.length === 0}
    <InlineMessage tone="warning" role="alert">
      This database has no status or select column, which todai needs to know
      which tickets are finished.
    </InlineMessage>
  {:else}
    <FieldSelect
      label="Status"
      options={optionsOf(columns.status, status ? undefined : "Pick a column…")}
      bind:value={
        () => picked.status,
        (value) => {
          picked.status = value;
          finishedIds = suggestedFinished(columns, value);
        }
      }
    />
  {/if}
  {#if status}
    <FieldSet
      legend={`Finished when ${status.name} is`}
      error={finishedIds.length === 0
        ? "Pick at least one: todai completes the tickets that have it."
        : undefined}
    >
      <div class="@container">
        <div class="grid grid-cols-2 gap-x-4 gap-y-1 @2xl:grid-cols-3">
          {#each status.options as option (option.id)}
            <FieldCheckbox
              bind:checked={
                () => finishedIds.includes(option.id),
                (isFinished) => setFinished(option.id, isFinished)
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
      </div>
    </FieldSet>
  {/if}
  <div class="grid grid-cols-3 gap-4">
    {#each OTHERS as { key, label } (key)}
      <FieldSelect
        {label}
        options={optionsOf(columns[key], "None")}
        disabled={columns[key].length === 0}
        bind:value={picked[key]}
      />
    {/each}
  </div>
  {#if !picked.people}
    <Text size="small" level="muted">
      Without people, your backlog only shows the synced tickets assigned to you
      in todai.
    </Text>
  {/if}
</Form>
