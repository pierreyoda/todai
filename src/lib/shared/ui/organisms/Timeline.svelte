<script lang="ts" module>
import type { Snippet } from "svelte";
import type { ClassValue, HTMLAttributes } from "svelte/elements";

export type TimelineColumn = { id: string; label: string };
export type TimelineRow = { id: string; label: string };

export type TimelineProps<Row extends TimelineRow> = Omit<
  HTMLAttributes<HTMLElement>,
  "class" | "style" | "children"
> & {
  /** What it shows, for screen readers. */
  label: string;
  /** Its units of time, from the first to the last: the places of its bars are numbers of columns from its start. */
  columns: readonly TimelineColumn[];
  rows: readonly Row[];
  /** The content of a row: some `TimelineBar` and `TimelineMarker`. */
  row: Snippet<[row: Row]>;
  /** How wide a column is. */
  scale?: "day" | "week" | "month";
  /** Where the current day is, in columns: a line on all the rows. */
  today?: number;
  todayLabel?: string;
  /** For its placement only. */
  class?: ClassValue;
};
</script>

<script lang="ts" generics="Row extends TimelineRow">
  import Text from "../atoms/Text.svelte";
  import { rovingFocus } from "../behaviors/rovingFocus";
  import TimelineMarker from "./TimelineMarker.svelte";
  import { setTimeline } from "./timeline";

  /** The grid of a Gantt chart. The arrows move between its tasks. */
  const {
    label,
    columns,
    rows,
    row: content,
    scale = "week",
    today,
    todayLabel = "Today",
    class: extraClass,
    ...rest
  }: TimelineProps<Row> = $props();

  setTimeline({
    get count() {
      return columns.length;
    },
  });
</script>

<section
  aria-label={label}
  {...rest}
  class={["timeline", scale, extraClass]}
  style:--columns={columns.length}
  {@attach rovingFocus({
    items: "[data-timeline-bar]",
    orientation: "both",
    loop: false,
  })}
>
  <div class="line head" aria-hidden="true">
    <div class="name"></div>
    <div class="track">
      {#each columns as column (column.id)}
        <Text as="span" size="caption" level="muted" align="center" truncate>
          {column.label}
        </Text>
      {/each}
    </div>
  </div>
  <ul>
    {#each rows as row (row.id)}
      <li class="line">
        <div class="name">
          <Text as="span" size="small" level="strong" truncate title={row.label}>
            {row.label}
          </Text>
        </div>
        <div class="track lined">{@render content(row)}</div>
      </li>
    {/each}
  </ul>
  {#if today !== undefined}
    <div class="line over">
      <div class="track"><TimelineMarker at={today} label={todayLabel} line /></div>
    </div>
  {/if}
</section>

<style lang="postcss">
  @reference "../theme.css";

  .timeline {
    @apply relative overflow-x-auto rounded-xl border border-line bg-fill-subtle;
    --name-width: --spacing(40);
  }
  .day {
    --column-width: --spacing(8);
  }
  .week {
    --column-width: --spacing(20);
  }
  .month {
    --column-width: --spacing(32);
  }

  .line {
    @apply grid min-w-max border-b border-line-subtle;
    grid-template-columns: var(--name-width) 1fr;
  }
  li:last-child {
    @apply border-b-0;
  }

  .name {
    @apply flex min-w-0 items-center px-3;
  }

  .track {
    @apply relative grid min-h-9 items-center;
    min-width: calc(var(--columns) * var(--column-width));
    grid-template-columns: repeat(var(--columns), minmax(0, 1fr));
  }
  .head .track {
    @apply min-h-8;
  }
  .lined {
    background: repeating-linear-gradient(
      to right,
      var(--color-line-subtle) 0 1px,
      transparent 1px calc(100% / var(--columns))
    );
  }

  /* On all the rows under the titles, without getting their presses */
  .over {
    @apply pointer-events-none absolute inset-x-0 top-8 bottom-0 border-b-0;
    .track {
      @apply col-start-2;
    }
  }
</style>
