<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";

/** The native attributes go to its button, or to its link if it has an `href`. */
export type PressableProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "value"
> & {
  children?: Snippet;
  /** Makes it a link. */
  href?: string;
  /** For a link: opens in the browser of the system. */
  external?: boolean;
  /** Its padding, corners and background: `bare` has none, and only takes the look of what it contains. */
  shape?: "row" | "card" | "pill" | "bare";
  selected?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  /** What the user can press as a whole, whatever it contains: a row, a card, a day. */
  let {
    type = "button",
    children,
    href,
    external = false,
    shape = "row",
    selected = false,
    disabled = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: PressableProps = $props();

  const isLink = $derived(!!href && !disabled);
</script>

<svelte:element
  this={isLink ? "a" : "button"}
  bind:this={ref}
  target={isLink && external ? "_blank" : undefined}
  rel={isLink && external ? "noreferrer" : undefined}
  {...rest}
  href={isLink ? href : undefined}
  type={isLink ? undefined : type}
  disabled={isLink ? undefined : disabled}
  class={["pressable", shape, selected && "selected", extraClass]}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .pressable {
      @apply min-w-0;
    }
    .row {
      @apply flex w-full;
    }
    .card {
      @apply block w-full;
    }
    .pill {
      @apply inline-flex;
    }
  }

  .pressable {
    @apply cursor-pointer text-left focus-ring;
    @apply transition-colors duration-fast;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
  }

  .row {
    @apply items-center gap-2 rounded-lg px-2 py-1 focus-ring-inset;
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-fill;
    }
  }

  .card {
    @apply rounded-xl border border-line bg-fill-subtle p-3;
    &:enabled:hover,
    &:is(a):hover {
      @apply border-line-strong bg-fill;
    }
  }

  .pill {
    @apply items-center gap-1.5 rounded-md px-1.5 py-0.5;
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-fill-strong;
    }
  }

  .bare {
    @apply rounded-sm;
  }

  /* It stays so when it's pointed */
  .selected:not(.bare) {
    &,
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-fill-strong;
    }
  }
  .card.selected {
    &,
    &:enabled:hover,
    &:is(a):hover {
      @apply border-accent;
    }
  }
</style>
