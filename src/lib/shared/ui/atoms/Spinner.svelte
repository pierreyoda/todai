<script lang="ts">
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import IconSpinner from "../icons/IconSpinner.svelte";
import type { Size, Tone } from "../props";
import Icon from "./Icon.svelte";

/** A short wait, in the color of its text. A button has its own: see its `pending`. */
type SpinnerProps = Omit<HTMLAttributes<HTMLSpanElement>, "class" | "style"> & {
  /** 12, 16, 20 and 24px. */
  size?: Size;
  tone?: Tone;
  /** What's waited for, for screen readers: decorative without it, e.g. next to the same words. */
  label?: string;
  /** For its placement only. */
  class?: ClassValue;
};
const {
  size = "md",
  tone,
  label,
  class: extraClass,
  ...rest
}: SpinnerProps = $props();
</script>

<!-- A progress without a value: one that isn't known -->
<span
  role={label ? "progressbar" : undefined}
  aria-label={label}
  aria-hidden={label ? undefined : "true"}
  {...rest}
  class={["spinner", extraClass]}
>
  <Icon icon={IconSpinner} {size} {tone} spin />
</span>

<style lang="postcss">
  @reference "../theme.css";

  .spinner {
    @apply inline-flex shrink-0;
  }
</style>
