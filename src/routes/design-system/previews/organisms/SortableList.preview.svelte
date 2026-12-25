<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Space", action: "Takes the row of the handle, then drops it" },
  { keys: "Up, Down", action: "Move the taken row" },
  { keys: "Escape", action: "Puts it back" },
  { keys: "Alt+Up, Alt+Down", action: "Move the row by one place at once" },
];
</script>

<script lang="ts">
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import Chip from "#shared/ui/molecules/Chip.svelte";
  import ListItem from "#shared/ui/molecules/ListItem.svelte";
  import SortableList from "#shared/ui/organisms/SortableList.svelte";
  import type { Hue } from "#shared/ui/props.ts";
  import Specimen from "../../Specimen.svelte";

  type Status = { id: string; name: string; hue: Hue };
  let statuses = $state.raw<Status[]>([
    { id: "todo", name: "To do", hue: "gray" },
    { id: "doing", name: "In progress", hue: "blue" },
    { id: "review", name: "In review", hue: "purple" },
    { id: "done", name: "Done", hue: "green" },
  ]);
  let places = $state.raw(
    ["Harbor", "Lighthouse", "Pier", "Beacon"].map((name) => ({
      id: name,
      name,
    })),
  );
</script>

<Specimen title="With handles" stacked>
  <SortableList
    items={statuses}
    itemTitle={({ name }) => name}
    onReorder={({ items }) => (statuses = items)}
    label="Statuses"
    gap="xs"
  >
    {#snippet item(status, { handle, dragged })}
      <ListItem as="div" title={status.name} variant="card" {handle} {dragged}>
        {#snippet leading()}<Dot hue={status.hue} />{/snippet}
      </ListItem>
    {/snippet}
  </SortableList>
  <Text size="small" level="muted" role="note">
    Order: {statuses.map(({ name }) => name).join(", ")}
  </Text>
</Specimen>

<Specimen title="In a row, dragged by any part" stacked>
  <SortableList
    items={places}
    itemTitle={({ name }) => name}
    onReorder={({ items }) => (places = items)}
    label="Places"
    orientation="horizontal"
    handle={false}
    gap="sm"
  >
    {#snippet item(place)}
      <Chip
        label={place.name}
        onRemove={() => (places = places.filter((other) => other !== place))}
      />
    {/snippet}
  </SortableList>
</Specimen>

<Specimen title="Disabled, e.g. while filtered" stacked>
  <SortableList
    items={statuses}
    itemTitle={({ name }) => name}
    onReorder={() => {}}
    label="Statuses, filtered"
    divided
    framed
    disabled
  >
    {#snippet item(status, { handle })}
      <ListItem as="div" title={status.name} {handle} handleRoom />
    {/snippet}
  </SortableList>
</Specimen>

<Specimen title="Empty" stacked>
  <SortableList
    items={[]}
    item={nothing}
    itemTitle={() => ""}
    onReorder={() => {}}
    empty="No statuses"
  />
</Specimen>
{#snippet nothing()}{/snippet}
