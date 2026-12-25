<script lang="ts" module>
import type { ClassValue, HTMLAttributes } from "svelte/elements";
import type { CalendarMark } from "./CalendarCell.svelte";
import type {
  CalendarDay,
  CalendarMove,
  CalendarWeekday,
  DayLimits,
  DayRange,
} from "./calendar";

/** It only knows ids and labels: its parent, who knows the dates, moves `focused` and gives the weeks of its month. */
export type CalendarProps = Omit<
  HTMLAttributes<HTMLDivElement>,
  "class" | "style" | "title"
> &
  DayLimits & {
    /** The names of the days of the week, in the order of `weeks`. */
    weekdays: readonly CalendarWeekday[];
    /** One month, in full weeks. */
    weeks: readonly (readonly CalendarDay[])[];
    /** The name of the month. */
    title: string;
    /** The id of the day where Tab enters, among `weeks`. */
    focused: string;
    /** A key asks to go so far from `focused`: which then receives the focus. */
    onMove: (by: CalendarMove) => void;
    onSelect: (id: string) => void;
    /** Shows the previous month: there is none without it. */
    onPrevious?: () => void;
    onNext?: () => void;
    selected?: string | null;
    range?: DayRange | null;
    today?: string;
    /** What each day has. */
    marksOf?: (id: string) => readonly CalendarMark[];
    previousLabel?: string;
    nextLabel?: string;
    headingLevel?: 2 | 3 | 4;
    /** Gives the focus to its day once the panel that contains it is shown. */
    autofocus?: boolean;
    /** For its placement only. */
    class?: ClassValue;
  };
</script>

<script lang="ts">
  import { tick } from "svelte";
  import Heading from "../atoms/Heading.svelte";
  import IconButton from "../atoms/IconButton.svelte";
  import IconChevronLeft from "../icons/IconChevronLeft.svelte";
  import IconChevronRight from "../icons/IconChevronRight.svelte";
  import CalendarCell from "./CalendarCell.svelte";
  import { isAllowed, moveOfKey } from "./calendar";

  /**
   * One month in a grid, to pick a day. Its keys are those of the date picker of the ARIA Authoring Practices Guide:
   * arrows move by day and week, Home and End to the ends of the week, Page Up and Page Down by month (by year with
   * Shift), Enter or Space selects the day.
   */
  const {
    weekdays,
    weeks,
    title,
    focused,
    onMove,
    onSelect,
    onPrevious,
    onNext,
    selected = null,
    range = null,
    today,
    min,
    max,
    marksOf,
    previousLabel = "Previous month",
    nextLabel = "Next month",
    headingLevel = 3,
    autofocus = false,
    class: extraClass,
    ...rest
  }: CalendarProps = $props();

  const titleId = $props.id();
  let grid = $state<HTMLTableElement>();

  const rangeEdgeOf = (id: string) => {
    if (id !== range?.start) return id === range?.end ? "end" : undefined;
    return id === range.end ? "both" : "start";
  };

  const onkeydown = async (event: KeyboardEvent) => {
    if (event.isComposing || event.altKey || event.metaKey || event.ctrlKey)
      return;
    const week = weeks.find((days) => days.some(({ id }) => id === focused));
    if (!week) return;
    const move = moveOfKey(
      event,
      week.findIndex(({ id }) => id === focused),
    );
    if (!move) return;
    event.preventDefault();
    onMove(move);
    // It may be in another month, rendered on the next update
    await tick();
    grid
      ?.querySelector<HTMLElement>(`[data-day="${CSS.escape(focused)}"]`)
      ?.focus();
  };
</script>

<div {...rest} class={["calendar", extraClass]}>
  <div class="month">
    <IconButton
      icon={IconChevronLeft}
      label={previousLabel}
      disabled={!onPrevious}
      onclick={onPrevious}
    />
    <Heading id={titleId} level={headingLevel} size="control" aria-live="polite">
      {title}
    </Heading>
    <IconButton
      icon={IconChevronRight}
      label={nextLabel}
      disabled={!onNext}
      onclick={onNext}
    />
  </div>
  <table bind:this={grid} role="grid" aria-labelledby={titleId} {onkeydown}>
    <thead>
      <tr>
        {#each weekdays as { short, long } (long)}
          <th scope="col" abbr={long}>{short}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each weeks as week (week[0].id)}
        <tr>
          {#each week as day (day.id)}
            <CalendarCell
              {...day}
              today={day.id === today}
              selected={day.id === selected ||
                day.id === range?.start ||
                day.id === range?.end}
              inRange={!!range && day.id >= range.start && day.id <= range.end}
              rangeEdge={rangeEdgeOf(day.id)}
              disabled={!isAllowed(day.id, { min, max })}
              marks={marksOf?.(day.id)}
              focusable={day.id === focused}
              autofocus={autofocus && day.id === focused}
              onclick={() => onSelect(day.id)}
            />
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style lang="postcss">
  @reference "../theme.css";

  .calendar {
    @apply flex w-max max-w-full flex-col gap-2;
  }

  .month {
    @apply flex items-center justify-between gap-2 px-1;
  }

  table {
    @apply w-full border-separate border-spacing-x-0 border-spacing-y-0.5 text-center;
  }

  th {
    @apply pb-1 text-caption font-medium text-content-muted;
  }
</style>
