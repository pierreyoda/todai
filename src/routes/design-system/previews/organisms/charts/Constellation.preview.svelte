<script lang="ts" module>
import type { PreviewKey } from "../../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Highlights the next person or group" },
  { keys: "Enter, Space", action: "Keep it highlighted, or not anymore" },
  { keys: "Enter", action: "Opens the page of a group that has one" },
  { keys: "Escape", action: "Removes the highlight" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import type { ProgressPart } from "#shared/ui/atoms/progress.ts";
  import IconGitHub from "#shared/ui/icons/IconGitHub.svelte";
  import Constellation from "#shared/ui/organisms/charts/Constellation.svelte";
  import type {
    ConstellationGroup,
    ConstellationLine,
    ConstellationPerson,
  } from "#shared/ui/organisms/charts/constellation.ts";
  import { colorOf } from "#shared/ui/props.ts";
  import Specimen from "../../../Specimen.svelte";

  const PEOPLE = (
    [
      ["Nora Lind", 7, true, { tone: "accent" }],
      ["Milo Arden", 4, true, { hue: "blue" }],
      ["Ines Calder", 3, true, { hue: "orange" }],
      ["Tobias Renn", 3, false, { hue: "green" }],
      ["Yuki Halloran", 0, false, { hue: "purple" }],
    ] as const
  ).map(
    ([name, value, linked, color]): ConstellationPerson => ({
      key: name,
      name,
      label: name.split(" ")[0] ?? name,
      title: `${name}: ${value} tickets`,
      color: colorOf(color),
      value,
      linked,
    }),
  );
  const partsOf = (done: number, almost: number, started: number): ProgressPart[] => [
    { key: "done", size: done },
    { key: "almost", size: almost, fill: "soft" },
    { key: "started", size: started, fill: "striped" },
  ];
  const GROUPS: ConstellationGroup[] = [
    { key: "map", label: "Harbor map", title: "Harbor map", parts: partsOf(60, 0, 15), href: "#map" },
    { key: "cranes", label: "Cranes", title: "Cranes", parts: partsOf(25, 15, 35), ghost: 30 },
    { key: "others", label: "Others", title: "Others" },
  ];
  const LINES: ConstellationLine[] = [
    { person: "Nora Lind", group: "map", value: 5, lights: 3 },
    { person: "Nora Lind", group: "others", value: 2, lights: 0 },
    { person: "Milo Arden", group: "cranes", value: 4, lights: 1, ghosts: 2 },
    { person: "Ines Calder", group: "map", value: 3, lights: 0 },
    { person: "Tobias Renn", group: "cranes", value: 3, lights: 2 },
    { person: "Yuki Halloran", group: "cranes", value: 0, lights: 0, ghosts: 1 },
  ];
  let active = $state<string>();
</script>

<Specimen title="People and what they work on" stacked>
  <div class="flex h-112 w-full flex-col">
  <Constellation
    label="Who works on what"
    people={PEOPLE}
    groups={GROUPS}
    lines={LINES}
    mark={IconGitHub}
    bind:active
  >
    {#snippet caption(highlighted)}
      <Text size="small" level="muted">
        Highlighted: {highlighted ?? "none"}
      </Text>
    {/snippet}
  </Constellation>
  </div>
</Specimen>
