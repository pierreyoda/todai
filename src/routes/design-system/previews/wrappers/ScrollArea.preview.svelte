<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Arrows", action: "Scroll the area, if its content has no control" },
  { keys: "Tab", action: "Goes to the controls of its content, if any" },
];
</script>

<script lang="ts">
  import Button from "#shared/ui/atoms/Button.svelte";
  import Surface from "#shared/ui/atoms/Surface.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import ScrollArea from "#shared/ui/wrappers/ScrollArea.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

  const LINES = Array.from({ length: 20 }, (_, i) => i + 1);
</script>

{#snippet lines()}
  <Stack>
    {#each LINES as line (line)}
      <Text>Line {line}</Text>
    {/each}
  </Stack>
{/snippet}

<Specimen title="Vertical">
  <Surface>
    <ScrollArea label="Without a control" padding="md" class="h-40 w-48">
      {@render lines()}
    </ScrollArea>
  </Surface>
  <Surface>
    <ScrollArea label="Fading" fade padding="md" class="h-40 w-48">
      {@render lines()}
    </ScrollArea>
  </Surface>
  <Surface>
    <ScrollArea label="With controls" padding="md" class="h-40 w-48">
      <Stack align="start">
        {#each LINES as line (line)}
          <Button variant="secondary" size="xs">Button {line}</Button>
        {/each}
      </Stack>
    </ScrollArea>
  </Surface>
  <Surface>
    <ScrollArea label="Without anything to scroll" padding="md" class="h-40 w-48">
      <Text>A single line</Text>
    </ScrollArea>
  </Surface>
</Specimen>

<Specimen title="Horizontal" stacked>
  <Surface class="w-80">
    <ScrollArea label="Columns" axis="horizontal" fade padding="md">
      <Inline gap="xl">
        {#each LINES as line (line)}
          <Text class="flex-none">Column {line}</Text>
        {/each}
      </Inline>
    </ScrollArea>
  </Surface>
</Specimen>

<Specimen title="Both" stacked>
  <Surface class="w-80">
    <ScrollArea label="Board" axis="both" fade padding="md" class="h-40">
      {#each LINES as line (line)}
        <Inline gap="xl">
          {#each LINES as column (column)}
            <Text class="flex-none">Cell {line}.{column}</Text>
          {/each}
        </Inline>
      {/each}
    </ScrollArea>
  </Surface>
</Specimen>
