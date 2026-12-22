<script lang="ts">
import type { Snippet } from "svelte";
import type { HTMLButtonAttributes } from "svelte/elements";

import IconChevronUpDown from "../icons/IconChevronUpDown.svelte";
import DropdownTrigger from "./DropdownTrigger.svelte";

type DropdownSelectProps = Pick<
  HTMLButtonAttributes,
  "title" | "class" | "aria-describedby"
> & {
  /** Only shows the value. */
  disabled?: boolean;
  /** Whether the value is the lack of one, e.g. "Nobody". */
  none?: boolean;
  /** Before the value, e.g. its color or what it's about. */
  leading?: Snippet;
  /** The value. */
  children: Snippet;
};
const {
  disabled = false,
  none = false,
  leading,
  children: value,
  class: extraClass,
  ...buttonProps
}: DropdownSelectProps = $props();
</script>

<DropdownTrigger>
  {#snippet children(trigger)}
    <button
      {...buttonProps}
      {...trigger}
      type="button"
      {disabled}
      class={["select", extraClass]}
    >
      {@render leading?.()}
      <span class={["value", none && "none"]}>{@render value()}</span>
      {#if !disabled}
        <IconChevronUpDown class="shrink-0 text-slate-400" />
      {/if}
    </button>
  {/snippet}
</DropdownTrigger>

<style lang="postcss">
  @reference "tailwindcss";

  /* As the text fields */
  .select {
    @apply flex h-9 cursor-pointer items-center gap-2 rounded-lg border border-white/10 bg-white/5 px-3 text-left;
    @apply enabled:hover:border-white/20 disabled:cursor-default disabled:opacity-70;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .value {
    @apply min-w-0 flex-1 truncate text-sm/6 text-white;

    &.none {
      @apply text-slate-400;
    }
  }
</style>
