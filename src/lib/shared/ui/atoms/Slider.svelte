<script lang="ts" module>
import type { ClassValue, HTMLInputAttributes } from "svelte/elements";

/** The native attributes go to its `<input>`. */
export type SliderProps = Omit<
  HTMLInputAttributes,
  "class" | "style" | "size" | "type" | "value" | "min" | "max" | "step"
> & {
  /** Bindable. */
  value: number;
  min?: number;
  max?: number;
  step?: number;
  /** For its placement only. */
  class?: ClassValue;
  /** Bindable: the inner `<input>`. */
  ref?: HTMLInputElement;
};
</script>

<script lang="ts">
  /** An approximate value, without a label: prefer `FieldSlider`, or put it in a `Field`. */
  let {
    value = $bindable(),
    min = 0,
    max = 100,
    step = 1,
    class: extraClass,
    ref = $bindable(),
    ...rest
  }: SliderProps = $props();

  const filled = $derived(max > min ? (value - min) / (max - min) : 0);
</script>

<!-- `min`, `max` and `step` before the value, which they would otherwise limit to the default ones -->
<input
  {...rest}
  bind:this={ref}
  type="range"
  {min}
  {max}
  {step}
  bind:value
  class={["slider", extraClass]}
  style:--filled={Math.min(1, Math.max(0, filled))}
/>

<style lang="postcss">
  @reference "../theme.css";

  @layer components {
    /* In a layer, for a placement class to replace it */
    .slider {
      @apply w-full;
    }
  }

  .slider {
    @apply h-6 min-w-0 cursor-pointer appearance-none rounded-md bg-transparent focus-ring;
    @apply disabled:cursor-not-allowed disabled:opacity-50;
    /* Up to the center of the thumb, which stays inside of the track */
    --stop: calc(0.5rem + var(--filled) * (100% - 1rem));
  }

  .slider::-webkit-slider-runnable-track {
    @apply h-1 rounded-full;
    background-image: linear-gradient(
      to right,
      var(--color-accent-solid) var(--stop),
      var(--color-line-strong) var(--stop)
    );
  }

  .slider::-webkit-slider-thumb {
    @apply -mt-1.5 size-4 appearance-none rounded-full border border-accent-solid bg-content-on-solid transition-colors duration-fast;
  }

  .slider:enabled:hover::-webkit-slider-thumb,
  .slider:active::-webkit-slider-thumb {
    @apply border-accent-solid-hover;
  }
</style>
