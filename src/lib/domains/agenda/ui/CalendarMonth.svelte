<script lang="ts">
import { createQuery } from "@tanstack/svelte-query";
import type { Day, Month } from "#core/time";
import { weekOf, weeksOfMonth } from "#core/time";
import { monthNotesQueryOptions } from "#domains/notes";
import type { Tag } from "#domains/tags";
import { monthTodosQueryOptions } from "#domains/todos";
import type { CalendarMatches } from "../model/search";
import CalendarWeek from "./CalendarWeek.svelte";

/** Content of a month: loads its todos and notes when created, i.e. when the month is first expanded. */
type CalendarMonthProps = {
  month: Month;
  tags: readonly Tag[];
  selectedTagId: Tag["id"] | null;
  today: Day;
  /** While searching: only its matching todos, and the days having matches, are shown, their weeks expanded. */
  matches?: CalendarMatches | null;
};
const {
  month,
  tags,
  selectedTagId,
  today,
  matches = null,
}: CalendarMonthProps = $props();

const todos = createQuery(() => monthTodosQueryOptions(month));
// Without them if they can't be loaded: the todos are still worth showing
const notes = createQuery(() => monthNotesQueryOptions(month));
const currentWeekStart = $derived(weekOf(today).start);

const shownTodos = $derived(
  matches
    ? (todos.data ?? []).filter((todo) => matches.todos.has(todo.id))
    : (todos.data ?? []),
);
/** Most recent first, without the ones having neither todos nor notes (or, while searching, matches). */
const weeks = $derived(
  weeksOfMonth(month)
    .map((week) => ({
      week,
      todos: shownTodos.filter(
        (todo) => todo.day >= week.start && todo.day <= week.end,
      ),
      notes: (notes.data ?? []).filter(
        (note) => note.day >= week.start && note.day <= week.end,
      ),
    }))
    .filter(
      (week) =>
        week.todos.length > 0 ||
        (matches
          ? week.notes.some((note) => matches.notes.has(note.day))
          : week.notes.length > 0),
    )
    .reverse(),
);
</script>

{#if todos.isPending || notes.isPending}
  <p class="status">Loading…</p>
{:else if todos.isError}
  <p class="status error" role="alert">{String(todos.error)}</p>
{:else if weeks.length === 0}
  <!-- While searching, its matches can be outdated, e.g. moved to another month: about to be searched again -->
  <p class="status">{matches ? "No matches" : "No todos"}</p>
{:else}
  <div class="weeks">
    {#each weeks as { week, todos, notes } (week.start)}
      <CalendarWeek
        {week}
        {notes}
        {todos}
        {tags}
        {selectedTagId}
        {today}
        {matches}
        open={!!matches || week.start === currentWeekStart}
      />
    {/each}
  </div>
{/if}

<style lang="postcss">
  @reference "tailwindcss";

  .weeks {
    @apply flex flex-col pl-4;
  }

  .status {
    @apply px-2 py-1.5 pl-8 text-sm text-slate-400;
  }

  .error {
    @apply text-red-400;
  }
</style>
