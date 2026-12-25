<script lang="ts">
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Specimen from "../../Specimen.svelte";

const LEVELS = ["flat", "overlay", "modal", "panel"] as const;
const TONES = ["accent", "info", "success", "warning", "danger"] as const;
const SPACES = ["xs", "sm", "md", "lg", "xl"] as const;
</script>

<Specimen title="Levels">
  {#each LEVELS as level (level)}
    <Surface {level} padding="lg"><Text>{level}</Text></Surface>
  {/each}
</Specimen>

<Specimen title="Tones">
  {#each TONES as tone (tone)}
    <Surface {tone} padding="md"><Text {tone}>{tone}</Text></Surface>
  {/each}
  <Surface tone="warning" level="overlay" padding="md"><Text>overlay</Text></Surface>
</Specimen>

<Specimen title="Paddings">
  {#each SPACES as padding (padding)}
    <Surface {padding} radius="lg"><Text>{padding}</Text></Surface>
  {/each}
</Specimen>
