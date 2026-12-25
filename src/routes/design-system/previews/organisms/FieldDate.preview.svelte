<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Opens the calendar, on the picked day" },
  { keys: "Arrows, Page Up, Page Down", action: "Move in the calendar" },
  { keys: "Enter", action: "Selects the day and closes the calendar" },
  { keys: "Escape", action: "Closes it without a change" },
];
</script>

<script lang="ts">
  import { calendar } from "#core/time";
  import FieldDate from "#shared/ui/organisms/FieldDate.svelte";
  // The part that it shares with `FieldDateRange`
  import "#shared/ui/organisms/FieldDateControl.svelte";
  import Specimen from "../../Specimen.svelte";

  let day = $state<string | null>("2026-10-14");
</script>

<Specimen title="Values">
  <FieldDate label="First day" {calendar} bind:value={day} clearable class="w-64" />
  <FieldDate label="Last day" {calendar} placeholder="No day" class="w-64" />
</Specimen>

<Specimen title="States">
  <FieldDate
    label="With limits"
    {calendar}
    value="2026-10-14"
    min="2026-10-05"
    max="2026-10-23"
    hint="From October 5 to 23"
    class="w-64"
  />
  <FieldDate
    label="Invalid"
    {calendar}
    value="2026-10-01"
    error="It ends before it starts"
    class="w-64"
  />
  <FieldDate label="Disabled" {calendar} value="2026-10-14" disabled class="w-64" />
</Specimen>
