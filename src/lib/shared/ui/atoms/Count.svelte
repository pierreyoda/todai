<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Tone } from "../props";
import VisuallyHidden from "./VisuallyHidden.svelte";

/** How many there are of what's next to it. */
type CountProps = Omit<HTMLAttributes<HTMLSpanElement>, "class" | "style"> & {
  value: number;
  /** Beyond it, only "99+" is shown. */
  max?: number;
  /** `plain` is only the number, at the end of a row or after a title. `tinted` has a background. */
  variant?: "plain" | "tinted";
  tone?: Tone;
  /** Of a plain one without a tone, e.g. `strong` in a selected row. */
  level?: "strong" | "default" | "muted";
  /** The same in words, for screen readers: e.g. "3 open tickets". Only the number without it. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  value,
  max,
  variant = "plain",
  tone = "neutral",
  level = "muted",
  label,
  class: extraClass,
  ...rest
}: CountProps = $props();

const shown = $derived(
  max !== undefined && value > max ? `${max}+` : `${value}`,
);
</script>

<span
  {...rest}
  class={[
    "count",
    variant,
    tone === "neutral" ? `level-${level}` : "toned",
    extraClass,
  ]}
  style:--tone={tone === "neutral" ? undefined : colorOf({ tone })}
>
  {#if label}
    <span aria-hidden="true">{shown}</span>
    <VisuallyHidden>{label}</VisuallyHidden>
  {:else}
    {shown}
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  /* Relative: the hidden label is positioned in it */
  .count {
    @apply relative shrink-0 text-small font-medium tabular-nums;
  }

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .plain {
      @apply inline-block;
    }
    .tinted {
      @apply inline-grid;
    }
  }

  .plain {
    @apply text-right;
  }

  .tinted {
    @apply h-5 min-w-5 place-items-center rounded-md bg-fill px-1.5 font-semibold;
  }

  .level-strong {
    @apply text-content-strong;
  }
  .level-default,
  .tinted.level-muted {
    @apply text-content;
  }
  .level-muted {
    @apply text-content-muted;
  }

  .toned {
    color: var(--tone);
    /* As a `Badge` */
    &.tinted {
      background-color: color-mix(in oklab, var(--tone) 8%, transparent);
    }
  }
</style>
