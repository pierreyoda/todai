<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";
import { SvelteSet } from "svelte/reactivity";
import { slide } from "svelte/transition";
import Button from "#shared/ui/atoms/Button.svelte";
import type { Ticket } from "../model/types";

/** Offers to do something of `tickets`, at once or only of those that the user picks. */
type TicketsOfferProps = {
  tickets: readonly Ticket[];
  /** For screen readers. */
  label: string;
  icon: Snippet;
  title: string;
  detail: string;
  /** What's done of them, e.g. "Add". */
  verb: string;
  /** What's done of all of them, e.g. "Add all". */
  verbAll: string;
  /** Where they aren't offered again once left out, e.g. "this chantier". */
  leftFor: string;
  /** Where a ticket is now, if it's worth telling. */
  placeOf?: (ticket: Ticket) => string;
  /** Whether they can all be left out at once. */
  canLeave?: boolean;
  isPending: boolean;
  /** Told as it is. */
  error?: string;
  /** Resolves once done, or fails. */
  onPicked: (
    picked: readonly Ticket[],
    left: readonly Ticket[],
  ) => Promise<unknown>;
  class?: ClassValue;
};
const {
  tickets,
  label,
  icon,
  title,
  detail,
  verb,
  verbAll,
  leftFor,
  placeOf,
  canLeave = false,
  isPending,
  error,
  onPicked,
  class: extraClass,
}: TicketsOfferProps = $props();

let choosing = $state(false);
/** The IDs of those left out. */
const left = new SvelteSet<string>();
const picked = $derived(tickets.filter(({ id }) => !left.has(id)));

const submit = (chosen: readonly Ticket[]) =>
  onPicked(
    chosen,
    tickets.filter((ticket) => !chosen.includes(ticket)),
  ).then(
    () => (choosing = false),
    // Told by `error`
    () => {},
  );
</script>

<aside
  class={["offer", extraClass]}
  aria-label={label}
  transition:slide={{ duration: 200 }}
>
  <div class="line">
    <span class="icon">{@render icon()}</span>
    <p class="text">
      <span class="title">{title}</span>
      <span class="detail">{detail}</span>
    </p>
    {#if choosing}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => (choosing = false)}
      >
        Cancel
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={isPending}
        onclick={() => submit(picked)}
      >
        {verb} {picked.length > 0 ? picked.length : "none"}
      </Button>
    {:else}
      {#if canLeave}
        <Button
          variant="ghost"
          size="sm"
          disabled={isPending}
          onclick={() => submit([])}
        >
          Leave {tickets.length === 1 ? "it" : "them"}
        </Button>
      {/if}
      <Button
        variant="ghost"
        size="sm"
        disabled={isPending}
        onclick={() => {
          left.clear();
          choosing = true;
        }}
      >
        Choose
      </Button>
      <Button
        variant="secondary"
        size="sm"
        disabled={isPending}
        onclick={() => submit(tickets)}
      >
        {tickets.length === 1 ? `${verb} it` : verbAll}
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
              {#if placeOf}
                <span class="place">{placeOf(ticket)}</span>
              {/if}
            </label>
          </li>
        {/each}
      </ul>
      {#if left.size > 0}
        <p class="hint">
          {left.size === 1 ? "The other one isn't" : "The others aren't"}
          offered for {leftFor} again.
        </p>
      {/if}
    </div>
  {/if}
  {#if error}
    <p class="error" role="alert">{error}</p>
  {/if}
</aside>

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

  /* Scrolls on its own, so that the rest of the page stays in view */
  .tickets {
    @apply max-h-56 overflow-y-auto;
  }

  .ticket {
    @apply flex cursor-pointer items-center gap-3 rounded-md px-1.5 py-1.5 text-sm/5 text-slate-200 hover:bg-white/4;

    input {
      @apply size-4 shrink-0 accent-pink-500;
    }
  }

  .place {
    @apply ml-auto shrink-0 text-xs/5 text-slate-400;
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
