export type SortDirection = "ascending" | "descending";

/** The column that the rows of a table are sorted by, and how. */
export type TableSort = { column: string; direction: SortDirection };

/** Once the title of `column` is pressed: sorted by it, then the other way around. */
export const nextSort = (
  sort: TableSort | null | undefined,
  column: string,
): TableSort => ({
  column,
  direction:
    sort?.column === column && sort.direction === "ascending"
      ? "descending"
      : "ascending",
});

/** The rows in this order: those that `compare` holds equal keep theirs, either way. */
export const sortRows = <Row>(
  rows: readonly Row[],
  compare: (a: Row, b: Row) => number,
  direction: SortDirection,
): Row[] =>
  rows.toSorted((a, b) =>
    direction === "ascending" ? compare(a, b) : compare(b, a),
  );
