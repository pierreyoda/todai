<script lang="ts">
import Heading from "#shared/ui/atoms/Heading.svelte";
import Surface from "#shared/ui/atoms/Surface.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import Sticky from "#shared/ui/wrappers/Sticky.svelte";
import Specimen from "../../Specimen.svelte";

const LINES = Array.from({ length: 12 }, (_, i) => i + 1);
const SURFACES = ["page", "panel", "raised"] as const;
</script>

<Specimen title="Edges and surfaces">
  {#each SURFACES as surface (surface)}
    <Surface>
      <ScrollArea label="On {surface}" class="h-40 w-56">
        <Sticky {surface}>
          <Heading level={4} class="mx-3">On {surface}</Heading>
        </Sticky>
        <Stack class="mx-3">
          {#each LINES as line (line)}
            <Text>Line {line}</Text>
          {/each}
        </Stack>
        <Sticky {surface} edge="bottom">
          <Text level="muted" class="mx-3">At the bottom</Text>
        </Sticky>
      </ScrollArea>
    </Surface>
  {/each}
</Specimen>
