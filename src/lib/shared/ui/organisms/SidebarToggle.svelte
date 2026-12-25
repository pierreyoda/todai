<script lang="ts">
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import { tooltip } from "../behaviors/tooltip";
import { sidebarCollapsed } from "../molecules/sidebarContext";

/** Opens and closes the side panel. The application holds the state, and listens to the shortcut. */
type SidebarToggleProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "children" | "onclick" | "onToggle"
> & {
  /** By default, as the `Sidebar` that contains it. */
  collapsed?: boolean;
  onToggle: () => void;
  /** Only shown: in the words of the system, and in those of `aria-keyshortcuts`. */
  shortcut?: { label: string; ariaKeyShortcuts: string };
  /** What it does, in each state: shown, and in full for screen readers. */
  labels?: Record<"collapse" | "expand", { short: string; full: string }>;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  collapsed: ownCollapsed,
  onToggle,
  shortcut,
  labels = {
    collapse: { short: "Collapse", full: "Collapse the side panel" },
    expand: { short: "Expand", full: "Expand the side panel" },
  },
  class: extraClass,
  ...rest
}: SidebarToggleProps = $props();

const isInRail = sidebarCollapsed();
const collapsed = $derived(ownCollapsed ?? isInRail());
</script>

<div class={["place", extraClass]}>
  <button
    type="button"
    aria-keyshortcuts={shortcut?.ariaKeyShortcuts}
    {...rest}
    class={["sidebar-toggle", collapsed && "collapsed"]}
    onclick={onToggle}
    {@attach tooltip(collapsed ? labels.expand.short : null, {
      hint: shortcut?.label,
      // Past the side panel's edge
      offset: 20,
    })}
  >
    <!-- A panel next to a page: its edge follows the side panel's, and its arrow points the way it'll go -->
    <svg
      class="icon"
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="1.5"
      aria-hidden="true"
    >
      <rect x="3" y="4.5" width="18" height="15" rx="2.25" />
      <path class="edge" d="M9 4.5v15" />
      <path
        class="arrow"
        stroke-linecap="round"
        stroke-linejoin="round"
        d="M15.75 9.75 13.5 12l2.25 2.25"
      />
    </svg>
    <span class="sr-only">{labels[collapsed ? "expand" : "collapse"].full}</span>
    <span class="label" aria-hidden="true">{labels.collapse.short}</span>
    {#if shortcut}
      <!-- `aria-keyshortcuts` already tells it -->
      <kbd class="hint" aria-hidden="true">{shortcut.label}</kbd>
    {/if}
  </button>
</div>

<style lang="postcss">
  @reference "../theme.css";

  /* Always in reach: when the whole panel scrolls, the rest passes under it, as well as under the panel's padding */
  .place {
    @apply sticky -bottom-3 z-raised -mx-3 -mb-3 bg-(--side-panel-bg,transparent) px-3 pb-3;
    /* What passes under it fades rather than being cut */
    &::before {
      @apply pointer-events-none absolute inset-x-0 bottom-full h-3 bg-linear-to-t from-(--side-panel-bg,transparent) to-transparent content-[""];
    }
  }

  .sidebar-toggle {
    /* Layout: its icon lines up with those of the items */
    @apply relative flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-(--side-panel-row-padding,--spacing(1.5));
    /* Quieter than the items */
    @apply text-control font-medium text-content-muted focus-ring-inset;
    @apply transition-colors duration-fast hover:bg-fill hover:text-content;
  }

  .icon {
    @apply size-4 shrink-0;
  }

  .edge,
  .arrow {
    @apply origin-center transform-fill transition-[translate,rotate] duration-slow ease-emphasized;
  }

  .collapsed {
    .edge {
      @apply -translate-x-0.5;
    }
    .arrow {
      @apply -translate-x-px rotate-180;
    }
  }

  .label {
    @apply min-w-0 flex-1 truncate text-left;
    /* Not truncated while collapsing: it slides under the panel's edge */
    .collapsed & {
      @apply shrink-0 basis-auto;
    }
  }

  .hint {
    @apply shrink-0 font-sans text-small;
  }

  /* With the side panel's width: see `Sidebar` */
  .label,
  .hint {
    transition: var(--side-panel-fade-in);
    .collapsed & {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
  }
</style>
