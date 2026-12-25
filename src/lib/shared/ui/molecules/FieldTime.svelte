<script lang="ts">
import FieldTyped, { type FieldTypedBaseProps } from "./FieldTyped.svelte";
import { formatTime, parseTime } from "./typedValues";

/** A time of the day, typed (e.g. "9:30", "930" or "9h30") or changed with the arrows. */
type FieldTimeProps = FieldTypedBaseProps & {
  /** Bindable, as "HH:MM": `null` while it's empty. */
  value: string | null;
  /** In minutes, for the arrows: any time can be typed. */
  step?: number;
};
let {
  value = $bindable(),
  ref = $bindable(),
  step = 15,
  invalidMessage = "Enter a time, e.g. 09:30",
  ...fieldProps
}: FieldTimeProps = $props();
</script>

<FieldTyped
  placeholder="09:30"
  {...fieldProps}
  min={0}
  max={24 * 60 - 1}
  {step}
  parse={parseTime}
  format={formatTime}
  {invalidMessage}
  bind:value={
    () => (value === null ? null : parseTime(value)),
    (minutes) => (value = minutes === null ? null : formatTime(minutes))
  }
  bind:ref
/>
