<script lang="ts" module>
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { IconComponent, Size, Tone } from "../props";

/** The native attributes go to its button, or to its link if it has an `href`. */
export type IconButtonProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "children" | "aria-label"
> & {
  icon: IconComponent;
  /** What it does: for screen readers, and shown in its tooltip. */
  label: string;
  /** Muted text after the label in the tooltip, e.g. a shortcut. */
  hint?: string;
  variant?: "ghost" | "secondary" | "danger";
  /** That of its icon, also when it's pointed: e.g. a marker. */
  tone?: Tone;
  /** Sides of 24, 28, 36 and 44px. */
  size?: Size;
  /** For what it turns on or off. */
  pressed?: boolean;
  /** While its action is in progress. */
  pending?: boolean;
  /** Without the tooltip, e.g. next to its label in words. */
  hideTooltip?: boolean;
  /** Makes it a link. */
  href?: string;
  /** For a link: opens in the browser of the system. */
  external?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import { tooltip } from "../behaviors/tooltip";
  import IconSpinner from "../icons/IconSpinner.svelte";
  import Icon from "./Icon.svelte";

  let {
    type = "button",
    icon,
    label,
    hint,
    variant = "ghost",
    tone,
    size = "sm",
    pressed,
    pending = false,
    hideTooltip = false,
    href,
    external = false,
    disabled = false,
    onclick,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: IconButtonProps = $props();

  const isLink = $derived(!!href && !disabled);

  const handleClick: HTMLButtonAttributes["onclick"] = (event) => {
    if (pending) event.preventDefault();
    else onclick?.(event);
  };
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
  aria-label={label}
  aria-pressed={pressed}
  aria-busy={pending || undefined}
  aria-disabled={pending || undefined}
  class={["icon-button", variant, size, pressed && "pressed", extraClass]}
  onclick={handleClick}
  {@attach hideTooltip ? undefined : tooltip(label, { hint })}
>
  <Icon
    icon={pending ? IconSpinner : icon}
    size={size === "lg" ? "md" : "sm"}
    spin={pending}
    {tone}
  />
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .icon-button {
      @apply inline-flex shrink-0;
    }
  }

  .icon-button {
    @apply cursor-pointer items-center justify-center border border-transparent text-content-muted focus-ring;
    @apply transition-colors duration-fast;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
    /* Also while what it opens is open */
    &:enabled:hover,
    &:is(a):hover,
    &[aria-expanded="true"] {
      @apply bg-fill-strong text-content-strong;
    }

    &[aria-busy="true"] {
      @apply cursor-progress;
    }

    &.xs {
      @apply size-6 rounded-md;
    }
    &.sm {
      @apply size-7 rounded-md;
    }
    &.md {
      @apply size-9 rounded-lg;
    }
    &.lg {
      @apply size-11 rounded-lg;
    }
  }

  .secondary {
    @apply border-line bg-fill;
    &:enabled:hover,
    &:is(a):hover,
    &[aria-expanded="true"] {
      @apply border-line-strong;
    }
  }

  .danger {
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-danger/8 text-danger;
    }
  }

  .pressed {
    @apply bg-fill-strong text-accent;
    &:enabled:hover,
    &:is(a):hover {
      @apply text-accent;
    }
  }
</style>
