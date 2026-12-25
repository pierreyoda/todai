<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLTableAttributes } from "svelte/elements";
import type { Content } from "../props";
import type { TableSort } from "./tableSort";

type ColumnTitle = {
  label: string;
  /** Keeps the label for screen readers only. */
  hideLabel?: boolean;
  /** In place of the label, e.g. a person. `column` is its position. */
  header?: Snippet<[column: number]>;
};

export type TableColumn<Row> = ColumnTitle & {
  align?: "start" | "center" | "end";
  /** Lets the user sort the rows by this column, through its title: compares two of them. */
  compare?: (a: Row, b: Row) => number;
  /** The same, for rows that their parent sorts, once `sort` changes. */
  sortable?: boolean;
} & (
    | {
        /** Displays `row[key]`, or `cell` if given. */
        key: keyof Row;
        /** `column` is its position, for those that share a cell. */
        cell?: Snippet<[row: Row, column: number]>;
      }
    | {
        /** Not tied to a property of the row (e.g. actions), so `cell` is required. */
        id: string;
        cell: Snippet<[row: Row, column: number]>;
      }
  );

/** Rows set apart from the others. */
export type TableGroup<Row> = {
  id: string;
  /** Before them, on their whole width: e.g. a button that shows or hides them. */
  header: Snippet;
  rows: readonly Row[];
};

/** The native attributes go to the table itself. */
export type TableProps<Row> = Omit<
  HTMLTableAttributes,
  "class" | "style" | "children"
