<script lang="ts" generics="Item extends { id: string }">
import type { Snippet } from "svelte";
import { type NotionColor, NotionColorDot } from "#core/integrations";
import Button from "#shared/ui/Button.svelte";
import Collapse from "#shared/ui/Collapse.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";

/** The page listing the sprints, or the chantiers, by state. */
type PlanningOverviewProps = {
  title: string;
  /** What they're for. */
  subtitle: string;
  /** The button's, e.g. "New sprint". */
  createLabel: string;
  onCreate: () => void;
  /** Before this button, e.g. another way to add some. */
  actions?: Snippet;
  /** Those without items aren't shown. */
  sections: readonly {
    /** Its title by default: for those that can have the same. */
    key?: string;
    title: string;
    items: readonly Item[];
    /** Before the title. */
    color?: NotionColor;
    /** Closed at first, for the user to open it. */
    isClosed?: boolean;
    /** How many there are, if `items` are only some of them. */
    total?: number;
  }[];
  /** What's told when there are none at all. */
  empty: string;
  /** An item's content, in a link to its page. */
  item: Snippet<[Item]>;
  hrefOf: (item: Item) => string;
  /** After this content, out of the link: e.g. a button. */
  itemAction?: Snippet<[Item]>;
  /** Above the items of the section `key`, if it's one that opens. */
  filter?: Snippet<[key: string | undefined]>;
  /** Above the sections. */
  children?: Snippet;
};
const {
  title,
  subtitle,
  createLabel,
  onCreate,
  actions,
  sections,
  empty,
  item: itemContent,
  hrefOf,
  itemAction,
  filter,
  children,
}: PlanningOverviewProps = $props();

const shown = $derived(sections.filter(({ items }) => items.length > 0));
</script>

{#snippet list(items: readonly Item[])}
  <ul class="items">
    {#each items as item (item.id)}
      <li class="item">
        <a class="link" href={hrefOf(item)}>{@render itemContent(item)}</a>
        {#if itemAction}
          <!-- Over the link, which covers the whole item -->
          <div class="relative empty:hidden">{@render itemAction(item)}</div>
        {/if}
      </li>
    {/each}
  </ul>
{/snippet}

<section class="overview">
  <header class="header">
    <div class="min-w-0 flex-1">
      <h1 class="title">{title}</h1>
      <p class="subtitle">{subtitle}</p>
    </div>
    {@render actions?.()}
    <Button onclick={onCreate}>
      <IconPlus class="self-center" />
      {createLabel}
    </Button>
  </header>
  {@render children?.()}
  {#each shown as { key, title: sectionTitle, items, color, isClosed, total } (key ?? sectionTitle)}
    <section>
      {#if isClosed}
        <Collapse headingLevel={2} class="-ml-2">
          {#snippet summary()}
            <span class="section-title">{sectionTitle}</span>
            <span class="count">
              {total === undefined ? items.length : `${items.length} of ${total}`}
            </span>
          {/snippet}
          <!-- Room for the outlines, which would be cut -->
          <div class="pt-2 pr-1 pb-1 pl-2">
            {@render filter?.(key)}
            {@render list(items)}
          </div>
        </Collapse>
      {:else}
        <h2 class="section-title mb-2">
          {#if color}
            <NotionColorDot {color} />
          {/if}
          {sectionTitle}
          <span class="count">{items.length}</span>
        </h2>
        {@render list(items)}
      {/if}
    </section>
  {:else}
    <p class="empty">{empty}</p>
  {/each}
</section>

<style lang="postcss">
  @reference "tailwindcss";

  .overview {
    /* Takes the width left by the side panel, and scrolls on its own */
    @apply flex h-full min-w-0 flex-1 flex-col gap-6 overflow-y-auto p-6;
  }

  .header {
    @apply flex items-start gap-4;
  }

  .title {
    @apply text-xl font-semibold text-white;
  }

  .subtitle {
    @apply mt-1 text-sm text-slate-400;
  }

  .section-title {
    @apply flex items-center gap-2 text-xs/6 font-semibold tracking-wider text-slate-400 uppercase;
  }

  span.section-title {
    @apply inline-flex;
  }

  .count {
    @apply ml-1 text-xs/6 font-normal tracking-normal text-slate-500 tabular-nums;
  }

  .items {
    @apply @container flex flex-col gap-1.5;
  }

  .item {
    @apply relative flex items-center gap-4 rounded-lg border border-slate-600 bg-slate-800 px-4 py-3 transition-colors;
    @apply hover:border-slate-400 hover:bg-slate-700;
  }

  .link {
    @apply flex min-w-0 flex-1 items-center gap-4 outline-hidden;
    /* The whole item opens its page */
    @apply after:absolute after:-inset-px after:rounded-lg;
    @apply focus-visible:after:outline-2 focus-visible:after:outline-blue-500;
  }

  .empty {
    @apply m-auto max-w-sm text-center text-sm text-slate-400;
  }
</style>
