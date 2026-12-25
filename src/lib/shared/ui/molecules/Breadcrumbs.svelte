<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Icon from "../atoms/Icon.svelte";
import Link from "../atoms/Link.svelte";
import IconChevronRight from "../icons/IconChevronRight.svelte";

/** Where a page is in a hierarchy: links to what contains it, then the page itself. */
type BreadcrumbsProps = Omit<HTMLAttributes<HTMLElement>, "class" | "style"> & {
  /** From the farthest. The last one is the page: it needs no `href`. */
  items: readonly { label: string; href?: string }[];
  /** For screen readers. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  items,
  label = "Breadcrumbs",
  class: extraClass,
  ...rest
}: BreadcrumbsProps = $props();
</script>

<nav aria-label={label} {...rest} class={["breadcrumbs", extraClass]}>
  <!-- `role`, as WebKit forgets that it's a list without the marks of the browser -->
  <ol role="list">
    {#each items as { label: name, href }, index (index)}
      {@const isCurrent = index === items.length - 1}
      <li class={{ current: isCurrent }}>
        {#if href && !isCurrent}
          <Link {href} tone="neutral" truncate title={name}>{name}</Link>
        {:else}
          <span
            class="name"
            title={name}
            aria-current={isCurrent ? "page" : undefined}
          >
            {name}
          </span>
        {/if}
        {#if !isCurrent}
          <Icon icon={IconChevronRight} size="xs" />
        {/if}
      </li>
    {/each}
  </ol>
</nav>

<style lang="postcss">
  @reference "../theme.css";

  .breadcrumbs {
    @apply min-w-0 text-control text-content-muted;
  }

  ol {
    @apply flex min-w-0 items-center gap-1.5;
  }

  li {
    @apply flex min-w-0 items-center gap-1.5;
  }

  .current {
    @apply font-medium text-content-strong;
  }

  .name {
    @apply truncate;
  }
</style>
