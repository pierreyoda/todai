/** E.g. "1 ticket", "3 tickets". */
export const plural = (count: number, one: string, many = `${one}s`): string =>
  `${count} ${count === 1 ? one : many}`;

/** E.g. "4 of 6 linked to GitHub · 1 to confirm". */
export const describeLinks = (
  people: readonly { githubLogin: string | null }[],
  suggested: number,
): string => {
  const linked = people.filter(({ githubLogin }) => githubLogin).length;
  return [
    `${linked} of ${people.length} linked to GitHub`,
    suggested > 0 && `${suggested} to confirm`,
  ]
    .filter(Boolean)
    .join(" · ");
};
