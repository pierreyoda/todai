<script lang="ts" module>
import type { CalendarMark } from "./CalendarCell.svelte";
import type { CalendarSource, DayLimits } from "./calendar";
import type { FieldDateBaseProps } from "./FieldDateControl.svelte";

export type FieldDateProps = FieldDateBaseProps &
  DayLimits & {
    /** Bindable: the id of the picked day. */
    value?: string | null;
    /** What knows the days: `calendar` of `#core/time`. */
    calendar: CalendarSource;
    /** After the user picked or removed a day. */
    onChange?: (value: string | null) => void;
    /** What each day has. */
    marksOf?: (id: string) => readonly CalendarMark[];
    /** The button that picks today. */
    todayLabel?: string;
  };
</script>

<script lang="ts">
  import Button from "../atoms/Button.svelte";
  import Calendar from "./Calendar.svelte";
  import { isAllowed } from "./calendar";
  import { CalendarView } from "./calendarView.svelte";
  import FieldDateControl from "./FieldDateControl.svelte";

  /**
   * A date, picked in a calendar.
   *
   * ```svelte
   * <FieldDate label="First day" {calendar} bind:value={startDay} />
   * ```
   */
  let {
    value = $bindable(null),
    calendar,
    onChange,
    marksOf,
    min,
    max,
    todayLabel = "Today",
    ...rest
  }: FieldDateProps = $props();

  let open = $state(false);
  // svelte-ignore state_referenced_locally: each opening shows the day of the value again
  const view = new CalendarView(() => calendar, value);
  $effect.pre(() => {
    if (!open) view.show(value);
  });

  const pick = (day: string | null) => {
    open = false;
    if (day === value) return;
    value = day;
    onChange?.(day);
  };
</script>

<FieldDateControl
  {...rest}
  bind:open={
    () => open,
    (shown) => {
      // The day may have changed since the page was opened
      if (shown) view.show(value);
      open = shown;
    }
  }
  text={value === null ? null : calendar.format(value)}
  onClear={() => pick(null)}
>
  <Calendar
    {...view.attributes}
    selected={value}
    {min}
    {max}
    {marksOf}
    onSelect={pick}
    autofocus
  />
  {#snippet footer()}
    <Button
      variant="ghost"
      size="sm"
      disabled={!isAllowed(view.today, { min, max })}
      onclick={() => pick(view.today)}
    >
      {todayLabel}
    </Button>
  {/snippet}
</FieldDateControl>
