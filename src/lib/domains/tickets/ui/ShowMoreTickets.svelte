<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import type { TicketGroups } from "../state/ticketGroups.svelte";

/** Shows more of the tickets, if some are hidden. */
type ShowMoreTicketsProps = {
  groups: TicketGroups;
};
const { groups }: ShowMoreTicketsProps = $props();
</script>

{#if groups.hiddenCount > 0}
  <Button
    variant="ghost"
    size="sm"
    class="shrink-0 self-center"
    onclick={() => groups.showMore()}
  >
    Show more ({groups.hiddenCount} left)
  </Button>
{/if}
