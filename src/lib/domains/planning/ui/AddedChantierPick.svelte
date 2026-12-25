<script lang="ts">
import Checkbox from "#shared/ui/atoms/Checkbox.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import type { Chantier } from "../model/types";

/**
 * The color of a chantier that a synced sprint added, which becomes a checkbox to select it: once its row is pointed at,
 * or while others are selected.
 */
type AddedChantierPickProps = {
  /** The checkbox's. */
  id: string;
  chantier: Chantier;
  picked: boolean;
  /** Whether it's a checkbox rather than a color: also with the focus from the keyboard. */
  isShown: boolean;
  onToggle: (options: { range: boolean }) => void;
};
const { id, chantier, picked, isShown, onToggle }: AddedChantierPickProps =
  $props();

let isFocused = $state(false);
const shown = $derived(isShown || isFocused);
</script>

<div class="relative flex size-4 items-center justify-center">
  <!-- Without any size rather than removed: the keyboard still reaches it -->
  <div class={["flex", !shown && "absolute size-0 overflow-hidden"]}>
    <Checkbox
      {id}
      reach="lg"
      checked={picked}
      aria-label="Select {chantier.name}"
      title="Select, or up to this one with Shift"
      onclick={({ shiftKey }) => onToggle({ range: shiftKey })}
      onfocus={({ currentTarget }) =>
        (isFocused = currentTarget.matches(":focus-visible"))}
      onblur={() => (isFocused = false)}
    />
  </div>
  {#if !shown}
    <Dot color={chantier.color} size="md" />
  {/if}
</div>
