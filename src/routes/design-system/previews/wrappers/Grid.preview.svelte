<script lang="ts">
import Text from "#shared/ui/atoms/Text.svelte";
import Card from "#shared/ui/wrappers/Card.svelte";
import Grid from "#shared/ui/wrappers/Grid.svelte";
import Specimen from "../../Specimen.svelte";

const NAMES = ["Harbor", "Lighthouse", "Beacon", "Tide", "Anchor"];
const WIDTHS = ["sm", "md", "lg"] as const;
</script>

{#snippet cards()}
  {#each NAMES as name (name)}
    <Card padding="md"><Text>{name}</Text></Card>
  {/each}
{/snippet}

<Specimen title="Three columns" stacked>
  <Grid columns={3}>{@render cards()}</Grid>
</Specimen>

{#each WIDTHS as minColumn (minColumn)}
  <Specimen title="As many as there is room for: {minColumn}" stacked>
    <Grid {minColumn} gap="sm">{@render cards()}</Grid>
  </Specimen>
{/each}

<Specimen title="As many as there is room for, two at most" stacked>
  <Grid minColumn="sm" columns={2}>{@render cards()}</Grid>
</Specimen>
