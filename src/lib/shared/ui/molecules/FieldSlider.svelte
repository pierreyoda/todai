<script lang="ts" module>
import type { SliderProps } from "../atoms/Slider.svelte";
import type { FieldBaseProps } from "./Field.svelte";

/** The native attributes go to its `<input>`. */
export type FieldSliderProps = FieldBaseProps &
  Omit<SliderProps, keyof FieldBaseProps> & {
    showValue?: boolean;
    /** The value in words, e.g. with its unit: for what's shown, and for screen readers. */
    format?: (value: number) => string;
  };
</script>

<script lang="ts">
  import Slider from "../atoms/Slider.svelte";
  import Text from "../atoms/Text.svelte";
  import Field from "./Field.svelte";

  let {
    label,
    hideLabel,
    hint,
    error,
    required,
    orientation,
    id,
    class: extraClass,
    value = $bindable(),
    ref = $bindable(),
    showValue = false,
    format,
    "aria-describedby": describedBy,
    ...sliderProps
  }: FieldSliderProps = $props();
</script>

<Field
  {label}
  {hideLabel}
  {hint}
  {error}
  {required}
  {orientation}
  {id}
  {describedBy}
  class={extraClass}
>
  {#snippet children({ required: _, ...control })}
    <span class="slider">
      <Slider
        {...sliderProps}
        {...control}
        aria-valuetext={format?.(value)}
        bind:value
        bind:ref
      />
      {#if showValue}
        <!-- The slider already tells it to screen readers -->
        <Text
          as="span"
          size="control"
          level="strong"
          tabular
          class="shrink-0"
          aria-hidden="true">{format ? format(value) : value}</Text
        >
      {/if}
    </span>
  {/snippet}
</Field>

<style lang="postcss">
  @reference "../theme.css";

  .slider {
    @apply flex items-center gap-3;
  }
</style>
