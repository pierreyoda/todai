<script lang="ts">
import type { Snippet } from "svelte";
import type { Ticket } from "../../model/types";
import { describePeople, uniqueIdOf } from "../model/changes";

/** A ticket of the review: its ID and its title, then what becomes of it. */
type ReviewRowProps = {
  ticket: Ticket;
  /** The user's name in Notion: the other people of the ticket are told. */
  me?: string;
  /** Under the title. */
  note?: string | null;
  /** At its end. */
  children?: Snippet;
};
const { ticket, me, note, children }: ReviewRowProps = $props();

const people = $derived(describePeople(ticket, me));
const uniqueId = $derived(uniqueIdOf(ticket));
</script>

<li class="row">
  {#if uniqueId}
    <span class="id">{uniqueId}</span>
  {/if}
  <span class="text">
    <span class="title" title={ticket.title}>{ticket.title}</span>
    {#if note}
      <span class="note">{note}</span>
    {:else if people}
      <span class="people">{people}</span>
    {/if}
  </span>
  {#if children}
    <span class="end">{@render children()}</span>
  {/if}
</li>

<style lang="postcss">
  @reference "tailwindcss";

  .row {
    @apply flex items-start gap-3 border-t border-white/8 py-2 text-sm/5 first:border-t-0;
  }

  .id {
    @apply w-17 shrink-0 truncate text-xs/5 text-slate-400 tabular-nums;
  }

  .text {
    @apply flex min-w-0 flex-1 flex-col;
  }

  .title {
    @apply truncate text-white;
  }

  .people {
    @apply text-xs/5 text-slate-400;
  }

  .note {
    @apply text-xs/5 text-amber-200;
  }

  .end {
    @apply flex max-w-[55%] min-w-0 shrink-0 items-center gap-1.5 text-xs/5;
  }
</style>
