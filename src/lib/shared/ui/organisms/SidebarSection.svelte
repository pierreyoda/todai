<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Heading from "../atoms/Heading.svelte";
import Skeleton from "../atoms/Skeleton.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
import Collapse from "../molecules/Collapse.svelte";
import { sidebarCollapsed } from "../molecules/sidebarContext";

/** A group of `NavItem` in a `Sidebar`. In the rail, its title gives way to a short rule. */
type SidebarSectionProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title"
> & {
  /** Its `NavItem`: in a list, unless `list` is false. */
  children?: Snippet;
  as?: "section" | "nav" | "footer";
  title?: string;
  /** For screen readers, without a title. */
  label?: string;
  /** Whether its title opens and closes it. */
  collapsible?: boolean;
  /** Bindable: if it's collapsible, whether it's open. */
  open?: boolean;
  /** At the end of its title, e.g. a button that creates an item. Not in the rail. */
  action?: Snippet;
  /** A line separates it from what's above. */
  divided?: boolean;
  /** Whether its children are all the items of a list. */
  list?: boolean;
  /** What it's loading, for screen readers, e.g. "Loading the tags…": rows without content are shown meanwhile. */
  loading?: string;
  /** Under its items: what the rail has no room for, e.g. what to do without any item. It keeps its width while it hides. */
  expandedOnly?: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  children,
  as = "section",
  title,
  label,
  collapsible = false,
  open = $bindable(true),
  action,
  divided = false,
  list = true,
  loading,
  expandedOnly,
  class: extraClass,
  ...rest
}: SidebarSectionProps = $props();

const isInRail = sidebarCollapsed();
const collapsed = $derived(isInRail());
const id = $props.id();

/** In percents: about as wide as names. */
const SKELETONS = [70, 45, 60];
</script>

{#snippet actions()}
  {#if action}
    <div class="fading">{@render action()}</div>
  {/if}
{/snippet}

{#snippet content()}
  {#if loading}
    <VisuallyHidden role="status">{loading}</VisuallyHidden>
    <div class="items" aria-hidden="true">
      {#each SKELETONS as width (width)}
        <div class="skeleton">
          <Skeleton shape="dot" class="mx-0.75" />
          <Skeleton {width} />
        </div>
      {/each}
    </div>
  {:else if children}
    {#if list}
      <ul class="items" role="list">{@render children()}</ul>
    {:else}
      {@render children()}
    {/if}
  {/if}
  {#if expandedOnly && !loading}
    <div class="fading as-expanded" inert={collapsed}>
      {@render expandedOnly()}
    </div>
  {/if}
{/snippet}

<svelte:element
  this={as}
  aria-label={title ?? label}
  {...rest}
  class={[
    "sidebar-section",
    collapsed && "collapsed",
    divided && "divided",
    title && (collapsible ? "with-toggle" : "with-title"),
    extraClass,
  ]}
>
  {#if title && collapsible}
    <Collapse bind:open level={2} size="caption" heading={title} {actions}>
      <div class="collapsible">{@render content()}</div>
    </Collapse>
  {:else}
    {#if title}
      <div class="title fading">
        <Heading level={2} size="caption" id="{id}-title" class="flex-1">
          {title}
        </Heading>
        {@render action?.()}
      </div>
    {/if}
    {@render content()}
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .sidebar-section {
    @apply relative flex min-w-0 flex-col gap-1;
  }

  .divided {
    @apply border-t border-line-subtle pt-3 transition-[border-color] duration-slow;
  }

  .items {
    @apply flex flex-col gap-0.5;
  }

  .title {
    @apply flex h-6 items-center px-2.5;
  }

  .collapsible {
    @apply pt-1;
  }

  /* Its chevron and its title line up with the icons and the labels of the items */
  .with-toggle :global(.toggle) {
    @apply gap-3 px-2.5;
    :global(.chevron) {
      @apply w-4 justify-center;
    }
  }
  .with-toggle :global(.disclosure > .header) {
    @apply h-9 pr-1.5;
  }

  /* With the side panel's width: see `Sidebar` */
  .fading,
  .with-toggle :global(.disclosure > .header) {
    transition: var(--side-panel-fade-in);
  }
  .collapsed .fading,
  .collapsed.with-toggle :global(.disclosure > .header) {
    @apply invisible opacity-0;
    transition: var(--side-panel-fade-out);
  }

  /* So that collapsing the panel doesn't wrap its text: it's clipped and hidden instead */
  .as-expanded {
    @apply w-[calc(--spacing(58)-1px)];
  }

  /* In the rail, the titles give way to a short rule, centered between the items and what's above */
  .with-title,
  .with-toggle {
    &::before {
      content: "";
      @apply pointer-events-none absolute left-2 h-px w-5 bg-line opacity-0;
      transition: var(--side-panel-fade-out);
    }
    &.collapsed::before {
      @apply opacity-100;
      transition: var(--side-panel-fade-in);
    }
  }
  .with-toggle::before {
    @apply top-4.5;
  }
  .with-title::before {
    @apply top-3;
  }
  /* The rule replaces the line too: centered on both */
  .with-title.divided {
    &::before {
      @apply top-[calc((--spacing(3)+--spacing(6)-1px)/2)];
    }
    &.collapsed {
      @apply border-transparent;
    }
  }

  /* As high as an item, with its dot where theirs is */
  .skeleton {
    @apply flex items-center gap-3 px-2.5;
    height: calc(--spacing(6) + 2 * var(--side-panel-row-padding, --spacing(1.5)));
  }
</style>
