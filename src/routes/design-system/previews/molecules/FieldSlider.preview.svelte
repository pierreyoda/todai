<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Arrows", action: "Change the value by one step" },
  { keys: "Home, End", action: "Go to the limits" },
];
</script>

<script lang="ts">
  import FieldSlider from "#shared/ui/molecules/FieldSlider.svelte";
  import Specimen from "../../Specimen.svelte";

  let light = $state(60);
</script>

<Specimen title="Variants" stacked>
  <FieldSlider
    label="Light"
    step={10}
    showValue
    format={(value) => `${value}%`}
    bind:value={light}
  />
  <FieldSlider label="Depth" min={-20} max={0} value={-5} hint="In meters" />
  <FieldSlider label="Disabled" disabled showValue value={30} />
</Specimen>
