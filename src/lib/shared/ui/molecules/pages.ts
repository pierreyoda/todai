/** A page to go to, or a gap between two that aren't next to each other. */
export type PageLink = number | "gap";

/**
 * The pages that `Pagination` shows, from 1 to `total`: the ends, `page` and its neighbors. There are always as many of
 * them, so that the buttons don't move from one page to the next.
 */
export const pageLinks = (page: number, total: number): PageLink[] => {
  const range = (from: number, to: number) =>
    Array.from({ length: Math.max(to - from + 1, 0) }, (_, i) => from + i);
  // The ends, the page, its neighbors and two gaps: a gap never hides a single page
  if (total <= 7) return range(1, total);
  if (page <= 4) return [...range(1, 5), "gap", total];
  if (page >= total - 3) return [1, "gap", ...range(total - 4, total)];
  return [1, "gap", ...range(page - 1, page + 1), "gap", total];
};
