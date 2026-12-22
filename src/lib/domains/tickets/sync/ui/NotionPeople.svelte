<script lang="ts">
import type { Ticket } from "../../model/types";
import { peopleOf } from "../model/synced";

/** The people of a synced ticket in Notion, by name: the first one, then how many others. Nothing without any. */
type NotionPeopleProps = {
  ticket: Ticket;
};
const { ticket }: NotionPeopleProps = $props();

const people = $derived(peopleOf(ticket));
</script>

{#if people.length > 0}
  <span class="people" title={`In Notion: ${people.join(", ")}`}>
    <span class="name">{people[0]}</span>
    {#if people.length > 1}
      <span aria-hidden="true">+{people.length - 1}</span>
      <span class="sr-only">, {people.slice(1).join(", ")}</span>
    {/if}
  </span>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .people {
    @apply inline-flex shrink-0 items-center gap-1 text-xs/4 text-slate-300;
  }

  .name {
    @apply max-w-32 truncate;
  }
</style>
