<script lang="ts">
import type { Snippet } from "svelte";
import { tooltip } from "#shared/ui/tooltip.ts";
import { resolve } from "$app/paths";
import { page } from "$app/state";

import type { RouteId } from "$app/types";
import { sidePanel } from "./sidePanelState.svelte";

/** A page that doesn't need parameters, so it can be linked to as is. */
type StaticRouteId = Exclude<RouteId, `${string}[${string}`>;

type SidePanelLinkProps = {
  label: string;
  /** Leading icon, colored by the link. */
  icon: Snippet;
  routeId: StaticRouteId;
  /** Short trailing text, e.g. a date. */
  hint?: string;
  /** A sub-page of the link above it: slimmer, to sit in its indented list. */
  nested?: boolean;
  /** Shown as a dot after the label, e.g. "Today has a note": the text is for screen readers only. */
  indicator?: string;
  /** The dot's color: `warning` when something needs the user, e.g. a connection. */
  indicatorTone?: "accent" | "warning";
  /** Whether it's also current on its sub-pages, e.g. the calendar's on a day's note opened from it. */
  currentOnSubPages?: boolean;
};
const {
  label,
  icon,
  routeId,
  hint,
  nested = false,
  indicator,
  indicatorTone = "accent",
  currentOnSubPages = false,
}: SidePanelLinkProps = $props();

/** Without the groups organizing the routes (e.g. `(workspace)`), as their URLs are. */
const withoutGroups = (id: string) => id.replace(/\/\([^/]+\)/g, "") || "/";

const current = $derived.by(() => {
  const id = withoutGroups(page.route.id ?? "/");
  const linked = withoutGroups(routeId);
  return id === linked || (currentOnSubPages && id.startsWith(`${linked}/`));
});

// Only its icon then: its label, still naming it, shows as a tooltip
const collapsed = $derived(sidePanel.collapsed);
</script>

<a
  href={resolve(routeId)}
  class={["link", nested && "nested", collapsed && "collapsed"]}
  aria-current={current ? "page" : undefined}
  {@attach tooltip(collapsed ? label : null, {
    hint,
    // Past the side panel's edge
    offset: 20,
  })}
>
  <span class="icon">
    {@render icon()}
    <!-- Where the indicator goes once the label is hidden -->
    {#if indicator}
      <span class={["badge", indicatorTone]} aria-hidden="true"></span>
    {/if}
  </span>
  <span class="label">{label}</span>
  {#if hint}
    <span class="hint">{hint}</span>
  {/if}
  {#if indicator}
    <span class={["indicator", indicatorTone]} title={indicator}></span>
    <span class="sr-only">({indicator})</span>
  {/if}
</a>

<style lang="postcss">
  @reference "tailwindcss";

  .link {
    /* Layout: icons and labels line up with the tags below. Positioned, to hold its text for screen readers. */
    @apply relative flex items-center gap-3 rounded-lg px-2.5 py-1.5;
    /* Typography */
    @apply text-sm/6 font-medium text-slate-300;
    /* States */
    @apply transition-colors hover:bg-white/5 hover:text-white;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;

    &:hover .icon {
      @apply text-slate-300;
    }

    /* Current page: lifted, with its icon in the accent color */
    &[aria-current="page"] {
      @apply bg-white/10 text-white shadow-[inset_0_1px_--theme(--color-white/5%)];
      .icon {
        @apply text-pink-400;
      }
    }

    &.nested {
      @apply py-1;
    }
  }

  .icon {
    @apply relative flex shrink-0 text-slate-400 transition-colors;
  }

  .label {
    @apply min-w-0 flex-1 truncate;
    /* Not truncated while collapsing (see `--side-panel-fade-out`) */
    .collapsed & {
      @apply shrink-0 basis-auto;
    }
  }

  .hint {
    @apply shrink-0 text-xs font-medium text-slate-500 tabular-nums;
  }

  /* In the accent color */
  .indicator,
  .badge {
    @apply size-1.5 shrink-0 rounded-full bg-pink-400;

    &.warning {
      @apply bg-amber-400;
    }
  }

  /* Where the hint would be */
  .indicator {
    @apply mr-1;
  }

  /* See `--side-panel-fade-in` */
  .label,
  .hint,
  .indicator {
    transition: var(--side-panel-fade-in);
    .collapsed & {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
  }

  /* On the icon's corner, cut out of the panel: pops in once the label is gone, and out before it's back */
  .badge {
    @apply absolute -top-0.5 -right-0.5 ring-2 ring-(--side-panel-bg);
    @apply scale-0 opacity-0 transition-[opacity,scale] duration-100 ease-in motion-reduce:transition-none;
    .collapsed & {
      @apply scale-100 opacity-100 delay-150 duration-200 ease-out;
    }
  }
</style>
