<script lang="ts">
import type { ClassValue, HTMLInputAttributes } from "svelte/elements";

/**
 * One color to pick, as a radio button: those of a group have the same `name`, for the arrows to move between them. The
 * native attributes go to its `<input>`: `onchange` is when it's picked.
 */
type SwatchProps = Omit<
  HTMLInputAttributes,
  "class" | "style" | "size" | "type" | "name" | "checked" | "color"
> & {
  name: string;
  /** Any CSS color, e.g. "#RRGGBB". */
  color: string;
  /** Its name: also its tooltip. */
  label: string;
  selected?: boolean;
  /** Discs of 16 and 20px. */
  size?: "sm" | "md";
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<input>`. */
  ref?: HTMLInputElement;
};
let {
  color,
  label,
  selected = false,
  size = "md",
  class: extraClass,
  ref = $bindable(),
  ...rest
}: SwatchProps = $props();
</script>

<input
  title={label}
  value={color}
  {...rest}
  bind:this={ref}
  type="radio"
  aria-label={label}
  checked={selected}
  class={["swatch", size, extraClass]}
  style:--swatch-color={color}
/>

<style lang="postcss">
  @reference "../theme.css";

  .swatch {
    @apply relative m-0 shrink-0 cursor-pointer appearance-none rounded-full;
    @apply transition-transform duration-fast;
    /* Even in forced colors: it's all that it shows */
    forced-color-adjust: none;
    background-color: var(--swatch-color);
    /* Some colors are almost those of the page */
    box-shadow: inset 0 0 0 1px var(--color-line-strong);

    /* The mark of the picked one, away from its color. It's also what can be pressed: larger than the disc */
    &::before {
      @apply absolute -inset-1 rounded-full border-2 border-transparent;
      content: "";
    }

    &:enabled:hover,
    &:checked {
      @apply scale-110;
    }
    &:checked::before {
      @apply border-accent;
    }

    &:focus {
      outline: none;
    }
    /* Outside of the mark */
    &:focus-visible::before {
      outline: 2px solid var(--color-focus);
      outline-offset: 2px;
    }

    &:disabled {
      @apply cursor-not-allowed opacity-50;
    }
  }

  .sm {
    @apply size-4;
  }
  .md {
    @apply size-5;
  }
</style>
