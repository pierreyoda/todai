<script lang="ts">
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";

import Icon from "../atoms/Icon.svelte";
import IconChevronUpDown from "../icons/IconChevronUpDown.svelte";
import DropdownTrigger from "./DropdownTrigger.svelte";
import { sidebarCollapsed } from "./sidebarContext";

/**
 * Shows the value of a menu, whose items change it: looks like a field, for values that a `Select` can't show. The native
 * attributes go to its button.
 *
 * In a `Field`, spread the attributes of the control on it: it's then named by the label, and described by its value.
 */
type DropdownSelectProps = Omit<
  HTMLButtonAttributes,
  | "class"
  | "style"
  | "type"
  | "value"
  | "children"
  | "onclick"
  | "onkeydown"
  | "onpointerdown"
> & {
  /** Only shows the value. */
  disabled?: boolean;
  /** Whether the value is the lack of one, e.g. "Nobody". */
  none?: boolean;
  /** Heights of 28 and 36px. */
  size?: "sm" | "md";
  /** Before the value, e.g. its color or what it's about. */
  leading?: Snippet;
  /**
   * Only shows `leading`: the rest fades out while its width shrinks. By default, as the `Sidebar` that contains it. The
   * value is still its name for screen readers, but it needs a tooltip.
   */
  collapsed?: boolean;
  /** Given by a `Field`, which already tells it with its label. */
  required?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** The value. */
  children: Snippet;
};
const {
  id,
  disabled = false,
  none = false,
  size = "md",
  leading,
  collapsed: ownCollapsed,
  required: _required,
  "aria-describedby": describedBy,
  children: value,
  class: extraClass,
  ...rest
}: DropdownSelectProps = $props();

const valueId = $props.id();
const isInRail = sidebarCollapsed();
const collapsed = $derived(ownCollapsed ?? isInRail());
</script>

<DropdownTrigger>
  {#snippet children(trigger)}
    <button
      {...rest}
      {...trigger}
      type="button"
      id={id ?? trigger.id}
      aria-describedby={[describedBy, id && valueId].filter(Boolean).join(" ") ||
        undefined}
      {disabled}
      class={["select", size, collapsed && "collapsed", extraClass]}
    >
      {#if leading}
        <span class="leading">{@render leading()}</span>
      {/if}
      <span id={valueId} class={["value", none && "none"]}>{@render value()}</span>
      {#if !disabled}
        <span class="icon"><Icon icon={IconChevronUpDown} /></span>
      {/if}
    </button>
  {/snippet}
</DropdownTrigger>

<style lang="postcss">
  @reference "../theme.css";

  /* As `Input` */
  .select {
    @apply flex min-w-0 cursor-pointer items-center gap-2 border border-line bg-fill text-left text-content-strong focus-ring-inset;
    transition:
      border-color var(--transition-duration-fast),
      background-color var(--transition-duration-fast),
      padding var(--transition-duration-slow) var(--ease-emphasized);
    @apply enabled:hover:border-line-strong aria-expanded:border-line-strong disabled:cursor-not-allowed disabled:opacity-50;

    &[aria-invalid="true"] {
      @apply border-danger;
    }

    &.sm {
      @apply h-7 rounded-md px-2 text-body;
    }
    &.md {
      @apply h-9 rounded-lg px-3 text-control;
    }
  }

  .leading {
    @apply inline-flex shrink-0 items-center gap-2 text-content-muted;
  }

  .value {
    @apply min-w-0 flex-1 truncate;

    &.none {
      @apply text-content-muted;
    }
  }

  .icon {
    @apply inline-flex shrink-0 text-content-muted;
  }

  /* In a `Sidebar`, with its width */
  .value,
  .icon {
    transition: var(--side-panel-fade-in);
  }
  .select.collapsed {
    /* What it leads with is on the column of the icons */
    @apply overflow-hidden px-1.75;
    .value,
    .icon {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
    /* Not truncated while collapsing: it slides under the edge */
    .value {
      @apply shrink-0 basis-auto;
    }
  }
</style>
