<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space, Tone } from "../props";

export type SurfaceProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style"
> & {
  children?: Snippet;
  as?: "div" | "section" | "article" | "aside" | "li" | "form";
  /** `flat` is for cards, `overlay` for menus and popovers, `panel` for what touches an edge of the window. */
  level?: "flat" | "overlay" | "modal" | "panel";
  /** That of its level by default. */
  radius?: "none" | "md" | "lg" | "xl" | "2xl";
  padding?: Space;
  /** Tints it. */
  tone?: Tone;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import { colorOf } from "../props";

  /** The base of `Card`, `Popover` and `Modal`: prefer these. */
  let {
    children,
    as = "div",
    level = "flat",
    radius = level === "modal" ? "2xl" : level === "panel" ? "none" : "xl",
    padding = "none",
    tone = "neutral",
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SurfaceProps = $props();
</script>

<svelte:element
  this={as}
  bind:this={ref}
  {...rest}
  class={[
    "surface",
    level,
    `radius-${radius}`,
    `padding-${padding}`,
    tone !== "neutral" && "tinted",
    extraClass,
  ]}
  style:--tone={tone === "neutral" ? undefined : colorOf({ tone })}
>
  {@render children?.()}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then give it another width */
  @layer components {
    .surface {
      @apply min-w-0;
    }
  }

  .surface {
    @apply text-content;
  }

  .flat {
    @apply border border-line bg-fill-subtle;
  }
  .overlay {
    @apply surface-overlay;
  }
  .modal {
    @apply border border-line bg-surface-raised shadow-modal;
  }
  .panel {
    @apply bg-surface-panel;
  }

  /* 8% rather than 10%: a text in the accent stays readable when it's itself on a card */
  .tinted {
    border-color: color-mix(in oklab, var(--tone) 30%, transparent);
    background-color: color-mix(in oklab, var(--tone) 8%, transparent);
    &:is(.overlay, .modal) {
      background-color: color-mix(
        in oklab,
        var(--tone) 8%,
        var(--color-surface-raised)
      );
    }
  }

  .radius-md {
    @apply rounded-md;
  }
  .radius-lg {
    @apply rounded-lg;
  }
  .radius-xl {
    @apply rounded-xl;
  }
  .radius-2xl {
    @apply rounded-2xl;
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
</style>
