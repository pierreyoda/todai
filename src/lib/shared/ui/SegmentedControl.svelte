<script lang="ts" generics="Value extends string">
import type { Component } from "svelte";
import type { ClassValue } from "svelte/elements";

/** Picks one of a few values, all shown side by side. */
type SegmentedControlProps = {
  /** For screen readers. */
  label: string;
  options: readonly {
    value: Value;
    label: string;
    icon?: Component;
    title?: string;
  }[];
  value: Value;
  onPick: (value: Value) => void;
  class?: ClassValue;
};
const {
  label,
  options,
  value,
  onPick,
  class: extraClass,
}: SegmentedControlProps = $props();
</script>

<div class={["segments", extraClass]} role="group" aria-label={label}>
  {#each options as option (option.value)}
    <button
      type="button"
      class="segment"
      title={option.title}
      aria-pressed={option.value === value}
      onclick={() => onPick(option.value)}
    >
      {#if option.icon}
        <option.icon />
      {/if}
      {option.label}
    </button>
  {/each}
</div>

<style lang="postcss">
  @reference "tailwindcss";

  .segments {
    @apply flex shrink-0 rounded-lg bg-white/5 p-0.5 ring-1 ring-white/10 ring-inset;
  }

  .segment {
    @apply flex h-7 cursor-pointer items-center gap-1.5 rounded-md px-2.5 text-xs font-medium text-slate-400 transition-colors hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
    &[aria-pressed="true"] {
      @apply bg-white/10 text-white;
    }
    > :global(svg) {
      @apply size-4;
    }
  }
</style>
