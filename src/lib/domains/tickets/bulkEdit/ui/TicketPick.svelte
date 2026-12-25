<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";

/**
 * Selects a ticket, to act on several at once. Square, unlike the round mark next to it, which tells the progress of the
 * ticket. Its room is kept while it's hidden, or without it, for the titles to stay aligned.
 */
type TicketPickProps = {
  /** The ticket's. */
  title: string;
  canPick: boolean;
  picked: boolean;
  /** Otherwise, only once focused. */
  shown: boolean;
  onToggle: (options: { range: boolean }) => void;
};
const { title, canPick, picked, shown, onToggle }: TicketPickProps = $props();
</script>

<span class="mr-2 flex size-6 shrink-0 items-center justify-center">
  {#if canPick}
    <Checkbox
      checked={picked}
      discreet={!shown}
      aria-label={`Select “${title}”`}
      title="Select, or up to this one with Shift"
      onclick={({ shiftKey }) => onToggle({ range: shiftKey })}
    />
  {/if}
</span>
