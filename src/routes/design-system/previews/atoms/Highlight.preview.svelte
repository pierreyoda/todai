<script lang="ts">
import Highlight from "#shared/ui/atoms/Highlight.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Specimen from "../../Specimen.svelte";

const PARTS = [
  { text: "Repaint the ", match: false },
  { text: "lighthouse", match: true },
  { text: " before summer", match: false },
];
</script>

<Specimen title="A query" stacked>
  <Text level="strong">
    <Highlight text="Réunion about the light of the lighthouse" query="light reunion" />
  </Text>
  <Text><Highlight text="Nothing matches here" query="harbor" /></Text>
</Specimen>

<Specimen title="Parts already found, on each level" stacked>
  <Text level="strong"><Highlight parts={PARTS} /></Text>
  <Text level="muted" struck><Highlight parts={PARTS} /></Text>
  <div class="w-40"><Text size="small" level="muted" truncate><Highlight parts={PARTS} /></Text></div>
</Specimen>
