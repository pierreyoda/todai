<script lang="ts" module>
export type ChartTableRow = {
  key: string;
  /** In words, for each column: the first one names it. */
  cells: readonly string[];
};
</script>

<script lang="ts">
  import type { ClassValue } from "svelte/elements";
  import ScrollArea from "../../wrappers/ScrollArea.svelte";
  import Table, { type TableColumn } from "../Table.svelte";

  /** What a chart shows, in a table: in place of the chart. */
  type ChartTableProps = {
    /** What it's about, for screen readers. */
    label: string;
    columns: readonly string[];
    rows: readonly ChartTableRow[];
    /** The columns of numbers are aligned on their end: all but the first one by default. */
    textColumns?: number;
    /** For its placement only. */
    class?: ClassValue;
  };
  const {
    label,
    columns,
    rows,
    textColumns = 1,
    class: extraClass,
  }: ChartTableProps = $props();

  const shown = $derived(
    columns.map(
      (title, index): TableColumn<ChartTableRow> => ({
        id: String(index),
        label: title,
        cell: text,
        align: index < textColumns ? "start" : "end",
      }),
    ),
  );
</script>

{#snippet text(row: ChartTableRow, column: number)}{row.cells[column]}{/snippet}

<div class={["table", extraClass]}>
  <ScrollArea axis="both" {label} contained>
    <Table {label} columns={shown} {rows} rowKey="key" size="sm" stickyHeader={false} />
  </ScrollArea>
</div>

<style lang="postcss">
  @reference "../../theme.css";

  /* A long one scrolls, rather than making its card much taller than its chart */
  .table {
    @apply flex max-h-80 min-w-0 flex-col;
  }
</style>
