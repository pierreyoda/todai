<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { IconComponent, Tone } from "../props";

export type StatusFact = {
  /** Its text by default. */
  key?: string;
  text: string;
  /** What its color means: that of its mark if it has one, else of its text. */
  tone?: Tone;
  /** Chosen by the user, for its dot. */
  color?: string;
  dot?: boolean;
  icon?: IconComponent;
  /** What matters the most in the line, e.g. a percentage. */
  strong?: boolean;
  /** In place of its text for screen readers, e.g. "12 lines added". */
  label?: string;
  /** More about it, when it's pointed. */
  title?: string;
};
</script>

<script lang="ts">
  import {
    formatFullDateTime,
    formatRelativeTime,
  } from "../../utils/timestamps";
  import Dot from "../atoms/Dot.svelte";
  import Icon from "../atoms/Icon.svelte";
  import Spinner from "../atoms/Spinner.svelte";
  import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
  import { colorOf } from "../props";

  /** A row of short facts: counters, dates, progress. `role="status"` makes screen readers say them when they change. */
  type StatusLineProps = Omit<
    HTMLAttributes<HTMLDivElement>,
    "class" | "style"
  > & {
    /** Before them all, e.g. what they're about. */
    icon?: IconComponent;
    /** That of the icon. */
    tone?: Tone;
    /** Some markup in place of a fact, e.g. one with a link. */
    items: readonly (string | StatusFact | Snippet)[];
    /** When they were last known to be right, told after them. */
    updatedAt?: Date;
    /** What's before how long ago it was. */
    updatedLabel?: string;
    /** While they're asked again, e.g. "Checking…": in place of when they were. */
    pendingLabel?: string;
    /** What separates them: `space` is for those with a mark of their own. */
    separator?: "dot" | "space";
    /** Before them, e.g. a bar. */
    leading?: Snippet;
    /** At the end of the line, e.g. a button to ask again. */
    actions?: Snippet;
    /** In 12 and 14px. */
    size?: "sm" | "md";
    /** For its placement only. */
    class?: ClassValue;
  };
  const {
    icon,
    tone,
    items,
    updatedAt,
    updatedLabel = "Updated",
    pendingLabel,
    separator = "dot",
    leading,
    actions,
    size = "sm",
    class: extraClass,
    ...rest
  }: StatusLineProps = $props();

  const keyOf = (item: string | StatusFact | Snippet, index: number) =>
    typeof item === "string"
      ? item
      : typeof item === "function"
        ? index
        : (item.key ?? item.text);
</script>

{#snippet fact(item: StatusFact)}
  {@const isMarked = item.dot || !!item.color || !!item.icon}
  <span
    class={["fact", item.strong && "strong", isMarked && "marked"]}
    style:color={item.tone && !isMarked
      ? colorOf({ tone: item.tone })
      : undefined}
    title={item.title}
  >
    {#if item.icon}
      <Icon icon={item.icon} size="xs" tone={item.tone} />
    {:else if isMarked}
      <Dot tone={item.tone} color={item.color} />
    {/if}
    {#if item.label}
      <span aria-hidden="true">{item.text}</span>
      <VisuallyHidden>{item.label}</VisuallyHidden>
    {:else}
      {item.text}
    {/if}
  </span>
{/snippet}

<div class={["line", size, extraClass]}>
  {#if icon}
    <Icon {icon} {tone} class="shrink-0" />
  {/if}
  {@render leading?.()}
  <div {...rest} class={["facts", separator]}>
    {#each items as item, index (keyOf(item, index))}
      {#if typeof item === "string"}
        <span class="fact">{item}</span>
      {:else if typeof item === "function"}
        <span class="fact">{@render item()}</span>
      {:else}
        {@render fact(item)}
      {/if}
    {/each}
    {#if pendingLabel}
      <span class="fact"><Spinner size="xs" />{pendingLabel}</span>
    {:else if updatedAt}
      <time
        class="fact"
        datetime={updatedAt.toISOString()}
        title={formatFullDateTime(updatedAt)}
      >
        {updatedLabel} {formatRelativeTime(updatedAt).toLowerCase()}
      </time>
    {/if}
  </div>
  {#if actions}
    <div class="actions">{@render actions()}</div>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .line {
    @apply flex min-w-0 items-center gap-2 text-content-muted;
  }

  .sm {
    @apply text-small;
  }
  .md {
    @apply text-body;
  }

  /* On several lines if there's no room for one */
  .facts {
    @apply flex min-w-0 flex-1 flex-wrap items-center tabular-nums;
  }

  .space {
    @apply gap-x-4 gap-y-1;
  }

  .fact {
    @apply inline-flex min-w-0 items-center gap-1.5;
  }

  /* After the fact it follows, so that a line never starts with it */
  .dot > .fact:not(:last-child)::after {
    content: "·" / "";
    @apply mr-1.5 text-content-muted;
  }

  .marked {
    @apply text-content;
  }

  .strong {
    @apply font-medium text-content-strong;
  }

  .actions {
    @apply flex shrink-0 items-center gap-1;
  }
</style>
