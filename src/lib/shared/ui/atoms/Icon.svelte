<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import { colorOf, type Hue, type IconComponent, type Tone } from "../props";

/** An icon at one of the sizes of the design system, in the color of its text unless it has its own. */
type IconProps = Omit<HTMLAttributes<HTMLSpanElement>, "class" | "style"> & {
  icon: IconComponent;
  /** 12, 16, 20, 24 and 48px. */
  size?: "xs" | "sm" | "md" | "lg" | "xl";
  tone?: Tone;
  hue?: Hue;
  /** What it means, for screen readers: decorative without it. */
  label?: string;
  /** While something is in progress. */
  spin?: boolean;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  icon: Drawing,
  size = "sm",
  tone,
  hue,
  label,
  spin = false,
  class: extraClass,
  ...rest
}: IconProps = $props();
</script>

<span
  {...rest}
  class={["icon", size, spin && "spin", extraClass]}
  style:color={tone || hue ? colorOf({ tone, hue }) : undefined}
  role={label ? "img" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
>
  <Drawing class="size-full" />
</span>

<style lang="postcss">
  @reference "../theme.css";

  .icon {
    @apply inline-flex size-4 shrink-0;
  }

  .xs {
    @apply size-3;
  }

  .md {
    @apply size-5;
  }

  .lg {
    @apply size-6;
  }

  .xl {
    @apply size-12;
  }

  .spin {
    @apply animate-spin;
  }
</style>
