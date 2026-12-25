<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { Content, IconComponent, Tone } from "../props";

/** The native attributes go to its content: a button with an `onclick`, or a link with an `href`. */
export type ChipProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "color" | "children" | "type" | "value"
> & {
  label: string;
  /** Muted, after the label: e.g. what sets it apart. */
  detail?: Content;
  icon?: IconComponent;
  /** In place of the icon, e.g. a dot, or an icon with its own color. */
  leading?: Snippet;
  /** After its words, e.g. a state. If it can be used, e.g. a link, the chip itself can't. */
  trailing?: Snippet;
  /** What it needs, or what's wrong with it. */
  tone?: Tone;
  /** Chosen by the user, e.g. a tag's: tints it, with a dot if it has no icon. */
  color?: string | null;
  /** Makes it a link. */
  href?: string;
  /** For a link: opens in the browser of the system. */
  external?: boolean;
  /** Picked, or with its details open: tell it as well with `aria-pressed` or `aria-expanded`. */
  selected?: boolean;
  /** Its label is less visible, e.g. for what's over. */
  muted?: boolean;
  /** Adds a button to remove it, which Delete and Backspace also do. */
  onRemove?: () => void;
  removeLabel?: string;
  /** Heights of 24 and 28px. */
  size?: "sm" | "md";
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the element of its content. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import Dot from "../atoms/Dot.svelte";
  import Icon from "../atoms/Icon.svelte";
  import IconXMark from "../icons/IconXMark.svelte";
  import { colorOf } from "../props";

  /** An object in a compact form: a link, a filter, a choice. */
  let {
    label,
    detail,
    icon,
    leading,
    trailing,
    tone = "neutral",
    color,
    href,
    external = false,
    selected = false,
    muted = false,
    onRemove,
    removeLabel = `Remove ${label}`,
    size = "md",
    title = label,
    disabled = false,
    onclick,
    onkeydown,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ChipProps = $props();

  const element = $derived(
    href && !disabled ? "a" : onclick || href ? "button" : "span",
  );

  /** From its content or its remove button, not from what else is in it. */
  const removeOnKey = (event: KeyboardEvent) => {
    if (
      !onRemove ||
      disabled ||
      event.isComposing ||
      event.target !== event.currentTarget ||
      (event.key !== "Delete" && event.key !== "Backspace")
    )
      return;
    event.preventDefault();
    onRemove();
  };
</script>

<span
  class={[
    "chip",
    size,
    selected && "selected",
    color ? "colored" : tone !== "neutral" && "toned",
    element !== "span" && !disabled && "usable",
    disabled && "disabled",
    extraClass,
  ]}
  style:--chip-color={color || tone !== "neutral"
    ? colorOf({ tone, color })
    : undefined}
>
  <svelte:element
    this={element}
    bind:this={ref}
    target={element === "a" && external ? "_blank" : undefined}
    rel={element === "a" && external ? "noreferrer" : undefined}
    {...rest}
    href={element === "a" ? href : undefined}
    type={element === "button" ? "button" : undefined}
    disabled={element === "button" ? disabled : undefined}
    {title}
    class="content"
    {onclick}
    onkeydown={(event: KeyboardEvent & { currentTarget: HTMLButtonElement }) => {
      removeOnKey(event);
      onkeydown?.(event);
    }}
  >
    {#if leading}
      <span class="leading">{@render leading()}</span>
    {:else if icon}
      <span class="leading"><Icon {icon} size={size === "sm" ? "xs" : "sm"} /></span>
    {:else if color}
      <Dot {color} />
    {/if}
    <span class={["label", muted && "muted"]}>{label}</span>
    {#if detail}
      <span class="detail">
        {#if typeof detail === "string"}{detail}{:else}{@render detail()}{/if}
      </span>
    {/if}
    {@render trailing?.()}
  </svelte:element>
  {#if onRemove}
    <button
      type="button"
      class="remove"
      aria-label={removeLabel}
      title={removeLabel}
      {disabled}
      onclick={onRemove}
      onkeydown={removeOnKey}
    >
      <Icon icon={IconXMark} size={size === "sm" ? "xs" : "sm"} />
    </button>
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .chip {
      @apply inline-flex max-w-full min-w-0;
    }
  }

  .chip {
    @apply items-stretch rounded-md border border-line bg-fill align-middle font-medium whitespace-nowrap text-content-strong;
    @apply transition-colors duration-fast;
  }

  .sm {
    @apply h-6 text-small;
  }
  .md {
    @apply h-7 text-body;
  }

  .content {
    @apply inline-flex min-w-0 flex-1 items-center gap-1.5 rounded-md px-1.5 text-left tabular-nums focus-ring;
    .md & {
      @apply px-2;
    }
    .usable & {
      @apply cursor-pointer;
    }
  }

  .usable:hover {
    @apply border-line-strong bg-fill-strong;
  }

  .toned {
    border-color: color-mix(in oklab, var(--chip-color) 30%, transparent);
    background-color: color-mix(in oklab, var(--chip-color) 10%, transparent);
    color: var(--chip-color);
    &.usable:hover {
      border-color: color-mix(in oklab, var(--chip-color) 60%, transparent);
    }
  }

  /* The user's color never applies to the text */
  .colored {
    border-color: color-mix(in oklab, var(--chip-color) 50%, transparent);
    background-color: color-mix(in oklab, var(--chip-color) 12%, transparent);
    &.usable:hover {
      background-color: color-mix(in oklab, var(--chip-color) 22%, transparent);
    }
  }

  .selected:not(.colored) {
    @apply border-accent bg-fill-strong text-content-strong;
  }
  .selected.colored {
    border-color: var(--chip-color);
    background-color: color-mix(in oklab, var(--chip-color) 22%, transparent);
  }

  .disabled {
    @apply opacity-50;
    .content,
    .remove {
      @apply cursor-not-allowed;
    }
  }

  .leading {
    @apply inline-flex shrink-0 items-center text-content-muted;
    .toned:not(.selected) & {
      color: inherit;
    }
  }

  .label {
    @apply min-w-0 truncate;
    &.muted {
      @apply text-content;
    }
  }

  .detail {
    @apply min-w-0 shrink-[4] truncate font-normal text-content;
  }

  /* As high as the chip, and never narrower than a target can be */
  .remove {
    @apply -my-px -mr-px inline-flex w-6 shrink-0 cursor-pointer items-center justify-center rounded-md text-content-muted focus-ring;
    @apply transition-colors duration-fast;
    .md & {
      @apply w-7;
    }
    &:enabled:hover {
      @apply bg-fill-strong text-content-strong;
    }
  }
</style>
