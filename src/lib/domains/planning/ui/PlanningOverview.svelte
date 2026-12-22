<script lang="ts" generics="Item extends { id: string }">
import type { Snippet } from "svelte";
import Button from "#shared/ui/Button.svelte";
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
  sections: readonly { title: string; items: readonly Item[] }[];
  /** What's told when there are none at all. */
  empty: string;
  /** An item's content, in a link to its page. */
  item: Snippet<[Item]>;
  hrefOf: (item: Item) => string;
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
  children,
}: PlanningOverviewProps = $props();

const shown = $derived(sections.filter(({ items }) => items.length > 0));
</script>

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
  {#each shown as { title: sectionTitle, items } (sectionTitle)}
    <section>
      <h2 class="section-title">{sectionTitle}</h2>
      <ul class="items">
        {#each items as item (item.id)}
          <li>
            <a class="item" href={hrefOf(item)}>{@render itemContent(item)}</a>
          </li>
        {/each}
      </ul>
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
    @apply mb-2 text-xs/6 font-semibold tracking-wider text-slate-400 uppercase;
  }

  .items {
    @apply flex flex-col gap-1.5;
  }

  .item {
    @apply flex items-center gap-4 rounded-lg border border-slate-600 bg-slate-800 px-4 py-3 transition-colors;
    @apply hover:border-slate-400 hover:bg-slate-700;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:outline-blue-500;
  }

  .empty {
    @apply m-auto max-w-sm text-center text-sm text-slate-400;
  }
</style>
