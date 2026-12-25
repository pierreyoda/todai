<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space, Tone } from "../props";

/** The native attributes go to its element. */
export type CardProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "color"
> & {
  children?: Snippet;
  as?: "div" | "section" | "article" | "aside" | "li" | "form";
  padding?: Space;
  /** Between the elements of its content. */
  gap?: Space;
  /** Tints it, e.g. for what needs the user's attention. */
  tone?: Tone;
  /** Above its content, and separated from it. */
  header?: Snippet;
  /** Its header stays at the top while what's around the card scrolls. */
  stickyHeader?: boolean;
  /** Below its content, and separated from it: e.g. its actions. */
  footer?: Snippet;
  /**
   * Pressed as a whole, by the link or the button in it that has the attribute `data-card-action`: it then covers the
   * card. Another control of the card needs the class `relative` to stay above it.
   */
  interactive?: boolean;
  selected?: boolean;
  /** Of what it shows, chosen by the user: that of the card once selected. */
  color?: string | null;
  /** `dashed` is for a place without anything, or a remainder. */
  variant?: "solid" | "dashed";
  /** While another one is highlighted. */
  faded?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import Surface from "../atoms/Surface.svelte";

  /** A group of related content. Never in another card: separate their contents with a divider instead. */
  let {
    children,
    as = "div",
    padding = "lg",
    gap = "md",
    tone = "neutral",
    header,
    stickyHeader = false,
    footer,
    interactive = false,
    selected = false,
    color,
    variant = "solid",
    faded = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: CardProps = $props();
</script>

<Surface
  bind:ref
  {as}
  {tone}
  {...rest}
  class={[
    "card",
    variant === "dashed" && "dashed",
    interactive && "interactive",
    selected && "selected",
    faded && "faded",
    extraClass,
  ]}
  {@attach (element) => {
    element.style.setProperty("--card-color", color ?? null);
  }}
>
  {#if header}
    <div class={["part", "header", `padding-${padding}`, stickyHeader && "sticky-header"]}>
      {@render header()}
    </div>
  {/if}
  {#if children}
    <div class={["part", "content", `padding-${padding}`, `gap-size-${gap}`]}>
      {@render children()}
    </div>
  {/if}
  {#if footer}
    <div class={["part", "footer", `padding-${padding}`]}>
      {@render footer()}
    </div>
  {/if}
</Surface>

<style lang="postcss">
  @reference "../theme.css";

  /* Over the styles of its `Surface`, whose element it is */
  :global(.surface.card) {
    @apply relative flex flex-col;
    @apply transition-[opacity,border-color,background-color] duration-fast;

    &:global(.dashed) {
      @apply border-dashed border-line-strong bg-transparent;
    }

    &:global(.interactive) {
      /* The color of a selected one stays */
      &:not(:global(.selected)):hover {
        @apply border-line-strong bg-fill;
      }
      :global([data-card-action]) {
        @apply static outline-none;
        &::after {
          @apply absolute inset-0 content-[""];
          border-radius: inherit;
        }
        &:not(:disabled)::after {
          @apply cursor-pointer;
        }
      }
      &:has(:global([data-card-action]:focus-visible)) {
        outline: 2px solid var(--color-focus);
        outline-offset: 2px;
      }
    }

    &:global(.selected) {
      --selected-color: var(--card-color, var(--color-accent));
      border-color: color-mix(in oklab, var(--selected-color) 70%, transparent);
      background-color: color-mix(
        in oklab,
        var(--selected-color) 10%,
        transparent
      );
    }

    &:global(.faded) {
      @apply opacity-30;
    }
  }

  .part {
    @apply min-w-0;
  }

  .header {
    @apply border-b border-line-subtle;
    border-start-start-radius: inherit;
    border-start-end-radius: inherit;
  }

  /* Opaque, as the page with the card on it: its content scrolls under it */
  .sticky-header {
    @apply sticky top-0 z-raised;
    background:
      linear-gradient(var(--color-fill-subtle), var(--color-fill-subtle)),
      var(--color-surface-page);
  }

  .content {
    @apply flex min-h-0 flex-1 flex-col;
  }

  .footer {
    @apply border-t border-line-subtle;
  }

  .padding-xs {
    @apply p-1;
  }
  .padding-sm {
    @apply p-2;
  }
  .padding-md {
    @apply p-3;
  }
  .padding-lg {
    @apply p-4;
  }
  .padding-xl {
    @apply p-6;
  }

  .gap-size-xs {
    @apply gap-1;
  }
  .gap-size-sm {
    @apply gap-2;
  }
  .gap-size-md {
    @apply gap-3;
  }
  .gap-size-lg {
    @apply gap-4;
  }
  .gap-size-xl {
    @apply gap-6;
  }
</style>
