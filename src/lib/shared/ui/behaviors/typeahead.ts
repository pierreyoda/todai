/**
 * Which of `labels` the letters typed in a menu go to, or -1: the next one starting with them, from the `current` one
 * (-1 if none has the focus), then from the top. The same letter again goes on to the next one starting with it.
 */
export const findTypeahead = (
  labels: readonly string[],
  typed: string,
  current: number,
): number => {
  const isRepeated =
    typed.length > 1 && [...typed].every((c) => c === typed[0]);
  const search = (isRepeated ? typed[0] : typed).toLowerCase();
  // A new search starts after the current one; a longer one may still match it
  const start = search.length === 1 ? current + 1 : Math.max(current, 0);
  for (let i = 0; i < labels.length; i++) {
    const index = (start + i) % labels.length;
    if (labels[index].trim().toLowerCase().startsWith(search)) return index;
  }
  return -1;
};
