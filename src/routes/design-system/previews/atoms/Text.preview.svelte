<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import Specimen from "../../Specimen.svelte";

const SIZES = ["caption", "small", "body", "control"] as const;
const LEVELS = ["strong", "default", "muted"] as const;
const TONES = ["accent", "info", "success", "warning", "danger"] as const;
const WEIGHTS = ["regular", "medium", "semibold"] as const;
const LONG =
  "Harbor opens at dawn. The lighthouse keeps its light until the last boat is back, and its keeper writes the time of each one in the log.";
</script>

<Specimen title="Sizes">
  {#each SIZES as size (size)}
    <Text {size}>{size}</Text>
  {/each}
</Specimen>

<Specimen title="Levels">
  {#each LEVELS as level (level)}
    <Text {level}>{level}</Text>
  {/each}
</Specimen>

<Specimen title="Tones">
  {#each TONES as tone (tone)}
    <Text {tone}>{tone}</Text>
  {/each}
</Specimen>

<Specimen title="Weights">
  {#each WEIGHTS as weight (weight)}
    <Text {weight}>{weight}</Text>
  {/each}
</Specimen>

<Specimen title="In a paragraph">
  <Text>
    A paragraph with <Text as="strong" level="strong">what matters</Text>, <Text
      as="em">an empty value</Text>, and <Text
      as="time"
      datetime="2030-05-12"
      tabular
    >
      12 May 2030
    </Text>.
  </Text>
</Specimen>

<Specimen title="Struck, or with its line breaks">
  <Text struck level="muted">Repaint the lighthouse</Text>
  <Text preserve>{"First line\nSecond line"}</Text>
</Specimen>

<Specimen title="Cut" stacked>
  <div class="w-72"><Text truncate title={LONG}>{LONG}</Text></div>
  <div class="w-72">
    <Text>
      Note: <Text as="span" truncate class="w-40" title={LONG}>{LONG}</Text>
    </Text>
  </div>
  <div class="w-72"><Text lines={2}>{LONG}</Text></div>
</Specimen>

<Specimen title="Alignments" stacked>
  <Text align="start">start</Text>
  <Text align="center">center</Text>
  <Text align="end">end</Text>
</Specimen>
