/** E.g. "5 todos · 3 done". */
export const formatTodoCounts = (
  count: number,
  completedCount: number,
): string =>
  `${count} ${count === 1 ? "todo" : "todos"} · ${completedCount} done`;

/** E.g. "5 todos · 1 note", leaving out what has none: what matches a search. */
export const formatMatchCounts = (
  todoCount: number,
  noteCount: number,
): string =>
  [
    todoCount > 0 && `${todoCount} ${todoCount === 1 ? "todo" : "todos"}`,
    noteCount > 0 && `${noteCount} ${noteCount === 1 ? "note" : "notes"}`,
  ]
    .filter(Boolean)
    .join(" · ");
