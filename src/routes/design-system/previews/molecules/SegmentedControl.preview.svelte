<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the group, on its value, then leaves it" },
  { keys: "Arrows", action: "Changes the value" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconBars3BottomLeft from "#shared/ui/icons/IconBars3BottomLeft.svelte";
  import IconTableCells from "#shared/ui/icons/IconTableCells.svelte";
  import IconViewColumns from "#shared/ui/icons/IconViewColumns.svelte";
  import SegmentedControl from "#shared/ui/molecules/SegmentedControl.svelte";
  import Specimen from "../../Specimen.svelte";

  const VIEWS = [
    { value: "list", label: "List", icon: IconBars3BottomLeft },
    { value: "board", label: "Board", icon: IconViewColumns },
    { value: "grid", label: "Grid", icon: IconTableCells },
  ] as const;
  const PEOPLE = [
    { value: "everyone", label: "Everyone" },
    { value: "mine", label: "Mine", title: "Those that you have" },
    { value: "nobody", label: "Nobody", disabled: true },
  ] as const;
  let view = $state<(typeof VIEWS)[number]["value"]>("list");
  let people = $state<(typeof PEOPLE)[number]["value"]>("everyone");
</script>

<Specimen title="Sizes">
  <SegmentedControl label="View" options={VIEWS} bind:value={view} />
  <SegmentedControl
    label="Small view"
    size="sm"
    options={VIEWS}
    bind:value={view}
  />
  <Text as="span" role="status">Shown as {view}</Text>
</Specimen>

<Specimen title="States">
  <SegmentedControl label="People" options={PEOPLE} bind:value={people} />
  <SegmentedControl
    label="Disabled people"
    disabled
    options={PEOPLE}
    value="mine"
  />
</Specimen>
