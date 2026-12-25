<script lang="ts">
import { matchParts, type TextPart } from "../../utils/textParts";

/** A text with what matches a search highlighted. Inline, so that it can be truncated like plain text. */
type HighlightProps =
  | {
      text: string;
      /** The words looked for, whatever their case and their accents. */
      query: string;
      parts?: undefined;
    }
  | {
      /** In place of a text and a query: when what searched already told what matches. */
      parts: readonly TextPart[];
      text?: undefined;
      query?: undefined;
    };
const { text, query, parts }: HighlightProps = $props();

const shown = $derived(parts ?? matchParts(text ?? "", query ?? ""));
</script>

<!-- On one line: whitespace between the parts would show -->
{#each shown as part, index (index)}{#if part.match}<mark>{part.text}</mark>{:else}{part.text}{/if}{/each}

<style lang="postcss">
  @reference "../theme.css";

  /* Tinted rather than recolored, so that e.g. a completed ticket's title stays grayed and struck through */
  mark {
    @apply rounded-sm bg-warning/10 text-inherit;
    box-shadow: 0 0 0 1px color-mix(in oklab, var(--color-warning) 40%, transparent);
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
  }
</style>
