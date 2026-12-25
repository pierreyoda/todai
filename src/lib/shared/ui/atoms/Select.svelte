<script lang="ts" module>
import type { ClassValue, HTMLSelectAttributes } from "svelte/elements";
import type { Size } from "../props";

export type SelectOption = {
  value: string | null;
  label: string;
  disabled?: boolean;
};

/** The native attributes go to its `<select>`. */
export type SelectProps = Omit<
  HTMLSelectAttributes,
  "class" | "style" | "size" | "value" | "multiple" | "children"
> & {
  options: readonly SelectOption[];
  /** Bindable: the value of the option picked. */
  value: string | null;
  /** Shown as long as `value` is null: it can't be picked again. */
  placeholder?: string;
  /** Heights of 24, 28, 36 and 44px. */
  size?: Size;
  /** `aria-invalid` does the same. */
  invalid?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<select>`. */
  ref?: HTMLSelectElement;
};
</script>

<script lang="ts">
  import IconChevronUpDown from "../icons/IconChevronUpDown.svelte";
  import Icon from "./Icon.svelte";

  /** The menu of the system, without a label: prefer `FieldSelect`, or put it in a `Field`. */
  let {
    options,
    value = $bindable(),
    placeholder,
    size = "md",
    invalid = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SelectProps = $props();
</script>

<span class={["control", size, extraClass]}>
  <select
    aria-invalid={invalid || undefined}
    {...rest}
    bind:this={ref}
    bind:value
  >
    {#if placeholder && value === null}
      <option value={null}>{placeholder}</option>
    {/if}
    {#each options as option (option.value)}
      <option value={option.value} disabled={option.disabled}
        >{option.label}</option
      >
    {/each}
  </select>
  <span class="arrows"><Icon icon={IconChevronUpDown} /></span>
</span>

<style lang="postcss">
  @reference "../theme.css";

  @layer components {
    /* In a layer, for a placement class to replace it */
    .control {
      @apply w-full;
    }
  }

  .control {
    @apply relative inline-flex min-w-0 items-center text-content-muted;
    &:has(select:disabled) {
      @apply opacity-50;
    }
  }

  .arrows {
    @apply pointer-events-none absolute right-2 inline-flex;
  }

  select {
    @apply w-full min-w-0 cursor-pointer appearance-none truncate border border-line bg-fill pr-8 pl-3 text-control text-content-strong focus-ring-inset;
    @apply transition-[border-color,background-color] duration-fast;
    @apply enabled:hover:border-line-strong disabled:cursor-not-allowed;
    &[aria-invalid="true"] {
      @apply border-danger;
    }
    .xs & {
      @apply h-6 rounded-md pl-2 text-small;
    }
    .sm & {
      @apply h-7 rounded-md pl-2 text-body;
    }
    .md & {
      @apply h-9 rounded-lg;
    }
    .lg & {
      @apply h-11 rounded-lg;
    }
  }

  /* Its list is drawn by the system, on its own background */
  option {
    @apply bg-surface-raised text-content-strong;
  }
</style>
