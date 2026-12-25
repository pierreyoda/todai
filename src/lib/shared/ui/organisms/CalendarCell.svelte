<script lang="ts" module>
import type { Tone } from "../props";

/** Something that a day has: its label is for screen readers. */
export type CalendarMark = { label: string; tone?: Tone; color?: string };
</script>

<script lang="ts">
  import { colorOf } from "../props";

  /** One day of a `Calendar`: a cell of its table. */
  type CalendarCellProps = {
    id: string;
    number: number;
    /** Its full name for screen readers. */
    label: string;
    today?: boolean;
    selected?: boolean;
    /** Of another month. */
    outside?: boolean;
    /** Between the ends of a range, or one of them: `rangeEdge` tells which. */
    inRange?: boolean;
    rangeEdge?: "start" | "end" | "both";
    /** Can't be selected: the keys still go through it. */
    disabled?: boolean;
    marks?: readonly CalendarMark[];
    /** Whether Tab enters the calendar on it. */
    focusable?: boolean;
    /** Takes the focus once its popover is shown. */
    autofocus?: boolean;
    onclick: () => void;
  };
  const {
    id,
    number,
    label,
    today = false,
    selected = false,
    outside = false,
    inRange = false,
    rangeEdge,
    disabled = false,
    marks = [],
    focusable = false,
    autofocus = false,
    onclick,
  }: CalendarCellProps = $props();

  const MAX_MARKS = 3;
  const name = $derived([label, ...marks.map((mark) => mark.label)].join(", "));
</script>

<td
  role="gridcell"
  aria-selected={selected || inRange}
  class={[inRange && "in-range", rangeEdge && `edge-${rangeEdge}`]}
>
  <!-- svelte-ignore a11y_autofocus: in a panel that the user just opened, as a date picker has to -->
  <button
    type="button"
    data-day={id}
    tabindex={focusable ? 0 : -1}
    aria-label={name}
    aria-current={today ? "date" : undefined}
    aria-disabled={disabled || undefined}
    {autofocus}
    class={[
      outside && "outside",
      today && "today",
      selected && "selected",
    ]}
    onclick={() => {
      if (!disabled) onclick();
    }}
  >
    {number}
    {#if marks.length > 0}
      <span class="marks">
        {#each marks.slice(0, MAX_MARKS) as mark, index (index)}
          <span class="mark" style:background-color={colorOf(mark)}></span>
        {/each}
      </span>
    {/if}
  </button>
</td>

<style lang="postcss">
  @reference "../theme.css";

  td {
    @apply p-0.5;
    /* The ends of each week are those of its part of the range too */
    &.in-range {
      @apply bg-accent/10 first:rounded-l-lg last:rounded-r-lg;
    }
    &.edge-start,
    &.edge-both {
      @apply rounded-l-lg;
    }
    &.edge-end,
    &.edge-both {
      @apply rounded-r-lg;
    }
  }

  button {
    @apply relative mx-auto flex size-9 cursor-pointer items-center justify-center rounded-lg focus-ring;
    @apply text-body text-content tabular-nums;
    @apply transition-colors duration-fast hover:bg-fill-strong;
  }

  .outside {
    @apply text-content-muted;
  }
  .today {
    @apply font-semibold text-accent inset-ring inset-ring-line-strong;
    /* On another background than the page, the accent isn't readable enough */
    &:hover,
    .in-range & {
      @apply text-content-strong;
    }
  }
  .selected,
  .in-range .selected {
    @apply bg-accent-solid font-semibold text-content-on-solid;
    &:hover {
      @apply bg-accent-solid-hover text-content-on-solid;
    }
    /* Forced colors mode: backgrounds are dropped */
    @apply forced-colors:outline;
  }
  button[aria-disabled="true"] {
    @apply cursor-not-allowed opacity-50 hover:bg-transparent;
  }

  .marks {
    @apply absolute inset-x-0 bottom-1 flex justify-center gap-0.5;
  }
  .mark {
    @apply size-1 rounded-full;
    /* On the color of the selection, theirs can't be seen */
    .selected & {
      @apply outline outline-content-on-solid;
    }
  }
</style>
