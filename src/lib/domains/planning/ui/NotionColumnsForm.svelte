<script lang="ts">
import { notionHue } from "#core/integrations";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import FieldCheckbox from "#shared/ui/molecules/FieldCheckbox.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import FieldSet from "#shared/ui/molecules/FieldSet.svelte";
import InlineMessage from "#shared/ui/molecules/InlineMessage.svelte";
import Form from "#shared/ui/organisms/Form.svelte";
import { pickedDatabase } from "../model/notionImport";
import type {
  DatabaseColumns,
  NotionDatabase,
  NotionName,
} from "../model/notionTypes";

/** Which columns of a Notion database tell what of a chantier. Starts from those suggested: they're set once. */
type NotionColumnsFormProps = {
  /** For the button that submits it, elsewhere. */
  id: string;
  dataSourceId: string;
  columns: DatabaseColumns;
  /** Each time what's picked changes: `null` while something is missing. */
  onPicked: (database: NotionDatabase | null) => void;
  onSubmit: () => void;
};
const {
  id,
  dataSourceId,
  columns,
  onPicked,
  onSubmit,
}: NotionColumnsFormProps = $props();

const suggestedFinished = (status: string | null) =>
  columns.status.find((column) => column.id === status)?.suggestedFinished ??
  [];

// svelte-ignore state_referenced_locally: changed here
let picked = $state({ ...columns.suggested });
// svelte-ignore state_referenced_locally: the same
let finishedIds = $state([...suggestedFinished(picked.status)]);
const status = $derived(
  columns.status.find((column) => column.id === picked.status),
);

$effect(() => {
  onPicked(
    pickedDatabase({ dataSourceId }, columns, { ...picked, finishedIds }),
  );
});

const toggleFinished = (id: string) => {
  finishedIds = finishedIds.includes(id)
    ? finishedIds.filter((other) => other !== id)
    : [...finishedIds, id];
};

const columnOptions = (names: readonly NotionName[]) =>
  names.map(({ id, name }) => ({ value: id, label: name }));

/** The other columns, which can be left out. */
const OTHERS = [
  { key: "type", label: "Type" },
  { key: "lead", label: "Lead" },
  { key: "due", label: "Due day" },
  { key: "ticketCount", label: "Number of tickets" },
] as const;
</script>

{#if columns.status.length === 0}
  <InlineMessage tone="warning" role="alert">
    This database has no status or select column, which todai needs to know which
    chantiers are finished. Pick another one.
  </InlineMessage>
{:else}
  <Form {id} {onSubmit} gap="xl">
    <FieldSelect
      label="Status"
      options={columnOptions(columns.status)}
      placeholder="Pick a column…"
      bind:value={
        () => picked.status,
        (value) => {
          picked.status = value;
          finishedIds = [...suggestedFinished(value)];
        }
      }
    />
    {#if status}
      <FieldSet legend="Finished when {status.name} is">
        {#if status.options.length === 0}
          <Text size="small" level="muted">{status.name} has no values yet.</Text>
        {:else}
          <div class="@container">
            <div class="grid grid-cols-2 gap-x-4 gap-y-1 @2xl:grid-cols-3">
              {#each status.options as option (option.id)}
                <FieldCheckbox
                  value={option.id}
                  checked={finishedIds.includes(option.id)}
                  onchange={() => toggleFinished(option.id)}
                >
                  {#snippet label()}
                    <Dot hue={notionHue(option.color)} class="mr-1" />
                    {option.name}
                  {/snippet}
                </FieldCheckbox>
              {/each}
            </div>
          </div>
          {#if finishedIds.length === 0}
            <InlineMessage tone="warning" variant="plain">
              Pick at least one: todai completes the chantiers that have it.
            </InlineMessage>
          {/if}
        {/if}
      </FieldSet>
    {/if}
    <FieldSet legend="Also show, if you like">
      <div class="grid grid-cols-2 gap-4">
        {#each OTHERS as { key, label } (key)}
          <FieldSelect
            {label}
            options={[
              { value: null, label: "None" },
              ...columnOptions(columns[key]),
            ]}
            disabled={columns[key].length === 0}
            bind:value={picked[key]}
          />
        {/each}
      </div>
    </FieldSet>
  </Form>
{/if}
