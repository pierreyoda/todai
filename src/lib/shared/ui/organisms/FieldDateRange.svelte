<script lang="ts" module>
import type { CalendarSource, DayLimits, DayRange } from "./calendar";
import type { FieldDateBaseProps } from "./FieldDateControl.svelte";

export type FieldDateRangeProps = FieldDateBaseProps &
  DayLimits & {
    /** Bindable: the ids of its first and last days. */
    value?: DayRange | null;
    /** What knows the days: `calendar` of `#core/time`. */
    calendar: CalendarSource;
    /** After the user picked or removed a range. */
    onChange?: (value: DayRange | null) => void;
    /** Usual ranges, picked at once. */
    presets?: readonly { label: string; range: DayRange }[];
    /** Told once the first day is picked. */
    endHint?: string;
  };
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import Text from "../atoms/Text.svelte";
  import Inline from "../wrappers/Inline.svelte";
  import Calendar from "./Calendar.svelte";
  import { rangeBetween } from "./calendar";
  import { CalendarView } from "./calendarView.svelte";
  import FieldDateControl from "./FieldDateControl.svelte";

  /** A start and an end, picked one after the other in a calendar, in any order. */
  let {
    value = $bindable(null),
    calendar,
    onChange,
    presets = [],
    min,
    max,
    placeholder = "Pick the first and last days",
    endHint = "Now pick the last day",
    ...rest
  }: FieldDateRangeProps = $props();

  let open = $state(false);
  /** The first end picked, until the other one is. */
  let picked = $state<string | null>(null);
  // svelte-ignore state_referenced_locally: each opening shows the days of the value again
  const view = new CalendarView(() => calendar, value?.start);

  /** Up to the day that the keys are on, until the other end is picked. */
  const shown = $derived(picked ? rangeBetween(picked, view.focused) : value);

  const pick = (range: DayRange | null) => {
    open = false;
    value = range;
    onChange?.(range);
  };
  const select = (day: string) => {
    if (picked) {
      pick(rangeBetween(picked, day));
    } else {
      picked = day;
      view.focused = day;
    }
  };
</script>

{#snippet presetButtons()}
  <Inline gap="xs" wrap>
    {#each presets as { label, range } (label)}
      <Button variant="ghost" size="sm" onclick={() => pick(range)}>{label}</Button>
    {/each}
  </Inline>
{/snippet}

<FieldDateControl
  {...rest}
  {placeholder}
  bind:open={
    () => open,
    (isShown) => {
      picked = null;
      if (isShown) view.show(value?.start);
      open = isShown;
    }
  }
  text={value && `${calendar.format(value.start)} – ${calendar.format(value.end)}`}
  onClear={() => pick(null)}
  footer={presets.length > 0 ? presetButtons : undefined}
>
  <Calendar
    {...view.attributes}
    range={shown}
    {min}
    {max}
    onSelect={select}
    autofocus
  />
  <Text size="small" level="muted" align="center" role="status">
    {picked ? endHint : ""}
  </Text>
</FieldDateControl>
