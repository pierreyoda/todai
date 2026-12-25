<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { IconComponent, Size } from "../props";

/** The attributes of a native button (`aria-*`, `title`, `form`...) go to it, or to the link if it has an `href`. */
export type ButtonProps = Omit<HTMLButtonAttributes, "style" | "class"> & {
  children?: Snippet;
  /** `primary` is for the main action of a view, `danger` for what deletes or removes something. */
  variant?: "primary" | "secondary" | "ghost" | "danger";
  /** For a `secondary` or a `ghost` one: `danger` is for what removes something, but isn't the main action. */
  tone?: "neutral" | "danger";
  /** Heights of 24, 28, 36 and 44px. */
  size?: Size;
  icon?: IconComponent;
  iconEnd?: IconComponent;
  /** Makes it a link. */
  href?: string;
  /** For a link: opens in the browser of the system. */
  external?: boolean;
  /** While its action is in progress: it keeps its width, and can't be clicked again. */
  pending?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLButtonElement;
};
</script>

<script lang="ts">
  import IconSpinner from "../icons/IconSpinner.svelte";
  import Icon from "./Icon.svelte";

  let {
    type = "button",
    children,
    variant = "primary",
    tone = "neutral",
    size = "md",
    icon,
    iconEnd,
    href,
    external = false,
    pending = false,
    disabled = false,
    onclick,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ButtonProps = $props();

  const isLink = $derived(!!href && !disabled);
  const iconSize = $derived(size === "lg" ? "md" : "sm");

  const handleClick: HTMLButtonAttributes["onclick"] = (event) => {
    // Nor does it submit its form again
    if (pending) event.preventDefault();
    else onclick?.(event);
  };
</script>

<svelte:element
  this={isLink ? "a" : "button"}
  bind:this={
    () => ref, (element) => (ref = element as HTMLButtonElement | undefined)
  }
  target={isLink && external ? "_blank" : undefined}
  rel={isLink && external ? "noreferrer" : undefined}
  {...rest}
  href={isLink ? href : undefined}
  type={isLink ? undefined : type}
  disabled={isLink ? undefined : disabled}
  aria-busy={pending || undefined}
  aria-disabled={pending || undefined}
  class={[
    "button",
    variant,
    size,
    tone === "danger" && "toned",
    pending && "pending",
    extraClass,
  ]}
  onclick={handleClick}
>
  <span class="content">
    {#if icon}<Icon {icon} size={iconSize} />{/if}
    {@render children?.()}
    {#if iconEnd}<Icon icon={iconEnd} size={iconSize} />{/if}
  </span>
  {#if pending}
    <span class="progress"><Icon icon={IconSpinner} size={iconSize} spin /></span>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .button {
      @apply relative inline-flex max-w-full shrink-0;
    }
  }

  .button {
    @apply cursor-pointer items-center justify-center border border-transparent font-semibold whitespace-nowrap select-none focus-ring;
    @apply transition-colors duration-fast;
    @apply disabled:cursor-not-allowed disabled:opacity-50;

    &.xs {
      @apply h-6 rounded-md px-2 text-small;
    }
    &.sm {
      @apply h-7 rounded-md px-2.5 text-body;
    }
    &.md {
      @apply h-9 rounded-lg px-3 text-control;
    }
    &.lg {
      @apply h-11 rounded-lg px-4 text-control;
    }
  }

  .content {
    @apply inline-flex min-w-0 items-center justify-center gap-2;
    .xs &,
    .sm & {
      @apply gap-1.5;
    }
  }

  .primary {
    @apply bg-accent-solid text-content-on-solid;
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-accent-solid-hover;
    }
  }

  .danger {
    @apply bg-danger-solid text-content-on-solid;
    &:enabled:hover,
    &:is(a):hover {
      @apply bg-danger-solid-hover;
    }
  }

  .secondary {
    @apply border-line bg-fill text-content-strong;
    &:enabled:hover,
    &:is(a):hover,
    &[aria-expanded="true"] {
      @apply border-line-strong bg-fill-strong;
    }
  }

  .ghost {
    @apply text-content-strong;
    &:enabled:hover,
    &:is(a):hover,
    &[aria-expanded="true"] {
      @apply bg-fill-strong;
    }
  }

  .toned:is(.secondary, .ghost) {
    @apply text-danger;
    &:enabled:hover,
    &:is(a):hover,
    &[aria-expanded="true"] {
      @apply bg-danger/8;
    }
  }

  /* Its content still takes its width, under the progress indicator */
  .pending {
    @apply cursor-progress;
    .content {
      @apply opacity-0;
    }
  }

  .progress {
    @apply absolute inset-0 flex items-center justify-center;
  }
</style>
