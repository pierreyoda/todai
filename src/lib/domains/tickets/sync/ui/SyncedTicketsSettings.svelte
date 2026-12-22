<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import { notionDatabaseQueryOptions } from "#domains/planning";
import Button from "#shared/ui/Button.svelte";
import TicketSetupModal from "./TicketSetupModal.svelte";

/** The database of the synced tickets of the active workspace, to change: in the integrations settings. */
const chantiers = createQuery(() => notionDatabaseQueryOptions);
const setup = $derived(chantiers.data?.tickets);
let showSetup = $state(false);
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
          {setup.finishedOptions.map(({ name }) => name).join(" or ")}
        </p>
        <Button style="outline" size="xs" onclick={() => (showSetup = true)}>
          Change…
        </Button>
      </div>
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
