<script lang="ts">
import type { Chantier } from "#domains/planning";
import type { RecapStatus, RecapTicket } from "../model/types";
import type { ChantierFocus } from "../state/chantierFocus.svelte";
import TicketCard from "./TicketCard.svelte";

/** The tickets of someone with the same status: only their number for the done ones, until asked for. */
type StatusGroupProps = {
  status: RecapStatus;
  tickets: readonly RecapTicket[];
  chantierOf: (ticket: RecapTicket) => Chantier | null;
  focus: ChantierFocus;
  onOpen: (id: RecapTicket["id"]) => void;
};
const { status, tickets, chantierOf, focus, onOpen }: StatusGroupProps =
  $props();

const FIRST = 10;
const TITLES = { inProgress: "In progress", toDo: "To do", done: "Done" };

const id = $props.id();
const canClose = $derived(status === "done" && tickets.length > 0);
let isOpen = $state(false);
let showsAll = $state(false);
const shown = $derived.by(() => {
  if (canClose && !isOpen) return [];
  return showsAll ? tickets : tickets.slice(0, FIRST);
});
</script>

{#snippet title()}
  <span class={["dot", status]}></span>
  {TITLES[status]}
  <span class="count">{tickets.length}</span>
{/snippet}

<section aria-labelledby={id}>
  <h3 {id}>
    {#if canClose}
      <button
        type="button"
        class="title"
        aria-expanded={isOpen}
        onclick={() => (isOpen = !isOpen)}
      >
        {@render title()}
        <span class="toggle">{isOpen ? "Hide" : "Show"}</span>
      </button>
    {:else}
      <span class="title">{@render title()}</span>
    {/if}
  </h3>
  {#if shown.length > 0}
    <ul>
      {#each shown as ticket (ticket.id)}
        <li>
          <TicketCard {ticket} chantier={chantierOf(ticket)} {focus} {onOpen} />
        </li>
      {/each}
    </ul>
    {#if tickets.length > FIRST}
      <button
        type="button"
        class="more"
        aria-expanded={showsAll}
        onclick={() => (showsAll = !showsAll)}
      >
        {showsAll ? "Show less" : `Show ${tickets.length - FIRST} more`}
      </button>
    {/if}
  {/if}
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .title {
    @apply flex w-full items-center gap-2 rounded-md px-1 py-1 text-left text-xs/4 font-medium text-slate-300;
  }

  button.title {
    @apply cursor-pointer hover:bg-white/4;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .dot {
    @apply size-1.5 shrink-0 rounded-full bg-slate-500;

    &.inProgress {
      @apply bg-sky-400;
    }

    &.done {
      @apply bg-emerald-400;
    }
  }

  .count {
    @apply font-normal text-slate-400/80 tabular-nums;
  }

  .toggle {
    @apply ml-auto font-normal text-slate-400;
  }

  ul {
    @apply mt-1 flex flex-col gap-1.5;
  }

  .more {
    @apply mt-1 cursor-pointer rounded-md px-1 py-0.5 text-xs/5 text-slate-400 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }
</style>
