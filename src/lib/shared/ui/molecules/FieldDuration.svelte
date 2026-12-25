<script lang="ts">
import FieldTyped, { type FieldTypedBaseProps } from "./FieldTyped.svelte";
import {
  type DurationUnit,
  formatDuration,
  parseDuration,
} from "./typedValues";

/** A duration, typed (e.g. "1h30", "1.5h" or "90min") or changed with the arrows. */
type FieldDurationProps = FieldTypedBaseProps & {
  /** Bindable, in minutes: `null` while it's empty. */
  value: number | null;
  /** Those it's shown in, from the largest to the smallest: a number alone is in the smallest. */
  units?: readonly DurationUnit[];
  /** That "1d" stands for, e.g. fewer for a day of work. */
  hoursPerDay?: number;
  /** In minutes. */
  max?: number;
  /** In minutes, for the arrows: any duration can be typed. */
  step?: number;
};
let {
  value = $bindable(),
  ref = $bindable(),
  units = ["h", "min"],
  hoursPerDay = 24,
  max,
  step = 15,
  invalidMessage = "Enter a duration, e.g. 1h 30min",
  ...fieldProps
}: FieldDurationProps = $props();
</script>

<FieldTyped
  placeholder="1h 30min"
  {...fieldProps}
  min={0}
  {max}
  {step}
  parse={(text) => parseDuration(text, { units, hoursPerDay })}
  format={(minutes) => formatDuration(minutes, { units, hoursPerDay })}
  {invalidMessage}
  bind:value
  bind:ref
/>
