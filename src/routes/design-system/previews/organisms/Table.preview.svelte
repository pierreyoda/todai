<script lang="ts" module>
import type { PreviewKey } from "../../previews";

type Boat = { id: string; name: string; type: string; length: number };

export const keys: PreviewKey[] = [
  { keys: "Tab", action: "Goes to the titles that sort, then to the actions" },
  { keys: "Enter, Space", action: "Sorts by a column, then the other way" },
  { keys: "Arrows", action: "Scroll the table, if it has no control" },
];
</script>

<script lang="ts">
  import Avatar from "#shared/ui/atoms/Avatar.svelte";
  import Button from "#shared/ui/atoms/Button.svelte";
  import Dot from "#shared/ui/atoms/Dot.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Link from "#shared/ui/atoms/Link.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconTrash from "#shared/ui/icons/IconTrash.svelte";
  import Table from "#shared/ui/organisms/Table.svelte";
  import type { TableSort } from "#shared/ui/organisms/tableSort.ts";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";
  import Specimen from "../../Specimen.svelte";

    const boats: Boat[] = [
    { id: "1", name: "Seagull", type: "Sail", length: 12 },
    { id: "2", name: "Albatross", type: "Motor", length: 9 },
    { id: "3", name: "Heron", type: "Sail", length: 21 },
  ];
  const gone: Boat[] = [{ id: "4", name: "Pelican", type: "Motor", length: 7 }];
  let showsGone = $state(true);
  let sort = $state<TableSort | null>({
    column: "name",
    direction: "ascending",
  });
  const PEOPLE = ["Ada", "Basil", "Cleo", "Dora", "Emil", "Fern", "Gus", "Hana"];
  const places = Array.from({ length: 12 }, (_, index) => ({
    id: index,
    name: index % 2 ? `Harbor ${index}` : `Lighthouse ${index}`,
  }));
</script>

{#snippet length({ length }: Boat)}{length} m{/snippet}
{#snippet actions({ name }: Boat)}
  <IconButton icon={IconTrash} variant="danger" label={`Remove ${name}`} />
{/snippet}

<Specimen title="Sorted by its titles" stacked>
  <Table
    label="Boats"
    framed
    rows={boats}
    rowKey="id"
    bind:sort
    columns={[
      { key: "name", label: "Name", compare: (a, b) => a.name.localeCompare(b.name) },
      { key: "type", label: "Type" },
      { key: "length", label: "Length", align: "end", cell: length, compare: (a, b) => a.length - b.length },
      { id: "actions", label: "Actions", hideLabel: true, align: "end", cell: actions },
    ]}
  />
</Specimen>

<Specimen title="Header and first column in view" stacked>
  <Table
    label="Who does what"
    framed
    stickyColumn
    size="sm"
    class="max-h-72 max-w-2xl"
    rows={places}
    rowKey={({ id }) => id}
    columns={[
      { key: "name", label: "Place", cell: place },
      ...PEOPLE.map((name) => ({
        id: name,
        label: name,
        header: person,
        align: "center" as const,
        cell: work,
      })),
    ]}
  >
    {#snippet footer()}
      <Button variant="ghost" size="xs">Show 2 hidden places</Button>
    {/snippet}
  </Table>
</Specimen>
{#snippet person()}
  <Stack gap="xs" align="center" class="w-24">
    <Avatar name="Ada" size="sm" />
    <Text as="span" size="small">Someone</Text>
  </Stack>
{/snippet}
{#snippet place({ name }: (typeof places)[number])}
  <Inline class="w-48">
    <Dot tone="info" />
    <Link href="#place" tone="neutral" truncate>{name}</Link>
  </Inline>
{/snippet}
{#snippet work({ id }: (typeof places)[number])}
  <Text as="span" size="small">{id + 1} left</Text>
{/snippet}

<Specimen title="With a group of rows" stacked>
  <Table
    label="Boats, and those that left"
    framed
    rows={boats}
    rowKey="id"
    columns={[{ key: "name", label: "Name" }, { key: "type", label: "Type" }]}
    groups={[{ id: "gone", header: goneToggle, rows: showsGone ? gone : [] }]}
  />
</Specimen>
{#snippet goneToggle()}
  <Button
    variant="ghost"
    size="xs"
    aria-expanded={showsGone}
    onclick={() => (showsGone = !showsGone)}
  >
    {showsGone ? "Hide" : "Show"} the boat that left
  </Button>
{/snippet}

<Specimen title="Without a control: the arrows scroll it" stacked>
  <Table
    label="Many places"
    framed
    class="h-40"
    rows={places}
    rowKey="id"
    columns={[{ key: "name", label: "Place" }]}
  />
</Specimen>

<Specimen title="Empty" stacked>
  <Table label="Nothing" framed rows={[]} rowKey="id" columns={[{ key: "id", label: "Name" }]} />
</Specimen>
