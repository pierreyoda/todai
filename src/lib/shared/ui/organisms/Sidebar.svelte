<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { provideSidebarCollapsed } from "../molecules/sidebarContext";

/**
 * The side panel. Collapsed, it's a rail of icons that still leads to every page: what it contains follows it on its
 * own (`NavItem`, `SidebarSection`, `SidebarToggle`). Whether it's collapsed is up to the application.
 */
type SidebarProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  collapsed?: boolean;
  /** At the top, e.g. the current workspace. */
  header?: Snippet;
  /** Some `SidebarSection`: those of the pages, always in reach. */
  children?: Snippet;
  /** The sections that take the height left: the only part to scroll. */
  scrollable?: Snippet;
  /** At the bottom: e.g. the section of the settings, and the `SidebarToggle`. */
  footer?: Snippet;
  /** For screen readers. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  collapsed = false,
  header,
  children,
  scrollable,
  footer,
  label = "Side panel",
  class: extraClass,
  ...rest
}: SidebarProps = $props();

provideSidebarCollapsed(() => collapsed);
</script>

<!-- The attribute is for what depends on it elsewhere in the window, e.g. the notifications -->
<aside
  aria-label={label}
  {...rest}
  class={["side-panel", collapsed && "collapsed", extraClass]}
  data-sidebar={collapsed ? "collapsed" : "expanded"}
>
  {@render header?.()}
  {@render children?.()}
  <div class="scrollable">{@render scrollable?.()}</div>
  {@render footer?.()}
</aside>

<style lang="postcss">
  @reference "../theme.css";

  .side-panel {
    /* Layout: never shrinks for the page's content, next to it */
    @apply flex h-full w-64 shrink-0 flex-col gap-4 p-3;
    /* Surface: a shade darker than the page, which reads as the app's frame. Exposed for the elements cut out of it. */
    --side-panel-bg: var(--color-surface-panel);
    @apply border-r border-line-subtle bg-(--side-panel-bg);

    /*
     * Collapsing, its width eases out with a long tail, which reads as it settling. What it holds clips to that width
     * (menus and tooltips are shown on top of it), and lines up with the icons' column.
     */
    --side-panel-ease: var(--ease-emphasized);
    @apply transition-[width] duration-slow ease-(--side-panel-ease);
    /*
     * How the labels (and what goes with them) fade, exposed for the elements of the panel: out as fast as the width
     * first shrinks, back in once it has made room. With `visibility` for controls, so that hidden ones can't be
     * focused: `opacity: 0` and `visibility: hidden` while collapsed, with `--side-panel-fade-out` as the transition.
     * Collapsing, labels keep their width rather than being truncated: they slide under the panel's edge.
     */
    --side-panel-fade-out: opacity 100ms ease-out, visibility 100ms;
    --side-panel-fade-in: opacity 200ms ease-out 100ms, visibility 200ms 100ms;

    /* In a window too short for the pages and the settings, all of it scrolls rather than being squashed */
    @apply overflow-x-hidden overflow-y-auto [scrollbar-width:none];
    > :global(*) {
      @apply shrink-0;
    }
    /* Before that, its rows get closer. Exposed for them */
    --side-panel-row-padding: --spacing(1.5);
    @media (height < 56rem) {
      @apply gap-3;
      --side-panel-row-padding: --spacing(1);
    }

    /* A rail as wide as the icons, with the panel's padding on each side */
    &.collapsed {
      @apply w-[calc(--spacing(15)+1px)];
    }
  }

  .scrollable {
    /* Bleeds into the panel's padding, so that the scrollbar sits against its edge */
    @apply -mx-3 flex min-h-0 flex-1 flex-col gap-4 overflow-x-hidden overflow-y-auto px-3;
    > :global(*) {
      @apply shrink-0;
    }
    /* Never without any room: that of a title and its first item */
    &:not(:empty) {
      @apply min-h-20;
    }

    /* Too narrow in the rail for a scrollbar taking room */
    .collapsed & {
      @apply [scrollbar-width:none];
    }
  }
</style>
