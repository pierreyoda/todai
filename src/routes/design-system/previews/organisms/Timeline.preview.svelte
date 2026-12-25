<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Arrows", action: "Go to the previous or the next task" },
  { keys: "Home, End", action: "Go to the first or the last task" },
  { keys: "Enter", action: "Opens the task" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import Timeline from "#shared/ui/organisms/Timeline.svelte";
  import TimelineBar from "#shared/ui/organisms/TimelineBar.svelte";
  import TimelineMarker from "#shared/ui/organisms/TimelineMarker.svelte";
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Specimen from "../../Specimen.svelte";

  const YELLOW = RGB_COLOR_PRESETS[3].color;

  const columns = Array.from({ length: 8 }, (_, week) => ({
    id: String(week),
    label: `Week ${week + 40}`,
  }));
  const rows = [
    {
      id: "harbor",
      label: "Harbor",
      bars: [
        { label: "Repair the pier", start: 0, end: 2.4, progress: 1 },
        { label: "Paint", start: 3, end: 5, progress: 0.2 },
      ],
      milestone: null,
    },
    {
      id: "lighthouse",
      label: "Lighthouse",
      bars: [{ label: "New lamp", start: 2, end: 6.5, progress: 0.5 }],
      milestone: 7,
    },
  ];
  let opened = $state("");
</script>

<Specimen title="Tasks and milestones" stacked>
  <Timeline label="Works" {columns} {rows} today={3.5}>
    {#snippet row({ bars, milestone })}
      {#each bars as bar (bar.label)}
        <TimelineBar
          {...bar}
          detail={`${bar.progress * 100}% done`}
          color={bar.label === "Paint" ? YELLOW : undefined}
          onclick={() => (opened = bar.label)}
        />
      {/each}
      {#if milestone}
        <TimelineMarker at={milestone} label="Opening day" tone="warning" />
      {/if}
    {/snippet}
  </Timeline>
  <Text role="status">Opened: {opened}</Text>
</Specimen>
