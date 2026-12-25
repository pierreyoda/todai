<script lang="ts">
import type { Snippet } from "svelte";
import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
import { sidePanel } from "./sidePanelState.svelte";

/** A row of the side panel, which leads to a page (`href`) or does something (`onclick`). */
type SidePanelRowProps = {
  label: string;
  /** Leading icon, colored by the row. */
  icon: Snippet;
  href?: string;
  onclick?: () => void;
  /** Whether it leads to the current page. */
  current?: boolean;
  /** Short trailing text, e.g. a date. */
  hint?: string;
  /** Under the row above it: slimmer, to sit in its indented list. */
  nested?: boolean;
  /** Shown as a dot after the label, e.g. "Today has a note": the text is for screen readers only. */
  indicator?: string;
  /** The dot's color: `warning` when something needs the user, e.g. a connection. */
  indicatorTone?: "accent" | "warning";
};
const {
  label,
  icon,
  href,
  onclick,
  current = false,
  hint,
  nested = false,
  indicator,
  indicatorTone = "accent",
}: SidePanelRowProps = $props();

// Only its icon then: its label, still naming it, shows as a tooltip
const collapsed = $derived(sidePanel.collapsed);
const classes = $derived([
  "link",
  nested && "nested",
  collapsed && "collapsed",
]);
const hinted = $derived(
  tooltip(collapsed ? label : null, {
    hint,
    // Past the side panel's edge
    offset: 20,
  }),
);
</script>

{#snippet content()}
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
{/snippet}

{#if href}
  <a {href} class={classes} aria-current={current ? "page" : undefined} {@attach hinted}>
    {@render content()}
  </a>
{:else}
  <button type="button" {onclick} class={classes} {@attach hinted}>
    {@render content()}
  </button>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .link {
    /* As a button, as wide as a link */
    @apply w-full cursor-pointer text-left;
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
