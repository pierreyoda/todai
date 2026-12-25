<script lang="ts" generics="Item extends { id: string }">
import type { Snippet } from "svelte";
import { type NotionColor, notionHue } from "#core/integrations";
import Button from "#shared/ui/atoms/Button.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import IconPlus from "#shared/ui/icons/IconPlus.svelte";
import Collapse from "#shared/ui/molecules/Collapse.svelte";
import EmptyState from "#shared/ui/organisms/EmptyState.svelte";
import List from "#shared/ui/organisms/List.svelte";
import type { IconComponent } from "#shared/ui/props.ts";
import Page from "#shared/ui/wrappers/Page.svelte";
import PageHeader from "#shared/ui/wrappers/PageHeader.svelte";
import Section from "#shared/ui/wrappers/Section.svelte";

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
    /** Whether it's shown even without items: for its `footer`. */
    isKept?: boolean;
  }[];
  /** What's told when there are none at all. */
  empty: { title: string; hint: string; icon: IconComponent };
  /** An item's row: a `ListItem`. */
  item: Snippet<[Item]>;
  /** Above the items of the section `key`, if it's one that opens. */
  toolbar?: Snippet<[key: string | undefined]>;
  /** Below them. */
  footer?: Snippet<[key: string | undefined]>;
  /** Above the sections. */
  children?: Snippet;
};
const {
  title,
  subtitle,
  createLabel,
  onCreate,
  actions: otherActions,
  sections,
  empty,
  item,
  toolbar,
  footer,
  children,
}: PlanningOverviewProps = $props();

const shown = $derived(
  sections.filter(({ items, isKept }) => items.length > 0 || isKept),
);
</script>

{#snippet list(items: readonly Item[])}
  <!-- What its rows show depends on its width -->
  <List {items} {item} gap="sm" class="@container" />
{/snippet}

<Page padding="xl" gap="xl">
  <PageHeader {title} {subtitle}>
    {#snippet actions()}
      {@render otherActions?.()}
      <Button icon={IconPlus} onclick={onCreate}>{createLabel}</Button>
    {/snippet}
  </PageHeader>
  {@render children?.()}
  {#each shown as { key, title: sectionTitle, items, color, isClosed, total } (key ?? sectionTitle)}
    {#if isClosed}
      <Collapse
        level={2}
        size="caption"
        heading={sectionTitle}
        summary={total === undefined
          ? `${items.length}`
          : `${items.length} of ${total}`}
        class="-ml-2"
      >
        <!-- Room for the outlines, which would be cut -->
        <div class="mt-2 mr-1 mb-1 ml-2">
          {@render toolbar?.(key)}
          {#if items.length > 0}
            {@render list(items)}
          {/if}
          {@render footer?.(key)}
        </div>
      </Collapse>
    {:else}
      <Section
        title={sectionTitle}
        size="caption"
        count={items.length}
        leading={color ? dot : undefined}
      >
        {@render list(items)}
      </Section>
      {#snippet dot()}
        {#if color}<Dot hue={notionHue(color)} />{/if}
      {/snippet}
    {/if}
  {:else}
    <EmptyState {...empty} tone="neutral" />
  {/each}
</Page>
