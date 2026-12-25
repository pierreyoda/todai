<script lang="ts" module>
import type { PreviewKey } from "../../previews";

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to the rows and their actions" },
];
</script>

<script lang="ts">
  import Text from "#shared/ui/atoms/Text.svelte";
  import ListItem from "#shared/ui/molecules/ListItem.svelte";
  import List from "#shared/ui/organisms/List.svelte";
  import Specimen from "../../Specimen.svelte";

  const items = [
    { id: "1", name: "Paint the boat", day: "Monday" },
    { id: "2", name: "Repair the net", day: "Tuesday" },
    { id: "3", name: "Light the lamp", day: "Friday" },
  ];
</script>

{#snippet row({ name, day }: (typeof items)[number])}
  <ListItem title={name} trailing={day} href="#task" />
{/snippet}

<Specimen title="Plain" stacked>
  <List {items} item={row} label="Plain" />
</Specimen>
<Specimen title="Divided" stacked>
  <List {items} item={row} label="Divided" divided />
</Specimen>
<Specimen title="Framed" stacked>
  <List {items} item={row} label="Framed" framed />
  <List {items} item={row} label="Framed and divided" framed divided />
</Specimen>
<Specimen title="With a gap, ordered" stacked>
  <List {items} label="With a gap" gap="sm" ordered>
    {#snippet item({ name }, index)}
      <ListItem variant="card" title={name} leading={`${index + 1}`} />
    {/snippet}
  </List>
</Specimen>
<Specimen title="Empty" stacked>
  <List items={[]} item={row} empty="No tickets" />
  <List items={[]} item={row} framed>
    {#snippet empty()}<Text align="center" level="muted">No links yet</Text>{/snippet}
  </List>
</Specimen>
