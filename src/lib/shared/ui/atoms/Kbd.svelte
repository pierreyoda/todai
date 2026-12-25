<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** The keys that do something: next to words that tell what, or hidden from screen readers with `aria-hidden`. */
type KbdProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  /** Pressed together, e.g. "⌘F": as a list, those to press one after the other. */
  keys: string | readonly string[];
  /** For its placement only. */
  class?: ClassValue;
};
const { keys, class: extraClass, ...rest }: KbdProps = $props();
</script>

{#if typeof keys === "string"}
  <kbd {...rest} class={["key", extraClass]}>{keys}</kbd>
{:else}
  <kbd {...rest} class={["sequence", extraClass]}>
    {#each keys as key, i (i)}
      <kbd class="key">{key}</kbd>
    {/each}
  </kbd>
{/if}

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .key {
      @apply inline-block shrink-0;
    }
    .sequence {
      @apply inline-flex shrink-0;
    }
  }

  .key {
    @apply rounded-sm border border-line px-1.5 text-center font-sans text-small whitespace-nowrap text-content-muted;
  }

  .sequence {
    @apply items-center gap-1 font-sans text-small;
  }
</style>
