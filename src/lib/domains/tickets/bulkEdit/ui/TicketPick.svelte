<script lang="ts">
import SelectionBox from "./SelectionBox.svelte";

/**
 * Selects a ticket, to act on several at once. Square and pink, unlike the round mark next to it, which tells the
 * progress of the ticket. Its room is kept while it's hidden, or without it, for the titles to stay aligned.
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

{#if canPick}
  <label class={["pick", (shown || picked) && "shown"]}>
    <SelectionBox
      checked={picked}
      aria-label={`Select “${title}”`}
      title="Select, or up to this one with Shift"
      onclick={({ shiftKey }) => onToggle({ range: shiftKey })}
    />
  </label>
{:else}
  <span class="pick" aria-hidden="true"></span>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  /* Larger than it looks, to be easy to click. As low as the mark next to it (see `FieldCheckbox`). */
  .pick {
    @apply relative top-0.5 -my-2 mr-1 -ml-1 flex size-8 shrink-0 items-center justify-center select-none;
  }

  label.pick {
    @apply cursor-pointer opacity-0 transition-opacity duration-100;

    &.shown,
    &:has(:global(:focus-visible)) {
      @apply opacity-100;
    }
  }
</style>
