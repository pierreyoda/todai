<script lang="ts">
import { NotionColorDot } from "#core/integrations";
import type { NotionName } from "#domains/planning";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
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

<form
  {id}
  class="form"
  onsubmit={(event) => {
    event.preventDefault();
    onSubmit();
  }}
>
  <p class="database">
    <span class="text-slate-400">Database</span>
    <span class="ml-2 font-medium text-white">{columns.title || "Untitled"}</span>
  </p>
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
    <p class="hint needed" role="alert">
      This database has no status or select column, which todai needs to know
      which tickets are finished.
    </p>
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
    <fieldset class="group">
      <legend class="legend">Finished when {status.name} is</legend>
      <div class="options">
        {#each status.options as option (option.id)}
          <label class="option">
            <input type="checkbox" value={option.id} bind:group={finishedIds} />
            <NotionColorDot color={option.color} />
            <span class="min-w-0 truncate">{option.name}</span>
          </label>
        {/each}
      </div>
      {#if finishedIds.length === 0}
        <p class="hint needed">
          Pick at least one: todai completes the tickets that have it.
        </p>
      {/if}
    </fieldset>
  {/if}
  <div class="others">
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
    <p class="hint">
      Without people, your backlog only shows the synced tickets assigned to you
      in todai.
    </p>
  {/if}
</form>

<style lang="postcss">
  @reference "tailwindcss";

  .form {
    @apply flex flex-col gap-5;
  }

  .database {
    @apply truncate rounded-lg bg-white/3 px-3 py-2 text-sm/5 ring-1 ring-white/10;
  }

  .group {
    @apply m-0 flex min-w-0 flex-col gap-2 border-0 p-0;
  }

  .legend {
    @apply mb-2 p-0 text-sm/5 font-medium text-slate-300;
  }

  .options {
    @apply grid grid-cols-2 gap-x-4 gap-y-1 lg:grid-cols-3;
  }

  .option {
    @apply flex min-w-0 cursor-pointer items-center gap-2 rounded-md px-1 py-1 text-sm/5 text-slate-200 hover:bg-white/5;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  .others {
    @apply grid grid-cols-3 gap-4;
  }

  .hint {
    @apply text-[13px]/5 text-slate-400;

    &.needed {
      @apply text-amber-300;
    }
  }
</style>
