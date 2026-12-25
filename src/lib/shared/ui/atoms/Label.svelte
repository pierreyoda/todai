<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLLabelAttributes } from "svelte/elements";

/** The label of a control, given its `id` as `for`: `Field` already has one. */
type LabelProps = Omit<HTMLLabelAttributes, "class"> & {
  children: Snippet;
  required?: boolean;
  /** For screen readers only. */
  hidden?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  children,
  required = false,
  hidden = false,
  class: extraClass,
  ...rest
}: LabelProps = $props();
</script>

<label {...rest} class={["label", hidden && "hidden-label", extraClass]}>
  {@render children()}
  {#if required}
    <!-- The control itself tells it to screen readers -->
    <span class="mark" aria-hidden="true">*</span>
  {/if}
</label>

<style lang="postcss">
  @reference "../theme.css";

  .label {
    @apply text-control font-medium text-content-strong;
  }

  .hidden-label {
    @apply sr-only;
  }

  .mark {
    @apply text-danger;
  }
</style>
