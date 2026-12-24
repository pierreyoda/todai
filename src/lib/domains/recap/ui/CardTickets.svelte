<script lang="ts">
import { inProgressOf } from "../model/recap";
import type { RecapTicket } from "../model/types";
import { plural } from "../model/words";
import OpenPageButton from "./OpenPageButton.svelte";

/** The tickets of a card that aren't done: the first ones in progress, then all of them once asked for. */
type CardTicketsProps = {
  tickets: readonly RecapTicket[];
  onOpen: (id: RecapTicket["id"]) => void;
  /** With the ticket under the pointer or that the keyboard is on, then `null` once there's none. */
  onPoint: (id: RecapTicket["id"] | null) => void;
};
const { tickets, onOpen, onPoint }: CardTicketsProps = $props();

const FIRST = 2;

let open = $state(false);
const inProgress = $derived(inProgressOf(tickets));
const all = $derived([
  ...inProgress,
  ...tickets.filter(({ status }) => status === "toDo"),
]);
const first = $derived(inProgress.slice(0, FIRST));
const shown = $derived(open ? all : first);
const hidden = $derived(all.length - first.length);
</script>

{#if all.length > 0}
  <div class="tickets">
    {#if shown.length > 0}
      <ul
        onpointerleave={() => onPoint(null)}
        onfocusout={() => onPoint(null)}
      >
        {#each shown as ticket (ticket.id)}
          <li
            class={["ticket", ticket.status]}
            onpointerenter={() => onPoint(ticket.id)}
            onfocusin={({ target }) =>
              // Not once back from its window, after a click
              target instanceof Element &&
              target.matches(":focus-visible") &&
              onPoint(ticket.id)}
          >
            <button
              type="button"
              class="line"
              title={ticket.title}
              onclick={() => onOpen(ticket.id)}
            >
              {ticket.title || "Untitled"}
            </button>
            <OpenPageButton {ticket} class="open-page" />
          </li>
        {/each}
      </ul>
    {/if}
    {#if hidden > 0}
      <button
        type="button"
        class="more"
        aria-expanded={open}
        onclick={() => (open = !open)}
      >
        {#if open}
          Show less
        {:else if first.length > 0}
          {hidden} more
        {:else}
          Show {plural(hidden, "ticket")}
        {/if}
      </button>
    {/if}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .tickets {
    @apply flex flex-col items-start border-t border-white/8 pt-2;

    ul {
      @apply flex w-full flex-col;
    }
  }

  /* Above what picks the card */
  .ticket {
    @apply relative flex min-w-0 items-center gap-2 py-0.5 text-[13px]/5 text-slate-300;
    @apply before:size-1.5 before:shrink-0 before:rounded-full before:bg-slate-500;

    &.inProgress {
      @apply before:bg-sky-400;
    }
  }

  .line {
    @apply min-w-0 flex-1 cursor-pointer truncate rounded-sm text-left hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .ticket > :global(.open-page) {
    @apply opacity-0 focus-visible:opacity-100;
  }

  .ticket:hover > :global(.open-page) {
    @apply opacity-100;
  }

  .more {
    @apply relative -ml-1 cursor-pointer rounded-md px-1 py-0.5 text-xs/5 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  ul + .more {
    @apply ml-2.5;
  }
</style>
