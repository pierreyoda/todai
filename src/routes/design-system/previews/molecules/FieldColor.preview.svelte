<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Enters the group, on the color picked" },
  { keys: "Arrows", action: "Change the color" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import FieldColor from "#shared/ui/molecules/FieldColor.svelte";
  import Specimen from "../../Specimen.svelte";

  const presets = [
    { label: "Buoy", color: "tomato" },
    { label: "Sea", color: "teal" },
  ];
  let color = $state<string | null>(null);
</script>

<Specimen title="Presets of the tags" stacked>
  <FieldColor bind:value={color} />
  <Text role="status">{color ?? "None"}</Text>
</Specimen>

<Specimen title="Others" stacked>
  <FieldColor label="Flag" {presets} value="teal" hint="Seen from far away" />
  <FieldColor label="Missing" {presets} value={null} error="Pick a color" />
</Specimen>
