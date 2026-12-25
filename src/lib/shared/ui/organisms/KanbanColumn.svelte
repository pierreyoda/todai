<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { DragItem } from "../behaviors/dragAndDrop";
import type { Content, Tone } from "../props";

/** The native attributes go to its section. */
export type KanbanColumnProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title" | "children"
> & {
  title: string;
  /** Before its title, e.g. an avatar: a dot of its `tone` by default. */
  leading?: Snippet;
  tone?: Tone;
  /** After its title, e.g. a badge. */
  marks?: Snippet;
  /** How many cards it has. */
  count?: number;
  /** The same in words, e.g. "3 tickets". */
  countLabel?: string;
  /** At the end of the line of its title, e.g. an estimate. */
  detail?: Content;
  /** Under its title, which is larger then. */
  subtitle?: Content;
  /** Under all that, e.g. a progress bar. */
  header?: Snippet;
  /** Its title and what's around it stay in view while the board scrolls. */
  stickyHeader?: boolean;
  /** Its cards: each in a `li` of a `List`, for instance. */
  children?: Snippet;
  /** Told in place of its cards while it's `empty`. */
  hint?: Content;
  /** By default, if its count is 0. */
  empty?: boolean;
  headingLevel?: 2 | 3 | 4;
  /** The group of the `Draggable` that it receives. */
  accepts?: string;
  /** Called with each one dropped on it, but next to none of its cards. */
  onDrop?: (item: DragItem) => void;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Count from "../atoms/Count.svelte";
  import Dot from "../atoms/Dot.svelte";
  import Heading from "../atoms/Heading.svelte";
  import Text from "../atoms/Text.svelte";
  import { droppable } from "../behaviors/dragAndDrop";

  /** One column of a `KanbanBoard`. */
  const {
    title,
    leading,
    tone,
    marks,
    count,
    countLabel,
    detail,
    subtitle,
    header,
    stickyHeader = false,
    children,
    hint,
    empty = count === 0,
    headingLevel = 2,
    accepts,
    onDrop,
    class: extraClass,
    ...rest
  }: KanbanColumnProps = $props();

  const id = $props.id();
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

<!-- Takes what's dropped anywhere on it: as tall as the board, so that it can be below its cards -->
<section
  aria-labelledby={id}
  {...rest}
  class={["column", extraClass]}
  {@attach accepts && onDrop
    ? droppable(() => ({ group: accepts, area: title, onDrop }))
    : undefined}
>
  <header class={[stickyHeader && "sticky-header", header && "large"]}>
    <div class="line">
      {#if leading}
        {@render leading()}
      {:else if tone}
        <Dot {tone} />
      {/if}
      <div class="names">
        <div class="name">
          <Heading
            {id}
            level={headingLevel}
            size={subtitle ? "control" : "caption"}
            truncate
            title={title}
          >
            {title}
          </Heading>
          {@render marks?.()}
          {#if count !== undefined}
            <Count value={count} variant="tinted" label={countLabel} />
          {/if}
        </div>
        {#if subtitle}
          <Text as="span" size="small" level="muted" truncate tabular>
            {@render content(subtitle)}
          </Text>
        {/if}
      </div>
      {#if detail}
        <Text as="span" size="small" level="muted" weight="medium" tabular class="ml-auto shrink-0">
          {@render content(detail)}
        </Text>
      {/if}
    </div>
    {@render header?.()}
  </header>
  <div class="cards">
    {#if empty && hint}
      <div class={["hint", onDrop && "droppable"]}>{@render content(hint)}</div>
    {:else}
      {@render children?.()}
    {/if}
  </div>
</section>

<style lang="postcss">
  @reference "../theme.css";

  .column {
    @apply flex min-w-0 scroll-m-2 flex-col rounded-xl border border-line-subtle bg-fill-subtle;
    @apply transition-colors duration-fast;

    /* Where a dragged card would go, rather than the line of the library: it lands after the last card */
    &:global(.drop-target) {
      @apply border-accent bg-accent/5;
    }
    &:global(.drop-before)::before,
    &:global(.drop-after)::after {
      @apply hidden;
    }
  }

  header {
    @apply flex flex-col gap-2.5 rounded-t-xl px-3 pt-2.5 pb-0.5;
    &.large,
    &.sticky-header {
      @apply border-b border-line-subtle pt-3 pb-3;
    }
  }

  /* Opaque, as the page with the column on it, since the cards scroll under it */
  .sticky-header {
    @apply sticky top-0 z-raised;
    background: linear-gradient(var(--color-fill-subtle) 0 0)
      var(--color-surface-page);
  }

  .line {
    @apply flex min-w-0 items-center gap-2;
  }

  .names {
    @apply flex min-w-0 flex-col;
  }

  .name {
    @apply flex min-h-6 min-w-0 items-center gap-2;
  }

  .cards {
    @apply flex min-w-0 flex-1 flex-col gap-2 p-2;
  }

  .hint {
    @apply px-3 py-5 text-center text-body text-content-muted;
    &.droppable {
      @apply rounded-lg border border-dashed border-line-strong;
    }
    .column:global(.drop-target) & {
      @apply border-accent text-content;
    }
  }
</style>
