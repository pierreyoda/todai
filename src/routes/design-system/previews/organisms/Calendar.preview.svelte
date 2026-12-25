<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Left, Right", action: "Go to the previous or the next day" },
  { keys: "Up, Down", action: "Go to the same day of another week" },
  { keys: "Home, End", action: "Go to the ends of the week" },
  {
    keys: "Page Up, Page Down",
    action: "Change the month, or the year with Shift",
  },
  { keys: "Enter, Space", action: "Select the day" },
];
</script>

<script lang="ts">
  import { calendar } from "#core/time";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Calendar from "#shared/ui/organisms/Calendar.svelte";
  // A part of `Calendar`, which draws one for each day
  import "#shared/ui/organisms/CalendarCell.svelte";
  import { CalendarView } from "#shared/ui/organisms/calendarView.svelte.ts";
  import Specimen from "../../Specimen.svelte";

  const source = { ...calendar, today: () => "2026-10-14" };
  const single = new CalendarView(() => source);
  const range = new CalendarView(() => source, "2026-10-07");
  let selected = $state("2026-10-08");
</script>

<Specimen title="A day, with marks and limits">
  <Calendar
    {...single.attributes}
    {selected}
    min="2026-10-05"
    marksOf={(day) =>
      day.endsWith("8") || day.endsWith("20")
        ? [{ label: "2 tickets", tone: "info" }, { label: "A note", tone: "warning" }]
        : []}
    onSelect={(day) => (selected = day)}
  />
  <Text role="status">Selected: {selected}</Text>
</Specimen>

<Specimen title="A range">
  <Calendar
    {...range.attributes}
    range={{ start: "2026-10-07", end: "2026-10-20" }}
    onSelect={() => {}}
  />
</Specimen>
