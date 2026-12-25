<script lang="ts">
import FieldTyped, { type FieldTypedBaseProps } from "./FieldTyped.svelte";
import { parseNumber } from "./typedValues";

/** A number, typed or changed with the arrows. The native attributes go to its `<input>`. */
type FieldNumberProps = FieldTypedBaseProps & {
  /** Bindable: `null` while it's empty. */
  value: number | null;
  min?: number;
  max?: number;
  step?: number;
  /** Shown after the number. */
  unit?: string;
};
let {
  value = $bindable(),
  ref = $bindable(),
  min,
  max,
  step = 1,
  invalidMessage,
  ...fieldProps
}: FieldNumberProps = $props();

const expected = $derived.by(() => {
  if (min !== undefined && max !== undefined)
    return `Enter a number from ${min} to ${max}`;
  if (min !== undefined) return `Enter a number from ${min}`;
  if (max !== undefined) return `Enter a number up to ${max}`;
  return "Enter a number";
});
</script>

<FieldTyped
  inputmode="decimal"
  {...fieldProps}
  {min}
  {max}
  {step}
  parse={parseNumber}
  format={String}
  invalidMessage={invalidMessage ?? expected}
  bind:value
  bind:ref
/>
