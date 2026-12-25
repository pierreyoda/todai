<script lang="ts" generics="Value extends string">
import type { ClassValue } from "svelte/elements";
import Icon from "../atoms/Icon.svelte";
import { nextIndex } from "../behaviors/rovingFocus";
import { tooltip } from "../behaviors/tooltip";
import type { IconComponent } from "../props";

/** Picks one of a few values, all shown side by side. Tab enters it once, and the arrows change the value. */
type SegmentedControlProps = {
  /** For screen readers. */
  label: string;
  options: readonly {
    value: Value;
    label: string;
    icon?: IconComponent;
    /** More about it, in a tooltip. */
    title?: string;
    disabled?: boolean;
  }[];
  /** Bindable. */
  value: Value;
  onPick?: (value: Value) => void;
  /** Heights of 28 and 32px. */
  size?: "sm" | "md";
  disabled?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  label,
  options,
  value = $bindable(),
  onPick,
  size = "md",
  disabled = false,
  class: extraClass,
}: SegmentedControlProps = $props();

/** Radio buttons are a group by their name. */
const name = $props.id();

/** As the browser does it, but WebKit stops at the ends: after the last value comes the first one. */
const onkeydown = (
  event: KeyboardEvent & { currentTarget: HTMLInputElement },
) => {
  const group = event.currentTarget.closest('[role="radiogroup"]');
  if (
    !group ||
    event.isComposing ||
    event.altKey ||
    event.ctrlKey ||
    event.metaKey
  )
    return;
  const inputs = [...group.querySelectorAll("input")];
  const next = nextIndex(event.key, {
    index: inputs.indexOf(event.currentTarget),
    count: inputs.length,
    orientation: "both",
    isEnabled: (index) => !inputs[index].disabled,
  });
  if (next === null) return;
  event.preventDefault();
  inputs[next].focus();
  inputs[next].click();
};
</script>

<div
  class={["segments", size, disabled && "disabled", extraClass]}
  role="radiogroup"
  aria-label={label}
  aria-disabled={disabled || undefined}
>
  {#each options as option, index (option.value)}
    <label class="segment">
      <!-- Real radio buttons, for their keys: invisible over the segment, so that they're what's pointed and focused -->
      <input
        type="radio"
        {name}
        value={option.value}
        checked={option.value === value}
        disabled={disabled || option.disabled}
        aria-describedby={option.title ? `${name}-${index}` : undefined}
        onchange={() => {
          value = option.value;
          onPick?.(option.value);
        }}
        {onkeydown}
        {@attach tooltip(option.title, { side: "bottom" })}
      >
      {#if option.icon}
        <Icon icon={option.icon} />
      {/if}
      {option.label}
    </label>
    {#if option.title}
      <span id="{name}-{index}" hidden>{option.title}</span>
    {/if}
  {/each}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .segments {
    @apply inline-flex shrink-0 rounded-lg border border-line bg-fill p-px;

    &.disabled {
      @apply opacity-50;
    }
  }

  .segment {
    @apply relative flex h-7 items-center justify-center gap-1.5 rounded-md px-2.5 text-small font-medium whitespace-nowrap text-content-muted select-none;
    @apply transition-colors duration-fast;

    .sm & {
      @apply h-6 px-2;
    }

    &:hover:not(:has(input:disabled)) {
      @apply text-content-strong;
    }
    &:has(input:checked) {
      @apply bg-fill-strong text-content-strong;
    }
    &:has(input:focus-visible) {
      outline: 2px solid var(--color-focus);
      outline-offset: 2px;
      @apply z-raised;
    }
  }

  .segments:not(.disabled) .segment:has(input:disabled) {
    @apply opacity-50;
  }

  input {
    @apply absolute inset-0 m-0 size-full cursor-pointer opacity-0;
    &:disabled {
      @apply cursor-not-allowed;
    }
  }
</style>
