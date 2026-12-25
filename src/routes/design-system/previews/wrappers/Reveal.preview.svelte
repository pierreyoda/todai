<script lang="ts">
import Button from "#shared/ui/atoms/Button.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Reveal from "#shared/ui/wrappers/Reveal.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import Specimen from "../../Specimen.svelte";

const EFFECTS = ["fade", "slide", "scale"] as const;
let show = $state(true);
</script>

<Specimen title="Effects" stacked>
  <Button
    variant="secondary"
    size="sm"
    class="self-start"
    onclick={() => (show = !show)}
  >
    {show ? "Hide" : "Show"}
  </Button>
  {#each EFFECTS as effect (effect)}
    <Stack gap="none">
      <Reveal {show} {effect}>
        <Card padding="md"><Text>{effect}</Text></Card>
      </Reveal>
    </Stack>
  {/each}
</Specimen>
