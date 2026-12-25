<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Opens the calendar, on the first day" },
  { keys: "Arrows, Page Up, Page Down", action: "Move in the calendar" },
  { keys: "Enter", action: "Selects the first day, then the last one" },
  { keys: "Escape", action: "Closes it without a change" },
];
</script>

<script lang="ts">
  import { calendar } from "#core/time";
  import FieldDateRange from "#shared/ui/organisms/FieldDateRange.svelte";
  import Specimen from "../../Specimen.svelte";

  let range = $state<{ start: string; end: string } | null>({
    start: "2026-10-05",
    end: "2026-10-16",
  });
</script>

<Specimen title="Values">
  <FieldDateRange
    label="Days"
    {calendar}
    bind:value={range}
    clearable
    presets={[
      { label: "One week", range: { start: "2026-10-05", end: "2026-10-11" } },
      { label: "October", range: { start: "2026-10-01", end: "2026-10-31" } },
    ]}
    class="w-90"
  />
  <FieldDateRange label="Without a value" {calendar} class="w-90" />
</Specimen>