> & {
  /** The first one names its row. */
  columns: readonly TableColumn<Row>[];
  rows: readonly Row[];
  /** What identifies a row: one of its properties, or what's made of it. */
  rowKey: keyof Row | ((row: Row) => unknown);
  /** Its name for screen readers. */
  label?: string;
  /** Under the rows, e.g. those that matter less. */
  groups?: readonly TableGroup<Row>[];
  /** Shown without rows nor groups. */
  empty?: Content;
  /** Under the rows, on their whole width: e.g. a button showing more of them. */
  footer?: Snippet;
  /** Bindable: how the rows are sorted. In the order of `rows` without it. */
  sort?: TableSort | null;
  /** Keeps the titles in view while the rows scroll. */
  stickyHeader?: boolean;
  /** Keeps the first column in view while the others scroll. */
  stickyColumn?: boolean;
  /** Puts it in a box where it scrolls, as tall as its parent allows. */
  framed?: boolean;
  /** What it's on: what stays in view is opaque, in this color. */
  surface?: "page" | "raised";
  /** Its padding. */
  size?: "sm" | "md";
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts" generics="Row extends object">
  import Icon from "../atoms/Icon.svelte";
  import IconArrowRight from "../icons/IconArrowRight.svelte";
  import ScrollArea from "../wrappers/ScrollArea.svelte";
  import { nextSort, sortRows } from "./tableSort";

  let {
    columns,
    rows,
    rowKey,
    label,
    groups = [],
    empty = "Nothing to show.",
    footer,
    sort = $bindable(null),
    stickyHeader = true,
    stickyColumn = false,
    framed = false,
    surface = "page",
    size = "md",
    class: extraClass,
    ...rest
  }: TableProps<Row> = $props();

  const columnId = (column: TableColumn<Row>): string =>
    "key" in column ? String(column.key) : column.id;
  const keyOf = (row: Row) =>
    typeof rowKey === "function" ? rowKey(row) : row[rowKey];

  const sorted = $derived.by(() => {
    const compare = columns.find(
      (column) => columnId(column) === sort?.column,
    )?.compare;
    const direction = sort?.direction;
    return (rows: readonly Row[]) =>
      direction && compare ? sortRows(rows, compare, direction) : rows;
  });
  const directionOf = (column: TableColumn<Row>) =>
    sort?.column === columnId(column) ? sort.direction : undefined;
</script>

{#snippet content(value: Content)}
  {#if typeof value === "string"}{value}{:else}{@render value()}{/if}
{/snippet}

{#snippet title({ header, hideLabel, label }: ColumnTitle, index: number)}
  {#if header}
    {@render header(index)}
  {:else}
    <span class={[hideLabel && "hidden-label"]}>{label}</span>
  {/if}
{/snippet}

{#snippet line(row: Row)}
  <tr class="row">
    {#each columns as column, index (columnId(column))}
      <svelte:element
        this={index === 0 ? "th" : "td"}
        scope={index === 0 ? "row" : undefined}
        class={["cell", column.align]}
      >
        {#if column.cell}
          {@render column.cell(row, index)}
        {:else if "key" in column}
          {row[column.key]}
        {/if}
      </svelte:element>
    {/each}
  </tr>
{/snippet}

{#snippet table()}
  <table
    aria-label={label}
    {...rest}
    class={[
      `on-${surface}`,
      `size-${size}`,
      stickyHeader && "sticky-header",
      stickyColumn && "sticky-column",
      !framed && extraClass,
    ]}
  >
    <thead>
      <tr>
        {#each columns as column, index (columnId(column))}
          {@const direction = directionOf(column)}
          {@const sortable = column.sortable || column.compare}
          <th
            scope="col"
            class={[column.align, column.header && "custom"]}
            aria-sort={sortable ? (direction ?? "none") : undefined}
          >
            {#if sortable}
              <button
                type="button"
                class={["sort", direction]}
                onclick={() => (sort = nextSort(sort, columnId(column)))}
              >
                {@render title(column, index)}
                <span class="arrow"><Icon icon={IconArrowRight} size="xs" /></span>
              </button>
            {:else}
              {@render title(column, index)}
            {/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each sorted(rows) as row (keyOf(row))}
        {@render line(row)}
      {:else}
        {#if groups.length === 0}
          <tr>
            <td class="empty" colspan={columns.length}>{@render content(empty)}</td>
          </tr>
        {/if}
      {/each}
    </tbody>
    {#each groups as group (group.id)}
      <tbody>
        <tr>
          <td class="group" colspan={columns.length}>
            <div class="whole-width">{@render group.header()}</div>
          </td>
        </tr>
        {#each sorted(group.rows) as row (keyOf(row))}
          {@render line(row)}
        {/each}
      </tbody>
    {/each}
    {#if footer}
      <tfoot>
        <tr>
          <td colspan={columns.length}>
            <div class="whole-width">{@render footer()}</div>
          </td>
        </tr>
      </tfoot>
    {/if}
  </table>
{/snippet}

{#if framed}
  <div class={["frame", extraClass]}>
    <ScrollArea axis="both" {label} contained>{@render table()}</ScrollArea>
  </div>
{:else}
  {@render table()}
{/if}

<style lang="postcss">
  @reference "../theme.css";

  .frame {
    @apply flex min-h-0 min-w-0 flex-col overflow-hidden rounded-xl border border-line;
  }

  table {
    /* Separate borders, so that the header keeps its own while sticking */
    @apply w-full border-separate border-spacing-0 text-left text-body text-content;
  }

  .on-page {
    --table-surface: var(--color-surface-page);
  }
  .on-raised {
    --table-surface: var(--color-surface-raised);
  }

  thead th {
    @apply border-b border-line text-caption font-semibold tracking-wider whitespace-nowrap text-content-muted uppercase;
  }

  thead .custom {
    @apply tracking-normal normal-case;
  }

  .cell {
    /* Aligned digits, for dates and amounts */
    @apply border-b border-line-subtle font-normal tabular-nums;
    @apply transition-colors duration-fast;
  }
  .cell:is(th) {
    @apply font-medium text-content-strong;
  }

  .size-sm {
    th,
    td {
      @apply px-2 py-2;
      &:first-child {
        @apply pl-3;
      }
      &:last-child {
        @apply pr-3;
      }
    }
  }
  .size-md {
    thead th {
      @apply px-4 py-3;
    }
    .cell,
    .group,
    tfoot td {
      @apply px-4 py-2.5;
    }
  }

  th,
  td {
    &.center {
      @apply text-center;
    }
    &.end {
      @apply text-right;
    }
  }

  tbody:last-child > tr:last-child > * {
    @apply border-b-0;
  }

  .row:hover > .cell {
    @apply bg-fill;
  }

  /* Sticks to the top of what scrolls, opaque so that the rows go under it */
  .sticky-header thead th {
    @apply sticky top-0 z-raised;
    background-color: var(--table-surface);
  }

  .sticky-column {
    tr > th:first-child {
      @apply sticky left-0 z-1 border-r border-line;
      background-color: var(--table-surface);
    }
    /* Above both */
    thead th:first-child {
      @apply z-floating;
    }
    /* Over its opaque background, rather than in place of it */
    tbody th::before {
      @apply absolute inset-0 -z-1 content-[""];
      @apply transition-colors duration-fast;
    }
    .row:hover > th {
      background-color: var(--table-surface);
      &::before {
        @apply bg-fill;
      }
    }
  }

  .hidden-label {
    @apply sr-only;
  }

  .sort {
    /* Its padding is that of its title */
    @apply -mx-1.5 -my-1 inline-flex min-h-6 cursor-pointer items-center gap-1 rounded-md px-1.5 focus-ring;
    letter-spacing: inherit;
    text-transform: inherit;
    @apply transition-colors duration-fast hover:bg-fill-strong hover:text-content-strong;
    &:is(.ascending, .descending) {
      @apply text-content-strong;
    }
  }
  /* So that the titles stay aligned with their values */
  .end > .sort {
    @apply flex-row-reverse;
  }
  .arrow {
    @apply inline-flex -rotate-90 opacity-0;
    @apply transition duration-fast;
    .sort:is(:hover, :focus-visible) & {
      @apply opacity-60;
    }
    .sort:is(.ascending, .descending) & {
      @apply opacity-100;
    }
    .descending & {
      @apply rotate-90;
    }
  }

  .empty {
    @apply px-4 py-8 text-center text-content-muted;
  }

  .group {
    @apply border-b border-line-subtle;
  }
  /* In view while the columns scroll */
  .whole-width {
    @apply sticky left-3 inline-block max-w-full;
  }
</style>
