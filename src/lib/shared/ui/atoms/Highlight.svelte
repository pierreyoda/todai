<script lang="ts">
import type { TextPart } from "../../utils/textParts";

/** A text with its parts matching a search highlighted. Inline, so that it can be truncated like plain text. */
type HighlightProps = {
  parts: readonly TextPart[];
};
const { parts }: HighlightProps = $props();
</script>

<!-- On one line: whitespace between the parts would show -->
{#each parts as part, index (index)}{#if part.match}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}

<style lang="postcss">
  @reference "tailwindcss";

  /* Tinted rather than recolored, so that e.g. a completed ticket's title stays grayed and struck through */
  mark {
    @apply rounded-[3px] bg-amber-300/25 text-inherit shadow-[0_0_0_1px_var(--color-amber-300)]/25;
    box-decoration-break: clone;
  }
</style>
