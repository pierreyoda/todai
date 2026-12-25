<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content } from "../props";

/** The native attributes go to the row itself, except `onclick`, which goes to its main part. */
export type ListItemProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title" | "onclick" | "color" | "children"
> & {
  /** `div` out of a list. */
  as?: "li" | "div";
  /** Before its title, e.g. a checkbox, an icon or a dot. */
  leading?: Content;
  title: Content;
  /** More about it, once its main part is pointed: in place of its whole title if it's cut. */
  tooltip?: string;
  /** Right after its title, e.g. what opens its description: beside its main part, so that it can be pressed too. */
  marks?: Snippet;
  /** Under its title. */
  detail?: Content;
  /** On the same line as its title instead. */
  inline?: boolean;
  /** At its end, e.g. its tags. */
  trailing?: Content;
  /** Shown once it's pointed or has the focus, in place of `trailing`. */
  actions?: Snippet;
  /** Always shows its actions, after `trailing`: e.g. if one is all it has. */
  showActions?: boolean;
  /** Makes it a link, as a whole. */
  href?: string;
  /** For a link: opens in the browser of the system. */
  external?: boolean;
  /** Makes it a button, as a whole. */
  onclick?: (event: MouseEvent) => void;
  /** The `id` of the checkbox or radio button in `leading`: makes it its label, as a whole. */
  for?: string;
  disabled?: boolean;
  selected?: boolean;
  /** Looks pointed, e.g. while what shows the same thing elsewhere is. */
  highlighted?: boolean;
  /** Gives way to the others, until it's pointed: it can still be used. */
  faded?: boolean;
  /** Completed or deleted. */
  struck?: boolean;
  /** Chosen by the user, e.g. a tag's: tints it, with a mark on its edge. */
  color?: string | null;
  /** `card` gives each row its own surface. */
  variant?: "plain" | "card";
  /** Its padding, and the distance between its parts. `xs` is for a few rows in a card, with small texts. */
  size?: "xs" | "sm" | "md" | "lg";
  /** Cuts its texts with an ellipsis, on one line each. */
  truncate?: boolean;
  /** Where its parts are, if it has several lines. */
  align?: "start" | "center";
  /** What it's dragged by, in its padding: shown once it's pointed or has the focus. */
  handle?: Snippet;
  /** Keeps the room of the handle without it, so that rows never shift. */
  handleRoom?: boolean;
  /** While it's dragged. */
  dragged?: boolean;
  /** Bindable: whether the pointer is over it. Only read it. */
  hovered?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the row. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  /**
   * The base of each row. What it opens covers it whole, under its checkbox and its actions: these are beside it rather
   * than in it, as an interactive element can't contain another.
   */
  let {
    as = "li",
    leading,
    title,
    tooltip,
    marks,
    detail,
    inline = false,
    trailing,
    actions,
    showActions = false,
    href,
    external = false,
    onclick,
    for: labelled,
    disabled = false,
    selected = false,
    highlighted = false,
    faded = false,
    struck = false,
    color,
    variant = "plain",
    size = "md",
    truncate = true,
    align = detail && !inline && variant === "plain" ? "start" : "center",
    handle,
    handleRoom = !!handle,
    dragged = false,
    /*
     * Tracked rather than read from `:hover`, which WebKit leaves on the row a drag started from until the next click,
     * as it never gets the mouse's release during a drag.
     */
    hovered = $bindable(false),
    class: extraClass,
    ref = $bindable(),
    onpointerenter,
    onpointerleave,
    ...rest
  }: ListItemProps = $props();

  const id = $props.id();
  const kind = $derived(
    labelled
      ? "label"
      : href && !disabled
        ? "a"
        : onclick && !href
          ? "button"
          : "span",
  );
  const pressable = $derived(kind !== "span" && !disabled);

  const mainAttributes = $derived.by(() => {
    if (kind === "span") return {};
    if (kind === "label") return { for: labelled };
    return {
      onclick,
      "aria-current": selected || undefined,
      "aria-describedby": detail ? `${id}-detail` : undefined,
      ...(kind === "button"
        ? { type: "button" as const, disabled }
        : {
            href,
            target: external ? "_blank" : undefined,
            rel: external ? "noreferrer" : undefined,
          }),
    };
  });

  let titleElement = $state<HTMLElement>();
  /** Its whole title, once pointed, if it's cut. */
  let cutTitle = $state<string>();
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

<svelte:element
  this={as}
  bind:this={ref}
  {...rest}
  class={[
    "item",
    variant,
    `size-${size}`,
    `align-${align}`,
    truncate && "truncated",
    inline && "inline-detail",
    (pressable || actions) && "reactive",
    pressable && "pressable",
    disabled && "disabled",
    selected && "selected",
    highlighted && "highlighted",
    faded && "faded",
    struck && "struck",
    color && "colored",
    handleRoom && "with-handle",
    dragged && "dragged",
    hovered && "hovered",
    extraClass,
  ]}
  style:--item-color={color}
  onpointerenter={(event: PointerEvent & { currentTarget: HTMLElement }) => {
    hovered = true;
    cutTitle =
      typeof title === "string" &&
      titleElement &&
      titleElement.scrollWidth > titleElement.clientWidth
        ? title
        : undefined;
    onpointerenter?.(event);
  }}
  onpointerleave={(event: PointerEvent & { currentTarget: HTMLElement }) => {
    hovered = false;
    onpointerleave?.(event);
  }}
>
  {#if handle}
    <span class="handle">{@render handle()}</span>
  {/if}
  {#if leading}
    <span class="slot leading">{@render content(leading)}</span>
  {/if}
  <div class="texts">
    <div class="line">
      <svelte:element
        this={kind}
        class="main"
        title={tooltip ?? cutTitle}
        {...mainAttributes}
      >
        <span bind:this={titleElement} class="title">
          {@render content(title)}
        </span>
      </svelte:element>
      {#if marks}
        <span class="slot marks">{@render marks()}</span>
      {/if}
    </div>
    {#if detail}
      <!-- A checkbox can have several labels: this one completes its name -->
      <svelte:element
        this={labelled && typeof detail === "string" ? "label" : "div"}
        id={`${id}-detail`}
        class="slot detail"
        for={labelled && typeof detail === "string" ? labelled : undefined}
      >
        {@render content(detail)}
      </svelte:element>
    {/if}
  </div>
  {#if trailing || actions}
    <div class={["end", showActions && "side-by-side"]}>
      {#if trailing}
        <div class="slot trailing">{@render content(trailing)}</div>
      {/if}
      {#if actions}
        <div class="actions">{@render actions()}</div>
      {/if}
    </div>
  {/if}
</svelte:element>

<style lang="postcss">
  @reference "../theme.css";

  .item {
    /* Its layers stay in it: that of its main part, then its other parts */
    @apply relative isolate flex min-w-0 shrink-0 text-content;
    @apply transition-colors duration-fast;
    /* None in a list whose rows are divided */
    border-radius: var(--list-item-radius, var(--radius-lg));
  }

  .size-xs {
    @apply gap-2 px-2;
  }
  .size-sm {
    @apply gap-2 px-2 py-1;
  }
  .size-md {
    @apply gap-3 px-3 py-1.5;
  }
  .size-lg {
    @apply gap-4 px-4 py-3;
  }

  .align-center {
    @apply items-center;
  }
  .align-start {
    @apply items-start;
  }

  .card {
    @apply rounded-lg border border-line bg-fill-subtle;
  }

  .reactive.hovered,
  .highlighted {
    @apply bg-fill;
    &.card {
      @apply border-line-strong;
    }
  }

  .selected,
  .selected.hovered {
    @apply bg-fill-strong;
    &.card {
      @apply border-accent;
    }
  }

  /* The color of a tag never applies to a text */
  .colored {
    background-color: color-mix(in oklab, var(--item-color) 12%, transparent);
    box-shadow: inset 2px 0 0 var(--item-color);
    &.hovered {
      background-color: color-mix(in oklab, var(--item-color) 20%, transparent);
    }
  }

  /* Its texts stay readable */
  .faded:not(.hovered, :focus-within) {
    @apply bg-transparent;
    .main {
      @apply font-normal text-content-muted;
    }
    > .leading {
      @apply opacity-45;
    }
  }

  .disabled {
    @apply opacity-50;
  }
  .dragged {
    @apply opacity-40;
  }

  .with-handle {
    @apply pl-7.5;
  }
  .handle {
    @apply absolute top-1/2 left-1.5 z-raised flex -translate-y-1/2 opacity-0;
    @apply transition-opacity duration-fast;
    .hovered > &,
    &:focus-within,
    &:has(:global([aria-expanded="true"])),
    .dragged > & {
      @apply opacity-100;
    }
  }

  /* As tall as the first line, to be centered on it */
  .leading,
  .trailing,
  .actions,
  .marks {
    @apply flex min-h-6 items-center;
  }

  .leading {
    @apply shrink-0 text-content-muted;
  }

  .texts {
    @apply flex min-w-0 flex-1 flex-col;
  }
  .line {
    @apply flex min-w-0 items-center gap-1.5;
  }

  .main {
    @apply min-w-0 text-left text-control text-content-strong;
    .card & {
      @apply font-medium;
    }
    .size-xs & {
      @apply text-small/6;
    }
    .struck & {
      @apply text-content-muted line-through;
    }
    &:is(a, button, label) {
      @apply cursor-pointer;
    }
    /* Several are picked with Shift */
    &:is(label) {
      @apply select-none;
    }
    .disabled &:is(button, label) {
      @apply cursor-not-allowed;
    }
    &:focus {
      @apply outline-none;
    }
    /* What it opens covers the whole row, its border too */
    .pressable &::after {
      @apply absolute inset-0 content-[""];
      border-radius: inherit;
    }
    .card &::after {
      @apply -inset-px;
    }
  }
  .item:has(> .texts > .line > .main:focus-visible) {
    outline: 2px solid var(--color-focus);
    outline-offset: -2px;
  }

  .title {
    @apply block wrap-anywhere;
    .truncated & {
      @apply truncate;
    }
  }

  .marks {
    @apply shrink-0 gap-1;
  }

  .detail {
    @apply block min-w-0 text-small text-content-muted wrap-anywhere;
    .truncated & {
      @apply truncate;
    }
  }

  .inline-detail > .texts {
    @apply flex-row items-baseline gap-2.5;
    > .line {
      @apply max-w-3/5 shrink-0;
    }
    > .detail {
      @apply flex-1;
    }
  }

  /* Above the main part, which gets the presses on what can't be pressed in them */
  .pressable .slot {
    @apply pointer-events-none relative z-1;
    :global(:is(a, button, input, select, textarea, [tabindex], [role="button"])) {
      @apply pointer-events-auto;
    }
  }

  /* As wide as the widest of the two, so that the title never runs under the actions */
  .end {
    @apply grid shrink-0 items-center justify-items-end;
    > * {
      @apply col-start-1 row-start-1;
    }
  }
  .trailing {
    @apply gap-2 text-small text-content-muted;
    @apply transition-opacity duration-fast;
  }
  .actions {
    @apply relative z-1 gap-1 opacity-0;
    @apply transition-opacity duration-fast;
  }
  .side-by-side {
    @apply flex gap-2;
    > .actions {
      @apply opacity-100;
    }
  }

  /* While the menu of an action is open too: the focus is in it */
  .item:is(.hovered, :has(:global(:focus-visible)), :has(> .end > .actions :global([aria-expanded="true"]))) {
    > .end > .actions {
      @apply opacity-100;
    }
    > .end:not(.side-by-side) > .trailing:not(:only-child, :has(:global(:focus-visible))) {
      @apply opacity-0;
    }
  }
</style>
