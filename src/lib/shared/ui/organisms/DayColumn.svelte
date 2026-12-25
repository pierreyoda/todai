<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content } from "../props";

/** The native attributes go to its section. */
export type DayColumnProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** Its name, e.g. "Mon 5". */
  label: string;
  /** Its full name for screen readers, e.g. "Monday, October 5, 2026". */
  fullLabel?: string;
  /** Muted, after its name, e.g. "Today". */
  detail?: Content;
  today?: boolean;
  selected?: boolean;
  /** Right after its name, e.g. what opens its note. */
  actions?: Snippet;
  /** After these, but only shown once the day is pointed or has the focus. */
  extraActions?: Snippet;
  /** What it has: a `List`, for instance. */
  children?: Snippet;
  /** Told without `children`. */
  empty?: Content;
  headingLevel?: 2 | 3 | 4 | 5;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts">
  import Heading from "../atoms/Heading.svelte";
  import Text from "../atoms/Text.svelte";

  /** One day of a week, with its content. */
  const {
    label,
    fullLabel,
    detail,
    today = false,
    selected = false,
    actions,
    extraActions,
    children,
    empty,
    headingLevel = 4,
    class: extraClass,
    ...rest
  }: DayColumnProps = $props();

  const id = $props.id();
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

<section
  aria-labelledby={id}
  aria-current={today ? "date" : undefined}
  {...rest}
  class={["day", today && "today", selected && "selected", extraClass]}
>
  <header>
    <Heading {id} level={headingLevel} size="control" aria-label={fullLabel}>
      <span class="name">{label}</span>
    </Heading>
    {#if detail}
      <Text as="span" size="small" level="muted">{@render content(detail)}</Text>
    {/if}
    {#if actions}
      <div class="actions">{@render actions()}</div>
    {/if}
    {#if extraActions}
      <div class="actions extra">{@render extraActions()}</div>
    {/if}
  </header>
  {#if children}
    {@render children()}
  {:else if empty}
    <div class="empty">
      <Text level="muted">{@render content(empty)}</Text>
    </div>
  {/if}
</section>

<style lang="postcss">
  @reference "../theme.css";

  .day {
    @apply flex min-w-0 flex-col rounded-lg;
  }
  .selected {
    @apply bg-fill;
  }

  /* As tall with actions as without */
  header {
    @apply flex h-7 items-center gap-1.5 px-2;
  }

  .name {
    @apply text-small font-medium text-content-muted tabular-nums;
    .today & {
      @apply font-semibold text-accent;
    }
    .selected & {
      @apply text-content-strong;
    }
  }

  .actions {
    @apply flex items-center gap-1;
  }
  .extra {
    @apply opacity-0 transition-opacity duration-fast;
    .day:hover &,
    .day:focus-within & {
      @apply opacity-100;
    }
  }

  .empty {
    @apply px-2 py-1;
  }
</style>
