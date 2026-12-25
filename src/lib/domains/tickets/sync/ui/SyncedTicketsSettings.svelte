<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/atoms/Button.svelte";
import { bulkEditQueryOptions } from "../../bulkEdit/api/queries";
import BulkEditSettingsModal from "../../bulkEdit/ui/BulkEditSettingsModal.svelte";
import { ticketStatusesQueryOptions } from "../api/queries";
import { anyOf } from "../model/messages";
import TicketSetupModal from "./TicketSetupModal.svelte";
import TicketStatusesModal from "./TicketStatusesModal.svelte";

/** The database of the synced tickets of the active workspace, their statuses that are almost done, and what a bulk edit changes, to change: in the integrations settings. */
const chantiers = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(chantiers.data?.tickets);
const query = createQuery(() => ticketStatusesQueryOptions);
const statuses = $derived(query.data?.statuses ?? []);
const almostDone = $derived(statuses.filter((it) => it.isAlmostDone));
const bulkEdit = createQuery(() => bulkEditQueryOptions);
let showBulkEdit = $state(false);
let showSetup = $state(false);
let showStatuses = $state(false);
</script>

<!-- They come with the chantiers: nothing to tell without their database -->
{#if chantiers.data}
  <section class="synced" aria-labelledby="synced-tickets-title">
    <h4 id="synced-tickets-title" class="title">Synced tickets</h4>
    {#if setup}
      <div class="line">
        <p class="text">
          <span class="font-medium text-white">{setup.title || "Untitled"}</span>:
          finished when {setup.statusColumn.name} is
          {anyOf(setup.finishedOptions)}
        </p>
        <Button variant="secondary" size="xs" onclick={() => (showSetup = true)}>
          Change…
        </Button>
      </div>
      <!-- Notion tells them with the first synced tickets -->
      {#if statuses.length > 0}
        <div class="line">
          <p class="text">
            {#if almostDone.length > 0}
              Almost done when {setup.statusColumn.name} is
              {anyOf(almostDone)}
            {:else}
              No status counts as almost done
            {/if}
          </p>
          <Button
            variant="secondary"
            size="xs"
            aria-label="Change the almost done statuses…"
            onclick={() => (showStatuses = true)}
          >
            Change…
          </Button>
        </div>
      {/if}
      {#if bulkEdit.data}
        <div class="line">
          <p class="text">
            {#if bulkEdit.data.options.length > 0}
              Bulk edit sets {bulkEdit.data.column.name} to
              {anyOf(bulkEdit.data.options)}
            {:else}
              Bulk edit: no status to set {bulkEdit.data.column.name} to yet
            {/if}
          </p>
          <Button
            variant="secondary"
            size="xs"
            aria-label="Change the bulk edit…"
            onclick={() => (showBulkEdit = true)}
          >
            Change…
          </Button>
        </div>
      {/if}
      <p class="hint">
        Their status in Notion completes them. Start or stop it from the page of
        each chantier or sprint.
      </p>
    {:else}
      <p class="hint">
        To get the tickets of a chantier or of a sprint from Notion, turn on
        “Sync the tickets from Notion” on its page.
      </p>
    {/if}
  </section>
{/if}
{#if showSetup}
  <TicketSetupModal bind:show={showSetup} />
{/if}
{#if showBulkEdit}
  <BulkEditSettingsModal bind:show={showBulkEdit} />
{/if}
{#if showStatuses}
  <TicketStatusesModal bind:show={showStatuses} />
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .synced {
    @apply flex flex-col gap-2 border-t border-white/6 pt-3;
  }

  .title {
    @apply text-[13px]/5 font-medium text-white;
  }

  .line {
    @apply flex items-center gap-2;
  }

  .text {
    @apply min-w-0 flex-1 text-[13px]/5 text-slate-300;
  }

  .hint {
    @apply text-xs/5 text-slate-400;
  }
</style>
