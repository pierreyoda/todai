<script lang="ts">
import type { HTMLInputAttributes } from "svelte/elements";

/** A square checkbox, pink once checked, that selects items: unlike the round ones, which complete them. */
type SelectionBoxProps = Omit<HTMLInputAttributes, "type" | "class"> & {
  /** Bindable: the inner `<input>`. */
  ref?: HTMLInputElement;
};
let {
  ref = $bindable(),
  checked,
  indeterminate,
  ...inputProps
}: SelectionBoxProps = $props();
</script>

<span class="box">
  <input
    {...inputProps}
    bind:this={ref}
    type="checkbox"
    {checked}
    {indeterminate}
  />
  <svg viewBox="0 0 14 14" fill="none" aria-hidden="true">
    <path class="check" d="M3 8L6 11L11 3.5" />
    <path class="some" d="M3 7H11" />
  </svg>
</span>

<style lang="postcss">
  @reference "tailwindcss";

  .box {
    @apply relative inline-flex size-4 shrink-0;
  }

  input {
    @apply m-0 size-full cursor-pointer appearance-none rounded-sm border-[1.5px] border-slate-400 bg-slate-950/30;
    @apply hover:border-pink-300 focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-blue-500;

    &:is(:checked, :indeterminate) {
      @apply border-pink-500 bg-pink-500;
    }
  }

  svg {
    @apply pointer-events-none absolute inset-px stroke-white stroke-2;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  path {
    @apply opacity-0;
  }

  input:checked:not(:indeterminate) + svg .check,
  input:indeterminate + svg .some {
    @apply opacity-100;
  }
</style>
