<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

export type ProseProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style"
> & {
  /**
   * The rendered HTML. A task is a `<li data-task="open">` or a `<li data-task="done">`, that contains its checkbox then
   * a `<div>`.
   */
  children: Snippet;
  /** `sm` is for a preview, e.g. in a popover. */
  size?: "sm" | "md";
  /** For what's only a reminder of the text. */
  muted?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  /** The style of the HTML that comes from Markdown. What has a class, e.g. a shared component in it, keeps its own. */
  let {
    children,
    size = "md",
    muted = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: ProseProps = $props();
</script>

<div
  bind:this={ref}
  {...rest}
  class={["prose", size, muted && "muted", extraClass]}
>
  {@render children()}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .prose {
    @apply min-w-0 text-content wrap-break-word;

    /* Its elements come from the Markdown renderers, out of this component's scope */
    :global {
      /* Blocks, spaced evenly; headings set further apart from what precedes them */
      :where(p, ul, ol, blockquote, pre, table, hr, h1, h2, h3, h4, h5, h6) + * {
        @apply mt-(--prose-space);
      }
      * + :where(h1, h2, h3, h4, h5, h6) {
        @apply mt-(--prose-heading-space);
      }

      :where(h1, h2, h3, h4, h5, h6) {
        @apply font-semibold text-content-strong;
      }

      strong:not([class]) {
        @apply font-semibold text-content-strong;
      }
      em:not([class]) {
        @apply italic;
      }
      del:not([class]) {
        @apply text-content-muted line-through;
      }

      a:not([class]) {
        @apply link-text cursor-pointer rounded-sm focus-ring;
      }

      /* As `Code` */
      code:not([class]) {
        @apply rounded-sm bg-fill px-1 py-0.5 font-mono text-small text-content-strong;
        -webkit-box-decoration-break: clone;
        box-decoration-break: clone;
      }
      pre:not([class]) {
        @apply overflow-x-auto rounded-lg border border-line bg-fill-subtle p-3 font-mono text-small focus-ring;
        code {
          @apply bg-transparent p-0 text-content;
        }
      }

      blockquote {
        @apply border-l-2 border-line-strong pl-3 text-content-muted italic;
      }

      hr:not([class]) {
        @apply border-line;
      }

      ul:not([class]) {
        @apply list-disc pl-5;
      }
      ol:not([class]) {
        @apply list-decimal pl-5;
      }
      li::marker {
        @apply text-content-muted;
      }
      li + li,
      li > :where(ul, ol) {
        @apply mt-1;
      }

      /* Its box where the bullet would be */
      li[data-task] {
        @apply -ml-5 flex list-none items-start gap-2;
        /* On the first line of its text */
        > :first-child {
          @apply mt-(--prose-task-offset) shrink-0;
        }
        > div:last-child {
          @apply min-w-0 flex-1;
        }
      }
      /* Done: muted, and struck through unless it holds other items */
      li[data-task="done"] > div:last-child {
        @apply text-content-muted;
        &:not(:has(ul, ol)) {
          @apply line-through;
        }
        :where(ul, ol) {
          @apply text-content;
        }
      }

      /* As `Table` */
      table:not([class]) {
        @apply w-full border-separate border-spacing-0 overflow-hidden rounded-lg border border-line text-left;
      }
      th:not([class]) {
        @apply border-b border-line px-3 py-2 text-caption font-semibold tracking-wider text-content-muted uppercase;
      }
      td:not([class]) {
        @apply border-b border-line-subtle px-3 py-2 tabular-nums;
      }
      tr:last-child td:not([class]) {
        @apply border-b-0;
      }
    }
  }

  .md {
    @apply text-control;
    --prose-space: --spacing(3);
    --prose-heading-space: --spacing(5);
    --prose-task-offset: --spacing(1);
    :global(:where(h1)) {
      @apply text-heading;
    }
    :global(:where(h2)) {
      @apply text-title;
    }
  }

  .sm {
    @apply text-body;
    --prose-space: --spacing(2);
    --prose-heading-space: --spacing(3);
    --prose-task-offset: --spacing(0.5);
    :global(:where(h1)) {
      @apply text-title;
    }
  }

  .muted {
    @apply text-content-muted;
  }
</style>
