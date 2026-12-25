<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLInputAttributes } from "svelte/elements";
import type { Size } from "../props";

/** The native attributes go to its `<input>`. */
export type InputProps = Omit<
  HTMLInputAttributes,
  "class" | "style" | "size" | "value" | "type"
> & {
  type?: "text" | "search" | "password" | "email" | "url" | "tel";
  /** Bindable. */
  value?: string;
  /** Heights of 24, 28, 36 and 44px. */
  size?: Size;
  /** Decorative content at its start, e.g. an icon: clicks go through to the input. */
  leading?: Snippet;
  /** Content at its end, e.g. a button. */
  trailing?: Snippet;
  /** Monospace, e.g. for a path or a token. */
  mono?: boolean;
  /** `aria-invalid` does the same. */
  invalid?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<input>`. */
  ref?: HTMLInputElement;
};
</script>

<script lang="ts">
  /** A text input without a label: prefer `FieldText`, or put it in a `Field`. */
  let {
    type = "text",
    value = $bindable(""),
    size = "md",
    leading,
    trailing,
    mono = false,
    invalid = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: InputProps = $props();

  // The space around the input is a part of the field
  const focusInput = (event: MouseEvent) => {
    if (event.target !== event.currentTarget) return;
    event.preventDefault();
    ref?.focus();
  };
</script>

<span
  role="presentation"
  class={["control", size, mono && "mono", extraClass]}
  onmousedown={focusInput}
>
  {#if leading}
    <span class="leading">{@render leading()}</span>
  {/if}
  <input
    aria-invalid={invalid || undefined}
    {...rest}
    bind:this={ref}
    {type}
    bind:value
  />
  {#if trailing}
    <span class="trailing">{@render trailing()}</span>
  {/if}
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
    @apply flex min-w-0 cursor-text items-center border border-line bg-fill text-control text-content-strong;
    /* Not the colors of the text and of the ring: they would lag behind the theme and the focus */
    @apply transition-[border-color,background-color] duration-fast;
    &:hover {
      @apply border-line-strong;
    }

    /* The ring of the whole field: inside it, as modals and scroll areas would cut it */
    &:has(input:focus-visible) {
      outline: 2px solid var(--color-focus);
      outline-offset: -2px;
    }
    &:has(input[aria-invalid="true"]) {
      @apply border-danger;
    }
    &:has(input:disabled) {
      @apply cursor-not-allowed border-line opacity-50;
    }

    &.xs {
      @apply h-6 rounded-md text-small;
    }
    &.sm {
      @apply h-7 rounded-md text-body;
    }
    &.md {
      @apply h-9 rounded-lg;
    }
    &.lg {
      @apply h-11 rounded-lg;
    }
  }

  input {
    @apply h-full min-w-0 flex-1 appearance-none bg-transparent px-3 placeholder:text-content-muted placeholder:opacity-100;
    @apply focus:outline-none disabled:cursor-not-allowed;
    border-radius: inherit;
    .xs &,
    .sm & {
      @apply px-2;
    }
    .leading + & {
      @apply pl-2;
    }
    &:not(:last-child) {
      @apply pr-1;
    }
  }

  .mono input {
    @apply font-mono;
  }

  .leading,
  .trailing {
    @apply flex shrink-0 items-center text-content-muted;
  }

  .leading {
    @apply pointer-events-none pl-3;
    .xs &,
    .sm & {
      @apply pl-2;
    }
  }

  .trailing {
    @apply pr-1;
  }
</style>
