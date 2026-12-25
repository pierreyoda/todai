<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLButtonAttributes } from "svelte/elements";
import type { IconComponent } from "../props";

/** The native attributes go to its link or button. */
export type NavItemProps = Omit<
  HTMLButtonAttributes,
  "class" | "style" | "children" | "aria-label" | "color"
> & {
  label: string;
  icon?: IconComponent;
  /** Chosen by the user, e.g. a tag's: a dot in place of the icon. */
  color?: string | null;
  /** In place of the icon, as large or slightly larger, e.g. an `Avatar`. */
  leading?: Snippet;
  /** Makes it a link. Without it nor `onclick`, it only tells something. */
  href?: string;
  /** Whether it leads to the current page. */
  current?: boolean;
  /** For what it turns on or off, e.g. a filter. */
  selected?: boolean;
  /** Short trailing text, e.g. a date. */
  hint?: string;
  /** Trailing number. */
  count?: number;
  /** This number in words, for screen readers: e.g. "3 tickets". */
  countLabel?: string;
  /** Shown as a dot after the label, e.g. "Today has a note": the text is for screen readers only. */
  indicator?: string;
  /** The dot's color: `warning` when something needs the user, e.g. a connection. */
  indicatorTone?: "accent" | "warning";
  tone?: "neutral" | "danger";
  /** Under the item above it: slimmer, to sit in its `items`. */
  nested?: boolean;
  /** Its sub-pages: `nested` ones, under it. */
  items?: Snippet;
  /** A button over the end of the row, at its hover or focus: e.g. the one of its menu. Not while collapsed. */
  action?: Snippet;
  /** In place of its label, e.g. an `EditableText` to rename it: it can't be pressed then. */
  field?: Snippet;
  /** Only its icon, with its label as a tooltip. By default, as the `Sidebar` that contains it. */
  collapsed?: boolean;
  /** `div` if it isn't directly in a list. */
  as?: "li" | "div";
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: its link or button. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import Count from "../atoms/Count.svelte";
  import Icon from "../atoms/Icon.svelte";
  import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
  import { tooltip } from "../behaviors/tooltip";
  import { sidebarCollapsed } from "./sidebarContext";

  /** A row of the side panel, which leads to a page (`href`) or does something (`onclick`). */
  let {
    type = "button",
    label,
    icon,
    color,
    leading,
    href,
    current = false,
    selected,
    hint,
    count,
    countLabel,
    indicator,
    indicatorTone = "accent",
    tone = "neutral",
    nested = false,
    items,
    action,
    field,
    collapsed: ownCollapsed,
    as = "li",
    disabled = false,
    onclick,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: NavItemProps = $props();

  const isInRail = sidebarCollapsed();
  const collapsed = $derived(ownCollapsed ?? isInRail());

  const element = $derived.by(() => {
    if (field) return "div";
    if (href && !disabled) return "a";
    return onclick ? "button" : "div";
  });

  /** Its whole label, only if it's cut. */
  let cutLabel = $state<string>();
  let labelElement = $state<HTMLElement>();
  const onpointerenter = () => {
    const isCut =
      !!labelElement && labelElement.scrollWidth > labelElement.clientWidth;
    cutLabel = isCut ? label : undefined;
  };
</script>

<svelte:element
  this={as}
  class={["nav-item", collapsed && "collapsed", nested && "nested", extraClass]}
  style:--item-color={color}
>
  <div class={["row", action && !field && "with-action"]}>
    <!-- svelte-ignore a11y_no_static_element_interactions: only to know if its label is cut -->
    <svelte:element
      this={element}
      bind:this={ref}
      {...field ? {} : rest}
      href={element === "a" ? href : undefined}
      type={element === "button" ? type : undefined}
      disabled={element === "button" ? disabled : undefined}
      aria-current={current ? "page" : undefined}
      aria-pressed={element === "button" ? selected : undefined}
      onclick={field ? undefined : onclick}
      {onpointerenter}
      class={[
        "item",
        element !== "div" && "pressable",
        (current || selected) && "on",
        color && "colored",
        field && "editing",
        tone,
      ]}
      {@attach tooltip(collapsed ? label : null, {
        hint: hint ?? count?.toString(),
        // Past the side panel's edge
        offset: 20,
      })}
    >
      <span class="mark">
        {#if leading}
          {@render leading()}
        {:else if color}
          <span class="dot"></span>
        {:else if icon}
          <Icon {icon} />
        {/if}
        <!-- Where the indicator goes once the label is hidden -->
        {#if indicator}
          <span class={["badge", indicatorTone]} aria-hidden="true"></span>
        {/if}
      </span>
      {#if field}
        <div class="field">{@render field()}</div>
      {:else}
        <span bind:this={labelElement} class="label" title={cutLabel}>{label}</span>
        {#if hint}
          <span class="hint">{hint}</span>
        {/if}
        {#if count !== undefined}
          <span class="count" title={countLabel}>
            <Count
              value={count}
              label={countLabel}
              level={selected ? "strong" : "muted"}
              class="min-w-5"
            />
          </span>
        {/if}
        {#if indicator}
          <span class={["indicator", indicatorTone]} title={indicator}></span>
          <VisuallyHidden>({indicator})</VisuallyHidden>
        {/if}
      {/if}
    </svelte:element>
    {#if action && !field}
      <div class="action">{@render action()}</div>
    {/if}
  </div>
  {#if items}
    <ul class="items" role="list" aria-label={label}>{@render items()}</ul>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .nav-item {
    @apply min-w-0;
  }

  .row {
    @apply relative;
  }

  .item {
    /* Layout: icons, dots and labels line up from a row to the next. Positioned, to hold its text for screen readers */
    @apply relative flex w-full items-center gap-3 rounded-lg px-2.5 py-(--side-panel-row-padding,--spacing(1.5)) text-left;
    @apply text-control font-medium text-content;
    @apply transition-colors duration-fast;
    .nested & {
      @apply py-1;
    }
  }

  /* Inset: the side panel clips what overflows it */
  .pressable {
    @apply cursor-pointer focus-ring-inset;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
    &:not(:disabled):hover {
      @apply bg-fill text-content-strong;
    }
  }

  .mark {
    @apply relative flex size-4 shrink-0 items-center justify-center text-content-muted transition-colors duration-fast;
    .pressable:not(:disabled):hover & {
      @apply text-content;
    }
  }

  /* The current page, or a selected filter: lifted, with its icon in the accent color */
  .on {
    &,
    &.pressable:not(:disabled):hover {
      @apply bg-fill-strong text-content-strong;
      box-shadow: inset 0 1px var(--color-line-subtle);
    }
    .mark,
    &.pressable:not(:disabled):hover .mark {
      @apply text-accent;
    }
  }

  .danger {
    &,
    .mark {
      @apply text-danger;
    }
  }

  .dot {
    @apply size-2.5 rounded-full bg-(--item-color) transition-shadow duration-fast;
    /* Some colors of the user are almost those of the panel */
    box-shadow: 0 0 0 1px var(--color-line-strong);
  }

  .colored:not(.on) {
    @apply font-normal;
  }
  /* Tinted with its color, with a thin accent on the leading edge, like the tickets it highlights */
  .colored.on {
    &,
    &.pressable:not(:disabled):hover {
      background-color: color-mix(in oklab, var(--item-color) 15%, transparent);
      box-shadow: inset 2px 0 0 var(--item-color);
    }
    &.pressable:not(:disabled):hover {
      background-color: color-mix(in oklab, var(--item-color) 22%, transparent);
    }
    .dot {
      box-shadow: 0 0 0 3px
        color-mix(in oklab, var(--item-color) 25%, transparent);
    }
  }

  .label {
    @apply min-w-0 flex-1 truncate;
    /* Not truncated while collapsing: it slides under the panel's edge */
    .collapsed & {
      @apply shrink-0 basis-auto;
    }
  }

  .field {
    @apply min-w-0 flex-1;
  }
  .editing {
    @apply bg-fill;
  }

  .hint {
    @apply shrink-0 text-small font-medium text-content-muted tabular-nums;
  }

  .count {
    @apply inline-flex shrink-0;
  }

  .indicator,
  .badge {
    @apply size-1.5 shrink-0 rounded-full bg-accent;
    &.warning {
      @apply bg-warning;
    }
  }

  /* Where the hint would be */
  .indicator {
    @apply mr-1;
  }

  /* With the side panel's width: see `Sidebar` */
  .label,
  .hint,
  .count,
  .indicator,
  .field {
    transition: var(--side-panel-fade-in);
    .collapsed & {
      @apply opacity-0;
      transition: var(--side-panel-fade-out);
    }
  }

  /* On the icon's corner, cut out of the panel: pops in once the label is gone, and out before it's back */
  .badge {
    @apply absolute -top-0.5 -right-0.5 scale-0 opacity-0;
    box-shadow: 0 0 0 2px var(--side-panel-bg, var(--color-surface-panel));
    transition:
      opacity 100ms ease-in,
      scale 100ms ease-in;
    .collapsed & {
      @apply scale-100 opacity-100 delay-150 duration-normal ease-out;
    }
  }

  /* Over the count, which gives way to it: only revealed with the row hovered or focused, or its menu open */
  .action {
    @apply absolute top-1/2 right-1.5 flex -translate-y-1/2 opacity-0 transition-opacity duration-fast;
    .collapsed & {
      @apply invisible;
    }
  }
  .with-action:is(
      :hover,
      :has(:global(:focus-visible)),
      :has(:global([aria-expanded="true"]))
    ) {
    .action {
      @apply opacity-100;
    }
    .count,
    .hint,
    .indicator {
      @apply opacity-0;
    }
  }

  /* Sub-pages, hanging from their page's icon: their icons line up with its label */
  .items {
    @apply mt-0.5 ml-4.25 flex flex-col gap-0.5 border-l border-line pl-2.25;
    @apply transition-[margin,padding,border-color] duration-slow ease-emphasized;

    /* In the rail, under their page's icon: their border then makes up for the margin */
    .collapsed > & {
      @apply -ml-px border-transparent pl-0;
    }
  }
</style>
