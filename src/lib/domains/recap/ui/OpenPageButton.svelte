<script lang="ts">
import type { ClassValue } from "svelte/elements";
import { openLink } from "#domains/tickets";
import IconArrowTopRightOnSquare from "#shared/ui/icons/IconArrowTopRightOnSquare.svelte";
import type { RecapTicket } from "../model/types";

/** Opens the page of a ticket in Notion: nothing for those without one. */
type OpenPageButtonProps = {
  ticket: RecapTicket;
  class?: ClassValue;
};
const { ticket, class: extraClass }: OpenPageButtonProps = $props();

const url = $derived(ticket.page?.url);
</script>

{#if url}
  <button
    type="button"
    class={["open", extraClass]}
    title="Open in Notion"
    aria-label={`Open “${ticket.title}” in Notion`}
    onclick={() => openLink(url)}
  >
    <IconArrowTopRightOnSquare />
  </button>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .open {
    @apply shrink-0 cursor-pointer rounded-md p-0.5 text-slate-400 hover:bg-white/10 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;

    > :global(svg) {
      @apply size-4;
    }
  }
</style>
