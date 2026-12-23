<script lang="ts">
import type { Chantier } from "../model/types";

/**
 * The color of a chantier that a synced sprint added, which becomes a checkbox to select it: once its item is pointed
 * at, or while others are selected.
 */
type AddedChantierPickProps = {
  /** The checkbox's. */
  id: string;
  chantier: Chantier;
  picked: boolean;
  /** Whether some are selected. */
  isSelecting: boolean;
  onToggle: (options: { range: boolean }) => void;
};
const { id, chantier, picked, isSelecting, onToggle }: AddedChantierPickProps =
  $props();
</script>

<label class={["pick", isSelecting && "selecting"]}>
  <input
    {id}
    type="checkbox"
    checked={picked}
    aria-label="Select {chantier.name}"
    title="Select, or up to this one with Shift"
    onclick={({ shiftKey }) => onToggle({ range: shiftKey })}
  />
  <span class="color" style:background-color={chantier.color}></span>
</label>

<style lang="postcss">
  @reference "tailwindcss";

  /* Larger than it looks, to be easy to click */
  .pick {
    @apply -m-3 grid cursor-pointer place-items-center p-3 select-none;

    > * {
      @apply col-start-1 row-start-1;
    }
  }

  input {
    @apply size-4 cursor-pointer accent-pink-500 opacity-0;
    @apply group-hover/item:opacity-100 focus-visible:opacity-100;
    .selecting > & {
      @apply opacity-100;
    }
  }

  .color {
    @apply pointer-events-none size-3 rounded-sm group-hover/item:opacity-0;
    .selecting > &,
    input:focus-visible + & {
      @apply opacity-0;
    }
  }
</style>
