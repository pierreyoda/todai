<script lang="ts">
import Dot from "#shared/ui/atoms/Dot.svelte";
import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
import { HUES, TONES } from "#shared/ui/props.ts";
import Specimen from "../../Specimen.svelte";
</script>

<Specimen title="Tones">
  {#each TONES as tone (tone)}<Dot {tone} label={tone} />{/each}
</Specimen>

<Specimen title="Hues">
  {#each HUES as hue (hue)}<Dot {hue} label={hue} />{/each}
</Specimen>

<Specimen title="Colors of the user">
  {#each RGB_COLOR_PRESETS as { color, label } (color)}<Dot {color} {label} />{/each}
</Specimen>

<Specimen title="Larger, and in progress">
  <Dot size="md" tone="success" label="Done" />
  <Dot size="md" tone="info" pulse label="In progress" />
</Specimen>
