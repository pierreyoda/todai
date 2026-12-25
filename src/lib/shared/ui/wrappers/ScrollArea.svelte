<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Space } from "../props";

export type ScrollAreaProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style"
> & {
  children?: Snippet;
  axis?: "vertical" | "horizontal" | "both";
  /** What it contains, for screen readers: needed if it may have no control, since it then receives the focus. */
  label?: string;
  /** Its content fades on the sides where there is more. */
  fade?: boolean;
  /** Around its content, and scrolled with it: e.g. for the focus indicators, which it would cut. */
  padding?: Space;
  /** What's around it doesn't scroll once it's at its end. */
  contained?: boolean;
  /** For its placement only, e.g. its largest height. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLDivElement;
};
</script>

<script lang="ts">
  import type { Attachment } from "svelte/attachments";
  import { type Edges, hasControl, hiddenEdges } from "./scrollArea";

  /**
   * A content that scrolls, in the height or width that its parent leaves it. Tab goes to the controls of its content:
   * without any, to the area itself, which the arrows then scroll.
   */
  let {
    children,
    axis = "vertical",
    label,
    fade = false,
    padding = "none",
    contained = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ScrollAreaProps = $props();

  const NONE: Edges = { start: false, end: false };
  let vertical = $state.raw(NONE);
  let horizontal = $state.raw(NONE);
  let focusable = $state(false);

  const watch: Attachment<HTMLElement> = (area) => {
    const onScroll = () => {
      vertical = hiddenEdges({
        position: area.scrollTop,
        visible: area.clientHeight,
        total: area.scrollHeight,
      });
      horizontal = hiddenEdges({
        position: area.scrollLeft,
        visible: area.clientWidth,
        total: area.scrollWidth,
      });
    };
    const update = () => {
      onScroll();
      const overflows =
        (axis !== "horizontal" && (vertical.start || vertical.end)) ||
        (axis !== "vertical" && (horizontal.start || horizontal.end));
      // Not taken from it while it has it
      focusable =
        (overflows && !hasControl(area)) || area === document.activeElement;
    };

    // Its content may grow without it, and get its controls later
    const resize = new ResizeObserver(update);
    const observeSizes = () => {
      resize.disconnect();
      resize.observe(area);
      for (const child of area.children) resize.observe(child);
    };
    let frame = 0;
    const mutation = new MutationObserver((changes) => {
      if (changes.some(({ target }) => target === area)) observeSizes();
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(update);
    });
    observeSizes();
    mutation.observe(area, {
      childList: true,
      subtree: true,
      attributeFilter: ["disabled", "hidden", "href", "inert"],
    });
    area.addEventListener("scroll", onScroll, { passive: true });
    area.addEventListener("blur", update);
    return () => {
      cancelAnimationFrame(frame);
      resize.disconnect();
      mutation.disconnect();
      area.removeEventListener("scroll", onScroll);
      area.removeEventListener("blur", update);
    };
  };
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex: only when it's the only way to scroll it with the keyboard -->
<div
  bind:this={ref}
  tabindex={focusable ? 0 : undefined}
  role={label ? "region" : undefined}
  aria-label={label}
  {...rest}
  class={[
    "scroll-area",
    axis,
    `padding-${padding}`,
    contained && "contained",
    fade && [
      "fade",
      vertical.start && "more-above",
      vertical.end && "more-below",
      horizontal.start && "more-before",
      horizontal.end && "more-after",
    ],
    extraClass,
  ]}
  {@attach watch}
>
  {@render children?.()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then give it another size */
  @layer components {
    .scroll-area {
      @apply min-h-0 min-w-0;
    }
  }

  /* Relative: what's hidden for screen readers in it scrolls with it, rather than making the page scroll */
  .scroll-area {
    @apply relative focus-ring-inset;
  }

  .vertical {
    @apply overflow-x-hidden overflow-y-auto;
  }
  .horizontal {
    @apply overflow-x-auto overflow-y-hidden;
  }
  .both {
    @apply overflow-auto;
  }

  .contained {
    @apply overscroll-contain;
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

  .fade {
    --above: 0rem;
    --below: 0rem;
    --before: 0rem;
    --after: 0rem;

    &.more-above {
      --above: 1.5rem;
    }
    &.more-below {
      --below: 1.5rem;
    }
    &.more-before {
      --before: 1.5rem;
    }
    &.more-after {
      --after: 1.5rem;
    }

    /* A mask only takes the opacity of its colors. Not on the focus indicator, which it would fade too */
    &:not(:focus-visible) {
      mask-image:
        linear-gradient(
          to bottom,
          transparent,
          var(--color-surface-page) var(--above),
          var(--color-surface-page) calc(100% - var(--below)),
          transparent
        ),
        linear-gradient(
          to right,
          transparent,
          var(--color-surface-page) var(--before),
          var(--color-surface-page) calc(100% - var(--after)),
          transparent
        );
      mask-composite: intersect;
    }
  }
</style>
