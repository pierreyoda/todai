<script lang="ts">
import type { Snippet } from "svelte";
import { cubicOut } from "svelte/easing";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { prefersReducedMotion } from "svelte/motion";
import { fly } from "svelte/transition";
import IconButton from "../atoms/IconButton.svelte";
import Text from "../atoms/Text.svelte";
import { hasOverlayOpen } from "../behaviors/overlays";
import IconXMark from "../icons/IconXMark.svelte";

/**
 * Floats over the bottom of its container (which must be `relative`) while some of its elements are selected: what to do
 * with them. To be rendered only then.
 */
type ActionBarProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "children"
> & {
  /** What its actions are about, e.g. "With the selected tickets". */
  label: string;
  /** How many elements are selected. */
  count: number;
  /** The count, in words. */
  countLabel?: string;
  /** Next to the count, e.g. why there are too many. */
  detail?: Snippet;
  /** For several rows of choices, one under the other: the count and the actions are then on their side. */
  stacked?: boolean;
  /** The choices or actions. */
  children: Snippet;
  /** After the choices: what applies them. */
  actions?: Snippet;
  /**
   * Clears the selection, asked by its button or by Escape: unless this key is for a modal, a menu or a field.
   * `hadFocus` tells whether the bar takes the focus away with it, which then has to go elsewhere.
   */
  onClear: (hadFocus: boolean) => void;
  clearLabel?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label,
  count,
  countLabel = `${count} selected`,
  detail,
  stacked = false,
  children,
  actions,
  onClear,
  clearLabel = "Clear the selection",
  class: extraClass,
  ...rest
}: ActionBarProps = $props();

let bar = $state<HTMLElement>();
const clear = () => onClear(!!bar?.contains(document.activeElement));

/** Escape is left to what's over the list (a modal, a menu), and to the field being edited. */
const onkeydown = (event: KeyboardEvent) => {
  if (event.key !== "Escape" || event.isComposing) return;
  if (hasOverlayOpen()) return;
  const { target } = event;
  if (
    target instanceof HTMLElement &&
    target.matches(
      "input:not([type=checkbox], [type=radio]), textarea, select, [contenteditable]",
    )
  )
    return;
  clear();
};
</script>

<!-- Before a menu closes on it, which would then look like there was none -->
<svelte:window onkeydowncapture={onkeydown} />

<div
  role="group"
  aria-label={label}
  {...rest}
  bind:this={bar}
  class={["bar", stacked && "stacked", extraClass]}
  transition:fly={{
    y: 24,
    duration: prefersReducedMotion.current ? 0 : 180,
    easing: cubicOut,
  }}
>
  <div class="count">
    <Text as="span" size="control" level="strong" weight="medium" tabular role="status">
      {countLabel}
    </Text>
    {@render detail?.()}
  </div>
  <div class="content">{@render children()}</div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
  <IconButton
    icon={IconXMark}
    label={clearLabel}
    hint="Esc"
    class="clear"
    onclick={clear}
  />
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* Centered with its margins rather than a transform, which its transition sets */
  .bar {
    @apply absolute inset-x-3 bottom-4 z-floating mx-auto flex w-max max-w-[calc(100%-1.5rem)] items-center gap-3;
    @apply rounded-xl py-2 pr-2 pl-4 surface-overlay;
  }

  .count {
    @apply flex shrink-0 items-center gap-3;
  }

  .content {
    @apply flex min-w-0 items-center gap-2;
  }

  .actions {
    @apply flex shrink-0 items-center gap-2;
  }

  /* The rows, then on their side what's about them all */
  .stacked {
    @apply grid gap-x-1 gap-y-2 py-2.5 pr-2.5;
    grid-template: "content count clear" "content actions actions" / minmax(
        0,
        auto
      ) auto auto;

    .count {
      @apply gap-2;
      grid-area: count;
    }
    .content {
      @apply mr-2 flex-col items-start justify-center self-stretch border-r border-line pr-3;
      grid-area: content;
    }
    .actions {
      grid-area: actions;
    }
    > :global(.clear) {
      grid-area: clear;
    }
  }
</style>
