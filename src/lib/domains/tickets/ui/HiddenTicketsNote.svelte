<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import type { TicketSorting } from "../state/ticketSorting.svelte";
import { countTickets } from "../sync/model/messages";

/** Tells how many tickets are left out by their status, if any, and lets the user change it. */
type HiddenTicketsNoteProps = {
  count: number;
  sorting: TicketSorting;
};
const { count, sorting }: HiddenTicketsNoteProps = $props();
</script>

{#if count > 0}
  <p class="note">
    {countTickets(count)} hidden by {count === 1 ? "its" : "their"} status
    <Button
      variant="ghost"
      size="sm"
      onclick={() => (sorting.configuring = true)}
    >
      Configure
    </Button>
  </p>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .note {
    @apply flex shrink-0 items-center gap-1 px-2 text-sm/5 text-slate-400;
  }
</style>
