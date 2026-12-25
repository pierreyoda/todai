<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type IconComponent, type Size, type Tone } from "../props";
import Icon from "./Icon.svelte";

/** An icon on a tinted surface: the logo of a tool, a tip, an empty screen. */
type IconTileProps = Omit<
  HTMLAttributes<HTMLSpanElement>,
  "class" | "style"
> & {
  icon: IconComponent;
  tone?: Tone;
  shape?: "square" | "circle";
  /** Sides of 24, 32, 36 and 48px. */
  size?: Size;
  /** A small icon on its corner: what can be done with it, e.g. a plus. */
  badge?: IconComponent;
  /** What it means, for screen readers: decorative without it. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  icon,
  tone = "neutral",
  shape = "square",
  size = "md",
  badge,
  label,
  class: extraClass,
  ...rest
}: IconTileProps = $props();

const ICON_SIZES = { xs: "xs", sm: "sm", md: "md", lg: "lg" } as const;
</script>

<span
  {...rest}
  class={["tile", shape, size, tone !== "neutral" && "tinted", extraClass]}
  style:--tone={tone === "neutral" ? undefined : colorOf({ tone })}
>
  <Icon {icon} {label} size={ICON_SIZES[size]} />
  {#if badge}
    <span class="badge"><Icon icon={badge} size="xs" /></span>
  {/if}
</span>

<style lang="postcss">
  @reference "../theme.css";

  /* In a layer: a class on it can then place it otherwise */
  @layer components {
    .tile {
      @apply relative inline-grid shrink-0;
    }
  }

  .tile {
    @apply place-items-center border border-line bg-fill text-content-strong;
  }

  .tinted {
    border-color: color-mix(in oklab, var(--tone) 30%, transparent);
    background-color: color-mix(in oklab, var(--tone) 10%, transparent);
    color: var(--tone);
  }

  .xs {
    @apply size-6 rounded-md;
  }
  .sm {
    @apply size-8 rounded-lg;
  }
  .md {
    @apply size-9 rounded-lg;
  }
  .lg {
    @apply size-12 rounded-xl;
  }

  .circle {
    @apply rounded-full;
  }

  .badge {
    @apply absolute -right-1 -bottom-1 grid size-5 place-items-center rounded-full bg-accent-solid text-content-on-solid;
  }
</style>
