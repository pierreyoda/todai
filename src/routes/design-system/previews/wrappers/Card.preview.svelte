<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Enter, Space", action: "Presses an interactive card" },
];
</script>

<script lang="ts">
  import { RGB_COLOR_PRESETS } from "#shared/ui/colorPresets.ts";
  import Button from "#shared/ui/atoms/Button.svelte";
  import Heading from "#shared/ui/atoms/Heading.svelte";
  import Pressable from "#shared/ui/atoms/Pressable.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Card from "#shared/ui/wrappers/Card.svelte";
  import Grid from "#shared/ui/wrappers/Grid.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

  const PADDINGS = ["sm", "md", "lg", "xl"] as const;
  const TONES = ["neutral", "accent", "warning", "danger"] as const;
  const CHANTIERS = [
    { name: "Harbor", color: null },
    { name: "Lighthouse", color: RGB_COLOR_PRESETS[13].color },
    { name: "Beacon", color: RGB_COLOR_PRESETS[8].color },
  ];
  let picked = $state<string | null>("Lighthouse");
  let opened = $state(0);
</script>

<Specimen title="Paddings">
  {#each PADDINGS as padding (padding)}
    <Card {padding}><Text>{padding}</Text></Card>
  {/each}
</Specimen>

<Specimen title="Tones">
  {#each TONES as tone (tone)}
    <Card {tone}><Text>{tone}</Text></Card>
  {/each}
</Specimen>

<Specimen title="Header and footer" stacked>
  <Card class="w-80" as="article">
    {#snippet header()}
      <Heading level={4}>Harbor</Heading>
    {/snippet}
    <Text>Everything that the boats need once they are in.</Text>
    {#snippet footer()}
      <Inline justify="end">
        <Button size="sm" variant="secondary">Open</Button>
      </Inline>
    {/snippet}
  </Card>
</Specimen>

<Specimen title="Interactive" stacked>
  <Grid columns={3}>
    {#each CHANTIERS as { name, color } (name)}
      <Card
        as="article"
        padding="md"
        interactive
        {color}
        selected={picked === name}
      >
        <Heading level={4}>
          <Pressable
            shape="bare"
            data-card-action
            aria-pressed={picked === name}
            onclick={() => (picked = picked === name ? null : name)}
          >
            {name}
          </Pressable>
        </Heading>
        <Inline class="relative self-start">
          <Button size="xs" variant="secondary" onclick={() => opened++}>
            Open {name}
          </Button>
        </Inline>
      </Card>
    {/each}
  </Grid>
  <Text role="status">{picked ?? "None"} picked, {opened} opened</Text>
</Specimen>

<Specimen title="States">
  <Card selected><Text>Selected</Text></Card>
  <Card variant="dashed"><Text>Dashed</Text></Card>
  <Card faded aria-hidden="true"><Text>Faded</Text></Card>
</Specimen>
