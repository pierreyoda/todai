<script lang="ts" module>
import type { ChartTableRow } from "#shared/ui/organisms/charts/ChartTable.svelte";

/** The same numbers as in a chart. */
export type ChartNumbers = {
  columns: string[];
  rows: ChartTableRow[];
  textColumns?: number;
};
</script>

<script lang="ts">
  import type { Snippet } from "svelte";
  import type { ClassValue } from "svelte/elements";
  import Heading from "#shared/ui/atoms/Heading.svelte";
  import IconButton from "#shared/ui/atoms/IconButton.svelte";
  import Text from "#shared/ui/atoms/Text.svelte";
  import IconTableCells from "#shared/ui/icons/IconTableCells.svelte";
  import ChartTable from "#shared/ui/organisms/charts/ChartTable.svelte";
  import Card from "#shared/ui/wrappers/Card.svelte";
  import Inline from "#shared/ui/wrappers/Inline.svelte";
  import Stack from "#shared/ui/wrappers/Stack.svelte";

  /** A chart with what it tells in words, or its numbers as a table once the user asks for them. */
  type ChartCardProps = {
    title: string;
    /** What matters in it, in a sentence. */
    summary: string;
    /** What else to know, one after the other: those that are `null` are left out. */
    notes?: readonly (string | null)[];
    /** Without it, there's no chart either: the card is then only as tall as its words. */
    numbers: ChartNumbers | null;
    class?: ClassValue;
    children: Snippet;
  };
  const {
    title,
    summary,
    notes = [],
    numbers,
    class: extraClass,
    children,
  }: ChartCardProps = $props();

  let isTable = $state(false);
  const shownNotes = $derived(notes.filter((note) => note !== null));
  const id = $props.id();
</script>

<Card as="section" aria-labelledby={id} gap="lg" class={["min-w-0", !numbers && "self-start", extraClass]}>
  <Inline align="start" justify="between">
    <Stack gap="xs" class="min-w-0">
      <Heading level={2} size="caption" {id}>{title}</Heading>
      <Heading level={3} size="title">{summary}</Heading>
      {#each shownNotes as note (note)}
        <Text size="small" level="muted">{note}</Text>
      {/each}
    </Stack>
    {#if numbers}
      <IconButton
        icon={IconTableCells}
        label="Show as a table"
        size="sm"
        pressed={isTable}
        onclick={() => (isTable = !isTable)}
      />
    {/if}
  </Inline>
  {#if numbers}
    {#if isTable}
      <ChartTable label={title} {...numbers} />
    {:else}
      {@render children()}
    {/if}
  {/if}
</Card>
