<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space", action: "Takes the element, then drops it" },
  { keys: "Arrows", action: "Go from a place to another" },
  { keys: "Escape", action: "Puts it back" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import ListItem from "#shared/ui/molecules/ListItem.svelte";
  import Draggable from "#shared/ui/wrappers/Draggable.svelte";
  import DropZone from "#shared/ui/wrappers/DropZone.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Specimen from "../../Specimen.svelte";

  const AREAS = ["Harbor", "Lighthouse"] as const;
  let places = $state<Record<string, string>>({
    "Paint the door": "Harbor",
    "Oil the hinges": "Harbor",
    "Clean the lamp": "Lighthouse",
  });
  const titles = $derived(Object.keys(places));
</script>

{#snippet area(name: string, handle: boolean)}
  <DropZone
    label={name}
    accepts={handle ? "with-handles" : "without-handles"}
    onDrop={({ id }) => (places[id] = name)}
    class="w-64"
  >
    <Text size="small" level="muted">{name}</Text>
    {#each titles.filter((title) => places[title] === name) as title (title)}
      <Draggable
        item={{ id: title, title }}
        group={handle ? "with-handles" : "without-handles"}
        {handle}
      >
        {#snippet children({ dragged, handle })}
          <ListItem as="div" {title} {dragged} {handle} variant="card" />
        {/snippet}
      </Draggable>
    {/each}
  </DropZone>
{/snippet}

<Specimen title="By any part">
  <Inline align="stretch" gap="md">
    {#each AREAS as name (name)}{@render area(name, false)}{/each}
  </Inline>
</Specimen>

<Specimen title="By a handle">
  <Inline align="stretch" gap="md">
    {#each AREAS as name (name)}{@render area(name, true)}{/each}
  </Inline>
</Specimen>

<Specimen title="Disabled">
  <Draggable item={{ id: "fixed", title: "Fixed" }} group="none" disabled>
    {#snippet children({ dragged })}
      <ListItem as="div" title="Can't be moved" {dragged} variant="card" />
    {/snippet}
  </Draggable>
</Specimen>
