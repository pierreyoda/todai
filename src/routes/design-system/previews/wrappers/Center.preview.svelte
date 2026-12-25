<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Center from "#shared/ui/wrappers/Center.svelte";
import Specimen from "../../Specimen.svelte";

const AXES = ["both", "horizontal", "vertical"] as const;
</script>

<Specimen title="Axes">
  {#each AXES as axis (axis)}
    <Surface class="flex h-40 w-64">
      <Center {axis} fill>
        <Heading level={4}>Nothing here</Heading>
        <Text level="muted">{axis}</Text>
      </Center>
    </Surface>
  {/each}
</Specimen>
