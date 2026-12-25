<script lang="ts">
import type { Snippet } from "svelte";
import type { HTMLAttributes } from "svelte/elements";

/** A text for screen readers only: `role="status"` makes them say it when it changes. */
type VisuallyHiddenProps = Omit<HTMLAttributes<HTMLSpanElement>, "class"> & {
  children?: Snippet;
};
const { children, ...rest }: VisuallyHiddenProps = $props();
</script>

<span {...rest} class="hidden-text">{@render children?.()}</span>

<style lang="postcss">
  @reference "../theme.css";

  .hidden-text {
    @apply sr-only;
  }
</style>
