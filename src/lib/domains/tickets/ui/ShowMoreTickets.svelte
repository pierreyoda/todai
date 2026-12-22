<script lang="ts">
import Button from "#shared/ui/Button.svelte";
import type { TicketGroups } from "../state/ticketGroups.svelte";

/** Shows more of the finished tickets, if some are hidden. */
type ShowMoreTicketsProps = {
  groups: TicketGroups;
};
const { groups }: ShowMoreTicketsProps = $props();
</script>

{#if groups.hiddenCount > 0}
  <Button
    style="plain"
    size="sm"
    class="shrink-0 self-center"
    onclick={() => groups.showMore()}
  >
    Show more ({groups.hiddenCount} left)
  </Button>
{/if}
