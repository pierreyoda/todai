<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { Content, Space } from "../props";

/** The native attributes go to its element. */
export type SectionProps = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "title"
> & {
  children?: Snippet;
  /** Without one, it needs an `aria-label`. */
  title?: Content;
  /** Muted text under the title. */
  hint?: Content;
  /** On the right of the title. */
  actions?: Snippet;
  /** Of its title in the outline of the page. */
  level?: 2 | 3 | 4 | 5 | 6;
  /** Of its title: `caption` is in small capitals. By default, that of its level. */
  size?: "caption" | "control" | "title";
  /** Before the title, e.g. a dot or an icon. */
  leading?: Snippet;
  /** After the title: how many there are of what it contains. */
  count?: number | string;
  /** Between its title and the elements of its content. */
  gap?: Space;
  /** A line separates it from what's above. */
  divided?: boolean;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner element. */
  ref?: HTMLElement;
};
</script>

<script lang="ts">
  import Heading from "../atoms/Heading.svelte";
  import Text from "../atoms/Text.svelte";

  /** A part of a page, or of a card. */
  let {
    children,
    title,
    hint,
    actions,
    level = 2,
    size,
    leading,
    count,
    gap = "sm",
    divided = false,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SectionProps = $props();

  const id = $props.id();
</script>

<section
  bind:this={ref}
  aria-labelledby={title && !rest["aria-label"] ? `${id}-title` : undefined}
  {...rest}
  class={["section", `gap-size-${gap}`, divided && "divided", extraClass]}
>
  {#if title || actions}
    <div class="header">
      <div class="words">
        {#if title}
          <div class="line">
            {@render leading?.()}
            <Heading id="{id}-title" {level} {size}>
              {#if typeof title === "string"}{title}{:else}{@render title()}{/if}
            </Heading>
            {#if count !== undefined}
              <Text as="span" size="small" level="muted" tabular>{count}</Text>
            {/if}
          </div>
        {/if}
        {#if typeof hint === "string"}
          <Text level="muted">{hint}</Text>
        {:else}
          {@render hint?.()}
        {/if}
      </div>
      {#if actions}
        <div class="actions">{@render actions()}</div>
      {/if}
    </div>
  {/if}
  {@render children?.()}
</section>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then give it another size */
  @layer components {
    .section {
      @apply min-w-0;
    }
  }

  .section {
    @apply flex flex-col;
  }

  .divided {
    @apply border-t border-line-subtle pt-4;
  }

  .header {
    @apply flex flex-wrap items-start justify-between gap-x-3 gap-y-2;
  }

  .words {
    @apply flex min-w-0 flex-1 flex-col gap-0.5;
  }

  .line {
    @apply flex min-w-0 items-center gap-2;
  }

  .actions {
    @apply flex shrink-0 flex-wrap items-center gap-2;
  }

  .gap-size-xs {
    @apply gap-1;
  }
  .gap-size-sm {
    @apply gap-2;
  }
  .gap-size-md {
    @apply gap-3;
  }
  .gap-size-lg {
    @apply gap-4;
  }
  .gap-size-xl {
    @apply gap-6;
  }
</style>
