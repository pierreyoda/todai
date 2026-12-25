<script lang="ts">
import { PersonAvatar } from "#domains/people";
import { progressBar } from "#domains/planning";
import Avatar from "#shared/ui/atoms/Avatar.svelte";
import Dot from "#shared/ui/atoms/Dot.svelte";
import Link from "#shared/ui/atoms/Link.svelte";
import ProgressBar from "#shared/ui/atoms/ProgressBar.svelte";
import Text from "#shared/ui/atoms/Text.svelte";
import Table from "#shared/ui/organisms/Table.svelte";
import Stack from "#shared/ui/wrappers/Stack.svelte";
import { resolve } from "$app/paths";
import {
  type ChantierRow,
  type ChantiersById,
  chantierRows,
} from "../model/chantiers";
import type { RecapColumn } from "../model/types";
import { describeCounts, describeLeft, plural } from "../model/words";
import ShowMore from "./ShowMore.svelte";

/** Who does what at a glance: a row for each chantier, and a column for each person. */
type RecapGridProps = {
  columns: readonly RecapColumn[];
  chantiers: ChantiersById;
  onlyInProgress: boolean;
  /** How to call the people, by their ID. */
  names: ReadonlyMap<string, string>;
};
const { columns, chantiers, onlyInProgress, names }: RecapGridProps = $props();

const { rows, dismissed } = $derived(
  chantierRows(columns, chantiers, onlyInProgress),
);
let showsDismissed = $state(false);
</script>

{#snippet name({ chantier, people }: ChantierRow)}
  <div class="grid w-64 grid-cols-[--spacing(2)_minmax(0,1fr)] items-center gap-x-2.5">
    {#if chantier}
      <Dot color={chantier.color} />
      <Link
        tone="neutral"
        size="control"
        truncate
        class="justify-self-start"
        title={chantier.name}
        href={resolve("/(workspace)/chantiers/[id]", { id: chantier.id })}
      >
        {chantier.name}
      </Link>
    {:else}
      <Text as="span" size="control" level="strong" weight="medium" class="col-start-2">
        No chantier
      </Text>
    {/if}
    <Text as="span" size="small" level="muted" tabular class="col-start-2">
      {people > 0 ? plural(people, "person", "people") : "Nobody"}
    </Text>
  </div>
{/snippet}

<!-- The first column is that of the chantiers -->
{#snippet who(column: number)}
  {@const person = columns[column - 1]?.person}
  <Stack
    gap="xs"
    align="center"
    title={person?.name}
    data-person-id={person?.id}
  >
    {#if person}
      <PersonAvatar {person} size="md" />
    {:else}
      <Avatar name={null} size="md" />
    {/if}
    <Text as="span" size="small" weight="medium" truncate class="max-w-28">
      {person ? names.get(person.id) : "Nobody"}
    </Text>
  </Stack>
{/snippet}

{#snippet work({ chantier, cells }: ChantierRow, column: number)}
  {@const cell = cells[column - 1]}
  {#if cell}
    <Stack
      gap="xs"
      align="center"
      class="min-w-24"
      title={`${columns[column - 1]?.person?.name ?? "Nobody"}: ${describeCounts(cell.counts)}`}
    >
      <ProgressBar
        {...progressBar(cell.progress)}
        tone="neutral"
        color={chantier?.color}
        class="w-16"
      />
      <Text
        as="span"
        size="small"
        level={chantier?.isDismissed ? "muted" : "default"}
        tabular
      >
        {describeLeft(cell.counts)}
      </Text>
    </Stack>
  {:else}
    <Text as="span" level="muted" aria-hidden="true">·</Text>
  {/if}
{/snippet}

{#snippet dismissedToggle()}
  <ShowMore bind:open={showsDismissed} class="-ml-1.5">
    {showsDismissed ? "Hide" : "Show"}
    {plural(dismissed.length, "dismissed chantier")}
  </ShowMore>
{/snippet}

<Table
  label="Who does what"
  framed
  stickyColumn
  size="sm"
  {rows}
  rowKey={({ chantier }) => chantier?.id}
  groups={dismissed.length > 0
    ? [
        {
          id: "dismissed",
          header: dismissedToggle,
          rows: showsDismissed ? dismissed : [],
        },
      ]
    : []}
  empty="Nothing in progress"
  columns={[
    { id: "chantier", label: "Chantier", cell: name },
    ...columns.map(({ person }) => ({
      id: person?.id ?? "nobody",
      label: person?.name ?? "Nobody",
      header: who,
      align: "center" as const,
      cell: work,
    })),
  ]}
/>
