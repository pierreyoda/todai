<script lang="ts">
import type { Progress } from "../model/types";
import { describeUnweighted } from "../model/weights";

/** What the tickets without a weight count as in a progress, if it matters. */
type UnweightedNoteProps = {
  progress: Progress;
};
const { progress }: UnweightedNoteProps = $props();

const text = $derived(describeUnweighted(progress));
</script>

{#if text}
  <span class="note" title="The median weight of the other ones here">
    {text}
  </span>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .note {
    @apply text-xs/5 text-slate-500 tabular-nums;
  }
</style>
