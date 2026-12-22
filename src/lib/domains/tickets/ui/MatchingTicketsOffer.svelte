<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { ClassValue } from "svelte/elements";
import { SvelteSet } from "svelte/reactivity";
import { slide } from "svelte/transition";
import type { Chantier } from "#domains/planning";
import Button from "#shared/ui/Button.svelte";
import IconInbox from "#shared/ui/icons/IconInbox.svelte";
import { createAddMatchingTicketsMutation } from "../api/mutations";
import { matchingTicketsQueryOptions } from "../api/queries";
import { ticketSyncQueryOptions } from "../sync/api/queries";

/**
 * Offers to add to `chantier` the tickets that are of it in Notion, if any. Those that the user leaves out aren't
 * offered for it again.
 */
type MatchingTicketsOfferProps = {
  chantier: Chantier;
  class?: ClassValue;
};
const { chantier, class: extraClass }: MatchingTicketsOfferProps = $props();

const sync = createQuery(() => ticketSyncQueryOptions(chantier.id));
/** Once synced, each page already has its ticket in the chantier. */
const isOffered = $derived(!!chantier.notion && !!sync.data && !sync.data.isOn);
const matching = createQuery(() => ({
  ...matchingTicketsQueryOptions(chantier.id),
  enabled: isOffered,
}));
const tickets = $derived(isOffered ? (matching.data ?? []) : []);

let choosing = $state(false);
/** The IDs of those not to add. */
const left = new SvelteSet<string>();
const picked = $derived(tickets.filter(({ id }) => !left.has(id)));

const add = createAddMatchingTicketsMutation(() => chantier);
const submit = (added: typeof tickets) => {
  add.mutate(
    { added, refused: tickets.filter((ticket) => !added.includes(ticket)) },
    { onSuccess: () => (choosing = false) },
  );
};
const count = $derived(
  `${tickets.length} ${tickets.length === 1 ? "ticket" : "tickets"}`,
);
</script>

{#if tickets.length > 0}
  <aside
    class={["offer", extraClass]}
    aria-label="Tickets of this chantier in Notion"
    transition:slide={{ duration: 200 }}
  >
    <div class="line">
      <span class="icon"><IconInbox /></span>
      <p class="text">
        <span class="title">
          {count} {tickets.length === 1 ? "belongs" : "belong"} to this chantier in Notion
        </span>
        <span class="detail">
          {tickets.length === 1 ? "it keeps its" : "they keep their"} day and
          {tickets.length === 1 ? "its" : "their"} sprint
        </span>
      </p>
      {#if choosing}
        <Button
          style="plain"
          size="sm"
          disabled={add.isPending}
          onclick={() => (choosing = false)}
        >
          Cancel
        </Button>
        <Button
          color="zinc"
          size="sm"
          disabled={add.isPending}
          onclick={() => submit(picked)}
        >
          {picked.length > 0 ? `Add ${picked.length}` : "Add none"}
        </Button>
      {:else}
        <Button
          style="plain"
          size="sm"
          disabled={add.isPending}
          onclick={() => {
            left.clear();
            choosing = true;
          }}
        >
          Choose
        </Button>
        <Button
          color="zinc"
          size="sm"
          disabled={add.isPending}
          onclick={() => submit(tickets)}
        >
          Add {tickets.length === 1 ? "it" : "all"}
        </Button>
      {/if}
    </div>
    {#if choosing}
      <div class="choice" transition:slide={{ duration: 200 }}>
        <ul class="tickets">
          {#each tickets as ticket (ticket.id)}
            <li>
              <label class="ticket">
                <input
                  type="checkbox"
                  checked={!left.has(ticket.id)}
                  onchange={() => {
                    if (!left.delete(ticket.id)) left.add(ticket.id);
                  }}
                />
                <span class={["truncate", ticket.completed && "completed"]}>
                  {ticket.title}
                </span>
              </label>
            </li>
          {/each}
        </ul>
        {#if left.size > 0}
          <p class="hint">
            {left.size === 1 ? "The other one isn't" : "The others aren't"}
            offered for this chantier again.
          </p>
        {/if}
      </div>
    {/if}
    {#if add.isError}
      <p class="error" role="alert">
        Could not add them: {String(add.error)}
      </p>
    {/if}
  </aside>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* As the offer at the end of a sprint */
  .offer {
    @apply flex shrink-0 flex-col rounded-xl bg-white/3 ring-1 ring-white/10;
  }

  .line {
    @apply flex items-center gap-2 px-3.5 py-2.5;
  }

  .icon {
    @apply mr-1 grid size-8 shrink-0 place-items-center rounded-full bg-pink-400/12 text-pink-400;

    > :global(svg) {
      @apply size-4;
    }
  }

  .text {
    @apply flex min-w-0 flex-1 flex-wrap items-baseline gap-x-1.5 text-sm/5;
  }

  .title {
    @apply font-medium text-white;
  }

  .detail {
    @apply text-slate-400;
  }

  .choice {
    @apply border-t border-white/5 px-3.5 py-2;
  }

  /* Scrolls on its own, so that the tickets of the chantier stay in view */
  .tickets {
    @apply max-h-56 overflow-y-auto;
  }

  .ticket {
    @apply flex cursor-pointer items-center gap-3 rounded-md px-1.5 py-1.5 text-sm/5 text-slate-200 hover:bg-white/4;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  .completed {
    @apply text-slate-400 line-through;
  }

  .hint {
    @apply px-1.5 pt-1 pb-0.5 text-xs/5 text-slate-400;
  }

  .error {
    @apply px-3.5 pb-2.5 text-sm text-red-400;
  }
</style>
