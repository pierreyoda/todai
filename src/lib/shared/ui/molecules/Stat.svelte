<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import Icon from "../atoms/Icon.svelte";
import VisuallyHidden from "../atoms/VisuallyHidden.svelte";
import IconArrowRight from "../icons/IconArrowRight.svelte";
import { colorOf, type Tone } from "../props";

/** An important number, and how it changes. */
type StatProps = Omit<HTMLAttributes<HTMLDivElement>, "class" | "style"> & {
  label: string;
  value: string | number;
  trend?: {
    /** How much it changed, e.g. "12%". */
    value: string;
    direction: "up" | "down" | "flat";
    /** Whether it's good news: more isn't always better. */
    tone?: Tone;
  };
  /** Under it, e.g. since when. */
  detail?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  label,
  value,
  trend,
  detail,
  class: extraClass,
  ...rest
}: StatProps = $props();

const WORDS = { up: "Up", down: "Down", flat: "Unchanged" };
</script>

<div {...rest} class={["stat", extraClass]}>
  <span class="label">{label}</span>
  <span class="line">
    <span class="value">{value}</span>
    {#if trend}
      <span class="trend" style:color={colorOf({ tone: trend.tone })}>
        <span class={["arrow", trend.direction]}>
          <Icon icon={IconArrowRight} size="xs" />
        </span>
        <VisuallyHidden>{WORDS[trend.direction]}</VisuallyHidden>
        {trend.value}
      </span>
    {/if}
  </span>
  {#if detail}
    <span class="detail">{detail}</span>
  {/if}
</div>

<style lang="postcss">
  @reference "../theme.css";

  .stat {
    @apply flex min-w-0 flex-col gap-1;
  }

  .label,
  .detail {
    @apply text-small text-content-muted;
  }

  .line {
    @apply flex items-baseline gap-2 tabular-nums;
  }

  .value {
    @apply text-heading font-semibold text-content-strong;
  }

  .trend {
    @apply inline-flex items-center gap-1 text-small font-medium;
  }

  .arrow {
    @apply inline-flex;
    &.up {
      @apply -rotate-45;
    }
    &.down {
      @apply rotate-45;
    }
  }
</style>
