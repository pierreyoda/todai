<script lang="ts">
import type { Snippet } from "svelte";

/** A group of items in a menu. */
type DropdownSectionProps = {
  label?: string;
  children: Snippet;
};
const { label, children }: DropdownSectionProps = $props();

const labelId = $props.id();
</script>

<div role="group" aria-labelledby={label ? labelId : undefined}>
  {#if label}
    <div id={labelId} class="label">{label}</div>
  {/if}
  {@render children()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .label {
    @apply px-3 pt-2 pb-1 text-small font-medium text-content-muted select-none;
  }
</style>
