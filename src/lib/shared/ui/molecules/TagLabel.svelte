<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Dot from "../atoms/Dot.svelte";

/** What the user named and colored: a tag, a chantier. The color never applies to the text, which has to stay readable. */
type TagLabelProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style" | "color"
> & {
  name: string;
  color: string;
  /** `tinted` has a background of its color. */
  variant?: "plain" | "tinted";
  /** In 12 and 14px. */
  size?: "sm" | "md";
  /** `strong` for the one that's selected. */
  level?: "strong" | "default" | "muted";
  /** Completed, or deleted. */
  struck?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  name,
  color,
  variant = "plain",
  size = "sm",
  level = "default",
  struck = false,
  title = name,
  class: extraClass,
  ...rest
}: TagLabelProps = $props();
</script>

<span
  {...rest}
  {title}
  class={["tag", variant, size, level, extraClass]}
  style:--tag-color={color}
>
  <Dot {color} />
  <span class={["name", struck && "struck"]}>{name}</span>
</span>

<style lang="postcss">
  @reference "../theme.css";

  .tag {
    @apply inline-flex max-w-full min-w-0 items-center gap-1.5 text-content;
  }

  .sm {
    @apply text-small;
  }
  .md {
    @apply text-body;
  }

  .strong {
    @apply text-content-strong;
  }
  .muted {
    @apply text-content-muted;
  }

  .tinted {
    @apply rounded-md px-1.5 py-0.5 text-content-strong;
    background-color: color-mix(in oklab, var(--tag-color) 16%, transparent);
  }

  .name {
    @apply min-w-0 truncate;
  }

  .struck {
    @apply line-through;
  }
</style>
