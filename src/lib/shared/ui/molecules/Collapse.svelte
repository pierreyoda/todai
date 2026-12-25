<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue } from "svelte/elements";
import type { Content } from "../props";

export type CollapseProps = {
  /** Bindable. */
  open?: boolean;
  onToggle?: (open: boolean) => void;
  /** Names the part: the content of its toggle button. */
  heading: Content;
  /** At the end of the toggle button, e.g. how many it contains. */
  summary?: Content;
  /** Wraps the toggle button in a heading of this level, so the section is listed in the outline. */
  level?: 2 | 3 | 4 | 5 | 6;
  /** That of its heading: `caption` is in small capitals, and `small` is muted, for what matters less. */
  size?: "caption" | "small" | "control";
  /** Next to the toggle button, e.g. another button: they can't be nested. */
  actions?: Snippet;
  /**
   * Only created once the section is first opened (so e.g. its queries only run then), and kept afterwards
   * so that collapsing it again doesn't lose its state.
   */
  children: Snippet;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Icon from "../atoms/Icon.svelte";
  import IconChevronRight from "../icons/IconChevronRight.svelte";

  /** A part that opens and closes. */
  let {
    open = $bindable(false),
    onToggle,
    heading,
    summary,
    level,
    size = "control",
    actions,
    children,
    class: extraClass,
  }: CollapseProps = $props();

  const id = $props.id();
  const contentId = `${id}-content`;

  let hasBeenOpened = false;
  // Sticky: becomes true with `open`, then stays so
  const rendered = $derived.by(() => {
    hasBeenOpened ||= open;
    return hasBeenOpened;
  });
</script>

{#snippet toggle()}
  <button
    type="button"
    class={["toggle", size]}
    aria-expanded={open}
    aria-controls={contentId}
    onclick={() => {
      open = !open;
      onToggle?.(open);
    }}
  >
    <span class={["chevron", open && "turned"]}>
      <Icon icon={IconChevronRight} size={size === "control" ? "sm" : "xs"} />
    </span>
    {#if typeof heading === "string"}
      <span class="name text">{heading}</span>
    {:else}
      <span class="name">{@render heading()}</span>
    {/if}
    {#if summary}
      <span class="summary">
        {#if typeof summary === "string"}{summary}{:else}{@render summary()}{/if}
      </span>
    {/if}
  </button>
{/snippet}

<div class={["disclosure", extraClass]}>
  <div class="header">
    {#if level}
      <svelte:element this={`h${level}`} class="heading">
        {@render toggle()}
      </svelte:element>
    {:else}
      {@render toggle()}
    {/if}
    {@render actions?.()}
  </div>
  <!-- Inert while collapsed: neither focusable nor exposed to assistive technologies -->
  <div id={contentId} class={["content", open && "shown"]} inert={!open}>
    <div class="content-inner">
      {#if rendered}
        {@render children()}
      {/if}
    </div>
  </div>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .header {
    @apply flex items-center gap-1;
  }

  .heading {
    @apply min-w-0 flex-1;
  }

  .toggle {
    @apply flex w-full min-w-0 cursor-pointer items-center gap-2 rounded-lg px-2 text-left focus-ring-inset;
    @apply transition-colors duration-fast hover:bg-fill;
  }

  .control {
    @apply py-1.5 text-control font-semibold text-content-strong;
  }
  .caption {
    @apply py-1.5 text-caption font-semibold tracking-wider text-content-muted uppercase;
  }
  .small {
    @apply py-1 text-small text-content-muted;
  }

  .chevron {
    @apply inline-flex shrink-0 text-content-muted transition-transform duration-normal;
  }
  .turned {
    @apply rotate-90;
  }

  .name {
    @apply min-w-0 flex-1;
  }
  .text {
    @apply truncate;
  }

  .summary {
    @apply inline-flex shrink-0 items-center gap-2 text-small font-medium tracking-normal text-content-muted normal-case tabular-nums;
  }

  /* Animates between collapsed and natural height without measuring it */
  .content {
    @apply grid grid-rows-[0fr] transition-[grid-template-rows] duration-normal ease-out;
  }
  .shown {
    @apply grid-rows-[1fr];
  }

  .content-inner {
    /* Not `hidden`, which would keep sticky elements from following the scrolled page */
    @apply min-h-0 min-w-0 overflow-clip;
  }
</style>
