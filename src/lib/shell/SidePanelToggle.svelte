<script lang="ts">
import { tooltip } from "#shared/ui/behaviors/tooltip.ts";
import { sidePanel, TOGGLE_SHORTCUT } from "./sidePanelState.svelte";

const collapsed = $derived(sidePanel.collapsed);
</script>

<button
  type="button"
  class={["panel-toggle", collapsed && "collapsed"]}
  aria-label={collapsed ? "Expand the side panel" : "Collapse the side panel"}
  aria-keyshortcuts={TOGGLE_SHORTCUT.ariaKeyShortcuts}
  onclick={() => sidePanel.toggle()}
  {@attach tooltip(collapsed ? "Expand" : null, {
    hint: TOGGLE_SHORTCUT.label,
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
  <span class="label">Collapse</span>
  <kbd class="hint">{TOGGLE_SHORTCUT.label}</kbd>
</button>

<style lang="postcss">
  @reference "tailwindcss";

  .panel-toggle {
    /* Layout: its icon lines up with the links' */
    @apply flex w-full cursor-pointer items-center gap-3 rounded-lg px-2.5 py-1.5;
    /* Typography: quieter than the links */
    @apply text-sm/6 font-medium text-slate-500;
    /* States */
    @apply transition-colors hover:bg-white/5 hover:text-slate-200;
    @apply focus:not-focus-visible:outline-hidden focus-visible:outline-2 focus-visible:-outline-offset-2 focus-visible:outline-blue-500;
  }

  .icon {
    @apply size-4 shrink-0;
  }

  .edge,
  .arrow {
    @apply origin-center transform-fill;
    transition:
      translate 300ms var(--side-panel-ease),
      rotate 300ms var(--side-panel-ease);
    @apply motion-reduce:transition-none;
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
    /* Not truncated while collapsing (see `--side-panel-fade-out`) */
    .collapsed & {
      @apply shrink-0 basis-auto;
    }
  }

  .hint {
    @apply shrink-0 font-sans text-xs text-slate-600;
  }

  /* See `--side-panel-fade-in` */
  .label,
  .hint {
    transition: var(--side-panel-fade-in);
    .collapsed & {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
  }
</style>
