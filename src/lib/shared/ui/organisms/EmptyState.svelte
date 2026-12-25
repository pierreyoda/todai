<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content, IconComponent } from "../props";

export type EmptyStateProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "title" | "color"
> & {
  title: Content;
  /** What to do, or where to look. */
  hint?: Content;
  icon?: IconComponent;
  /** In place of the icon: some markup, only for the eye. */
  illustration?: Snippet;
  /** Its buttons. */
  actions?: Snippet;
  /** `lg` is for a screen, and `sm` for a list, a table or a card. */
  size?: "sm" | "lg";
  /** That of the large icon: a neutral one doesn't move. */
  tone?: "neutral" | "accent";
  /** In place of the tone, chosen by the user: e.g. of the tag without tickets. */
  color?: string | null;
  /** The icon slowly turns, e.g. a sun. */
  turning?: boolean;
  /** Of its title, for screen readers: only a text without it, e.g. in a button. */
  level?: 1 | 2 | 3 | 4 | 5 | 6;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { prefersReducedMotion } from "svelte/motion";
  import { fly } from "svelte/transition";
  import Icon from "../atoms/Icon.svelte";
  import IconTile from "../atoms/IconTile.svelte";
  import { colorOf } from "../props";

  /** A list or a screen without content: why, and what to do about it. */
  const {
    title,
    hint,
    icon,
    illustration,
    actions,
    size = "lg",
    tone = "accent",
    color,
    turning = false,
    level = size === "lg" ? 2 : undefined,
    class: extraClass,
    ...rest
  }: EmptyStateProps = $props();

  const isStill = $derived(tone === "neutral" && !color);
</script>

{#snippet content(it: Content)}
  {#if typeof it === "string"}{it}{:else}{@render it()}{/if}
{/snippet}

<div
  {...rest}
  class={["empty", size, extraClass]}
  style:--empty-color={colorOf({ tone, color })}
  in:fly={{
    y: size === "lg" ? 16 : 0,
    duration: size === "lg" && !prefersReducedMotion.current ? 300 : 0,
    easing: cubicOut,
  }}
>
  {#if illustration}
    <div class="illustration" aria-hidden="true">{@render illustration()}</div>
  {:else if icon && size === "sm"}
    <IconTile {icon} shape="circle" size="lg" class="mb-1" />
  {:else if icon}
    <div class={["scene", isStill && "still"]} aria-hidden="true">
      {#if !isStill}
        <span class="ripple"></span>
        <span class="ripple delayed"></span>
      {/if}
      <span class="disc">
        <span class={["drawing", turning && "turning"]}>
          <Icon {icon} size={isStill ? "lg" : "xl"} />
        </span>
      </span>
    </div>
  {/if}
  <svelte:element this={level ? `h${level}` : "span"} class="title">
    {@render content(title)}
  </svelte:element>
  {#if hint}
    <span class="hint">{@render content(hint)}</span>
  {/if}
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .empty {
    @apply flex min-w-0 flex-col items-center justify-center gap-1 text-center;
  }

  /* In the middle of what's left of the screen */
  .lg {
    @apply grow gap-2 self-stretch p-8;
  }

  .title {
    @apply max-w-full text-body font-medium text-balance wrap-anywhere text-content-strong;
    .lg & {
      @apply max-w-md text-heading font-semibold;
    }
  }

  .hint {
    @apply max-w-xs text-small text-pretty text-content-muted;
    .lg & {
      @apply max-w-sm text-body;
    }
  }

  .actions {
    @apply mt-2 flex flex-wrap items-center justify-center gap-2;
  }

  .illustration {
    @apply mb-3;
  }

  .scene {
    @apply relative mb-6 flex size-40 items-center justify-center;
    &.still {
      @apply mb-2 size-16;
    }
  }

  /* Rings expanding outwards from the disc, staggered */
  .ripple {
    @apply absolute inset-6 rounded-full border opacity-0;
    border-color: var(--empty-color);
    animation: ripple 4s ease-out infinite;
  }
  .delayed {
    animation-delay: 2s;
  }

  .disc {
    @apply flex size-28 items-center justify-center rounded-full border border-line;
    background-image: radial-gradient(
      circle,
      color-mix(in oklab, var(--empty-color) 22%, transparent),
      transparent 70%
    );
    color: var(--empty-color);
    .still & {
      @apply size-16;
    }
  }

  .drawing {
    @apply inline-flex;
  }
  .turning {
    animation: turn 24s linear infinite;
  }

  @keyframes ripple {
    0% {
      transform: scale(1);
      opacity: 0.6;
    }
    100% {
      transform: scale(1.5);
      opacity: 0;
    }
  }

  @keyframes turn {
    to {
      transform: rotate(360deg);
    }
  }
</style>
