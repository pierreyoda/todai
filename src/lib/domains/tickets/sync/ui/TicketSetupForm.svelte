<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import FieldSelect from "#shared/ui/molecules/FieldSelect.svelte";
import ErrorBanner from "#shared/ui/organisms/ErrorBanner.svelte";
import { ticketSetupChoicesQueryOptions } from "../api/queries";
import type { NotionTickets } from "../model/types";
import TicketColumnsForm from "./TicketColumnsForm.svelte";

/** Picks the Notion database that the tickets come from, then which of its columns tell what: all of it is suggested. */
type TicketSetupFormProps = {
  /** For the button that submits it, elsewhere. */
  id: string;
  /** Each time what's picked changes: `null` while something is missing. */
  onPicked: (setup: NotionTickets | null) => void;
  onSubmit: () => void;
};
const { id, onPicked, onSubmit }: TicketSetupFormProps = $props();

const chantiers = createQuery(() => notionDatabaseQueryOptions);
/** The database that the user picked: the suggested one until then. */
let picked = $state<string | null>(null);
const choices = createQuery(() => ticketSetupChoicesQueryOptions(picked));
const databases = $derived(choices.data?.databases ?? []);
</script>

{#if choices.isPending}
  <p class="hint" role="status">Asking Notion for your tickets…</p>
{:else if choices.isError}
  <ErrorBanner
    title="Could not read the databases of Notion"
    error={choices.error}
    action={{ label: "Try again", onClick: () => void choices.refetch() }}
  />
{:else if choices.data.columns && choices.data.dataSourceId}
  {@const { columns, dataSourceId } = choices.data}
  {#if databases.length > 1}
    <FieldSelect
      label="Relation of the chantiers to their tickets"
      options={databases.map(({ dataSourceId, name }) => ({
        value: dataSourceId,
        label: name,
      }))}
      bind:value={
        () => dataSourceId,
        (value) => {
          onPicked(null);
          picked = value;
        }
      }
    />
  {/if}
  {#key dataSourceId}
    <TicketColumnsForm {id} {dataSourceId} {columns} {onPicked} {onSubmit} />
  {/key}
{:else}
  <div class="flex flex-col items-start gap-3">
    <p class="hint" role="alert">
      The {chantiers.data?.database.title || "Untitled"} database has no relation
      to tickets. Add one in Notion, then try again.
    </p>
    <Button
      variant="secondary"
      size="sm"
      disabled={choices.isFetching}
      onclick={() => choices.refetch()}
    >
      Try again
    </Button>
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .hint {
    @apply text-[13px]/5 text-slate-400;
  }
</style>
