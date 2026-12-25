<script lang="ts" module>
import type { ClassValue, HTMLInputAttributes } from "svelte/elements";

/** The native attributes go to its `<input>`. */
export type CheckboxProps = Omit<
  HTMLInputAttributes,
  "class" | "style" | "size" | "type" | "checked" | "indeterminate"
> & {
  /** Bindable. */
  checked?: boolean;
  /** Bindable: neither on nor off, e.g. when only some of the items it stands for are. Its next change ends it. */
  indeterminate?: boolean;
  /** `round` completes a ticket. `square` selects an item or an option. */
  shape?: "square" | "round";
  tone?: "accent" | "danger";
  invalid?: boolean;
  /** What a press can miss it by: 4px around it, or 12px (`lg`) where nothing else is that close. */
  reach?: "md" | "lg";
  /** Hidden unless it's checked or has the focus: e.g. until its row is pointed. It keeps its room. */
  discreet?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<input>`. */
  ref?: HTMLInputElement;
};
</script>

<script lang="ts">
  /**
   * A checkbox without a visible label: give it an `aria-label`, or prefer `FieldCheckbox`.
   *
   * With `aria-disabled`, it looks disabled but still receives clicks, e.g. to tell why it can't be changed.
   */
  let {
    checked = $bindable(false),
    indeterminate = $bindable(false),
    shape = "square",
    tone = "accent",
    invalid = false,
    reach = "md",
    discreet = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: CheckboxProps = $props();
</script>

<span class={["checkbox", shape, tone, reach === "lg" && "far", discreet && "discreet", extraClass]}>
  <input
    aria-invalid={invalid || undefined}
    {...rest}
    bind:this={ref}
    type="checkbox"
    bind:checked
    bind:indeterminate
  />
  <span class="box" aria-hidden="true">
    <svg viewBox="0 0 14 14" fill="none">
      <path class="check" d="M3 8L6 11L11 3.5" />
      <path class="some" d="M3 7H11" />
    </svg>
  </span>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .checkbox {
    @apply relative inline-flex size-4 shrink-0;
    --mark: var(--color-content-on-solid);
    --checked: var(--color-accent-solid);
    &.danger {
      --checked: var(--color-danger-solid);
    }
    @media (forced-colors: active) {
      --mark: HighlightText;
      --checked: Highlight;
    }
  }

  /* The native input sits invisibly on top of the box, so that it keeps the clicks and the focus: on 24px */
  input {
    @apply absolute -inset-1 z-raised m-0 size-6 cursor-pointer appearance-none opacity-0;
    &:is(:disabled, [aria-disabled="true"]) {
      @apply cursor-not-allowed;
    }
  }

  .far > input {
    @apply -inset-3 size-10;
  }

  .checkbox {
    @apply transition-opacity duration-fast;
  }
  .discreet:not(:has(input:is(:checked, :indeterminate, :focus-visible))) {
    @apply opacity-0;
  }

  .box {
    @apply flex size-4 items-center justify-center rounded-sm border border-content-muted bg-fill;
    @apply transition-[border-color,background-color] duration-fast;
    .round & {
      @apply rounded-full;
    }
  }

  input:not(:disabled, [aria-disabled="true"]):hover + .box {
    @apply border-content-strong;
  }

  input[aria-invalid="true"] + .box {
    @apply border-danger;
  }

  input:is(:checked, :indeterminate) + .box {
    border-color: var(--checked);
    background-color: var(--checked);
  }

  input:focus-visible + .box {
    outline: 2px solid var(--color-focus);
    outline-offset: 2px;
  }

  input:is(:disabled, [aria-disabled="true"]) + .box {
    @apply opacity-50;
  }

  svg {
    @apply size-3.5 shrink-0 stroke-2 opacity-0;
    stroke: var(--mark);
    stroke-linecap: round;
    stroke-linejoin: round;
    /* Smaller, to stay clear of the edge */
    .round & {
      @apply size-2.75;
    }
  }

  input:is(:checked, :indeterminate) + .box svg {
    @apply opacity-100;
  }

  .some,
  input:indeterminate + .box .check {
    @apply opacity-0;
  }

  input:indeterminate + .box .some {
    @apply opacity-100;
  }
</style>
