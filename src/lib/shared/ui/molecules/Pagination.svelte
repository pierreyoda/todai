<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Icon from "../atoms/Icon.svelte";
import { tooltip } from "../behaviors/tooltip";
import IconChevronLeft from "../icons/IconChevronLeft.svelte";
import IconChevronRight from "../icons/IconChevronRight.svelte";
import type { IconComponent } from "../props";
import { pageLinks } from "./pages";

/** The pages of a long list. */
type PaginationProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  /** Bindable, from 1. */
  page: number;
  /** How many pages there are. */
  total: number;
  onPick?: (page: number) => void;
  /** For screen readers. */
  label?: string;
  disabled?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
let {
  page = $bindable(),
  total,
  onPick,
  label = "Pages",
  disabled = false,
  class: extraClass,
  ...rest
}: PaginationProps = $props();

const pick = (picked: number) => {
  if (picked === page || picked < 1 || picked > total) return;
  page = picked;
  onPick?.(picked);
};
</script>

{#snippet step(icon: IconComponent, name: string, to: number)}
  <!-- Not `disabled` at the ends, which would lose the focus of who presses it again and again -->
  <button
    type="button"
    class="page"
    aria-label={name}
    aria-disabled={to < 1 || to > total || undefined}
    {disabled}
    onclick={() => pick(to)}
    {@attach tooltip(name, { side: "bottom" })}
  >
    <Icon {icon} />
  </button>
{/snippet}

<nav aria-label={label} {...rest} class={["pagination", extraClass]}>
  {@render step(IconChevronLeft, "Previous page", page - 1)}
  {#each pageLinks(page, total) as link, index (index)}
    {#if link === "gap"}
      <span class="gap" aria-hidden="true">…</span>
    {:else}
      <button
        type="button"
        class="page"
        aria-label={`Page ${link}`}
        aria-current={link === page ? "page" : undefined}
        {disabled}
        onclick={() => pick(link)}
      >
        {link}
      </button>
    {/if}
  {/each}
  {@render step(IconChevronRight, "Next page", page + 1)}
</nav>

<style lang="postcss">
  @reference "../theme.css";

  .pagination {
    @apply inline-flex items-center gap-1 text-body tabular-nums;
  }

  .page,
  .gap {
    @apply inline-flex h-7 min-w-7 items-center justify-center px-1.5 text-content;
  }

  .page {
    @apply cursor-pointer rounded-md font-medium focus-ring;
    @apply transition-colors duration-fast;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
    &[aria-disabled="true"] {
      @apply cursor-not-allowed opacity-50;
    }
    &:enabled:not([aria-disabled="true"]):hover {
      @apply bg-fill text-content-strong;
    }
    &[aria-current="page"] {
      @apply bg-fill-strong text-content-strong;
    }
  }
</style>
