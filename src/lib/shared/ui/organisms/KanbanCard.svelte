<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

/** The native attributes go to the card itself. */
export type KanbanCardProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title" | "color" | "children"
> & {
  title: string;
  as?: "article" | "div" | "li";
  /** Before its title, e.g. a checkbox. */
  leading?: Snippet;
  /** Right after its title: e.g. a mark, and the menu that also moves it to another column. */
  actions?: Snippet;
  /** Only shows its actions once it's pointed or has the focus. */
  hideActions?: boolean;
  /** Under its title: tags, links, dates. */
  meta?: Snippet;
  /** Under the rest, e.g. a `ProgressBar`. */
  progress?: Snippet;
  /** After a line. */
  footer?: Snippet;
  /** Makes it a button, as a whole, under its other controls. */
  onOpen?: () => void;
  completed?: boolean;
  /** Less visible than the others, e.g. for what's set aside. */
  muted?: boolean;
  /** Hardly visible, while others stand out. */
  faded?: boolean;
  selected?: boolean;
  /** Chosen by the user, e.g. a chantier's: that of its selection. */
  color?: string | null;
  /** While it's dragged. */
  dragged?: boolean;
  /** Cuts its title after this number of lines. */
  titleLines?: number;
  headingLevel?: 2 | 3 | 4 | 5;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Heading from "../atoms/Heading.svelte";

  /** One card of a `KanbanColumn`. Put it in a `Draggable` to move it. */
  const {
    title,
    as = "article",
    leading,
    actions,
    hideActions = false,
    meta,
    progress,
    footer,
    onOpen,
    completed = false,
    muted = false,
    faded = false,
    selected = false,
    color,
    dragged = false,
    titleLines,
    headingLevel = 3,
    class: extraClass,
    onpointerenter,
    onpointerleave,
    ...rest
  }: KanbanCardProps = $props();

  /**
   * Whether the pointer is over it: tracked rather than read from `:hover`, which WebKit leaves on the card a drag started
   * from until the next click, as it never gets the mouse's release during a drag.
   */
  let hovered = $state(false);
</script>

{#snippet name()}
  <span class={["title", titleLines && "clamped"]} style:--lines={titleLines}>
    {title}
  </span>
{/snippet}

<svelte:element
  this={as}
  {...rest}
  class={[
    "card",
    completed && "completed",
    muted && "muted",
    faded && "faded",
    selected && "selected",
    dragged && "dragged",
    onOpen && "openable",
    hovered && "hovered",
    extraClass,
  ]}
  style:--card-color={color}
  onpointerenter={(event: PointerEvent & { currentTarget: HTMLElement }) => {
    hovered = true;
    onpointerenter?.(event);
  }}
  onpointerleave={(event: PointerEvent & { currentTarget: HTMLElement }) => {
    hovered = false;
    onpointerleave?.(event);
  }}
>
  <div class="top">
    {#if leading}
      <div class="leading">{@render leading()}</div>
    {/if}
    <div class="heading">
      <Heading level={headingLevel} size="control">
        {#if onOpen}
          <button type="button" title={titleLines ? title : undefined} onclick={onOpen}>
            {@render name()}
          </button>
        {:else}
          {@render name()}
        {/if}
      </Heading>
    </div>
    {#if actions}
      <div class={["actions", hideActions && "hidden-actions"]}>
        {@render actions()}
      </div>
    {/if}
  </div>
  {#if meta}
    <div class={["meta", leading && "indented"]}>{@render meta()}</div>
  {/if}
  {#if progress}
    <div class={["progress", leading && "indented"]}>{@render progress()}</div>
  {/if}
  {#if footer}
    <div class="footer">{@render footer()}</div>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .card {
    /* Its layers stay in it: what opens it, then its other controls */
    @apply relative isolate flex min-w-0 flex-col gap-1.5 rounded-lg border border-line bg-surface-raised px-3 py-2;
    @apply transition-[opacity,background-color,border-color] duration-fast;
    /* Rather than `:hover`: see `hovered` */
    &.hovered {
      @apply border-line-strong;
    }
  }

  .completed,
  .muted {
    @apply border-line-subtle bg-fill-subtle;
    .title {
      @apply text-content-muted;
    }
  }

  .selected {
    --selection: var(--card-color, var(--color-accent));
    border-color: color-mix(in oklab, var(--selection) 70%, transparent);
    background-color: color-mix(
      in oklab,
      var(--color-surface-raised),
      var(--selection) 10%
    );
    &.hovered {
      border-color: var(--selection);
    }
  }

  .faded {
    @apply opacity-30;
  }
  .dragged {
    @apply opacity-40;
  }

  .top {
    @apply flex min-w-0 items-start gap-2;
  }

  /* As tall as the first line of the title, to be centered on it */
  .leading,
  .actions {
    @apply flex h-6 shrink-0 items-center gap-1;
  }

  .heading {
    @apply min-w-0 flex-1;
  }
  .title {
    /* Not balanced, as the titles of pages are: next to it, there is room left */
    @apply block font-medium text-wrap text-content-strong wrap-anywhere;
  }
  .clamped {
    @apply overflow-hidden;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    -webkit-line-clamp: var(--lines);
    line-clamp: var(--lines);
  }

  button {
    @apply block w-full cursor-pointer text-left focus:outline-none;
    /* It covers the whole card, its border too */
    &::after {
      @apply absolute -inset-px rounded-lg content-[""];
    }
    &:focus-visible::after {
      outline: 2px solid var(--color-focus);
      outline-offset: 2px;
    }
  }

  .actions {
    @apply -mr-1.5;
  }
  .hidden-actions {
    @apply opacity-0 transition-opacity duration-fast;
    .hovered &,
    &:focus-within,
    /* While the menu of an action is open too: the focus is in it */
    &:has(:global([aria-expanded="true"])) {
      @apply opacity-100;
    }
  }

  /* Past what's before the title */
  .meta {
    @apply flex min-w-0 flex-wrap items-center gap-x-3 gap-y-1.5 text-small text-content-muted;
  }
  .indented {
    @apply pl-6;
  }

  .footer {
    @apply mt-0.5 flex min-w-0 items-center gap-2 border-t border-line-subtle pt-2 text-small text-content-muted;
  }

  /* Above what opens it, which still gets the presses between them */
  .openable :is(.leading, .actions, .meta, .progress, .footer) {
    @apply pointer-events-none relative z-1;
    :global(:is(a, button, input, select, textarea, label, [tabindex], [role="button"])) {
      @apply pointer-events-auto;
    }
  }
</style>
