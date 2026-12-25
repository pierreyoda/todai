<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Inline from "#shared/ui/wrappers/Inline.svelte";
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
  <Inline gap="xs" class="mx-2 shrink-0">
    <Text level="muted">
      {countTickets(count)} hidden by {count === 1 ? "its" : "their"} status
    </Text>
    <Button
      variant="ghost"
      size="sm"
      onclick={() => (sorting.configuring = true)}
    >
      Configure
    </Button>
  </Inline>
{/if}
