import { comparable } from "#shared/utils/text.ts";

/** In the order that they build on each other, but for the behaviors, which have few of them. */
const LEVELS = [
  { folder: "atoms", title: "Atoms" },
  { folder: "molecules", title: "Molecules" },
  { folder: "organisms", title: "Organisms" },
  { folder: "wrappers", title: "Wrappers" },
  { folder: "behaviors", title: "Behaviors" },
] as const;

/** The previews of a folder of `shared/ui`. */
export type PreviewGroup = {
  title: string;
  items: {
    /** Its path in `shared/ui`, e.g. `organisms/charts/DonutChart`. */
    name: string;
    /** The end of it. */
    label: string;
    /** What it was found by, if it's by a component that it shows. */
    part?: string;
  }[];
};

/** The components without a preview of their own that a preview shows, from its `source`: `names` are all the previews. */
export const partsOf = (source: string, names: readonly string[]): string[] =>
  [...source.matchAll(/"#shared\/ui\/((?!icons\/)[^"]+)\.svelte"/g)]
    .map(([, path]) => path)
    .filter((path) => !names.includes(path))
    .map(labelOf);

const labelOf = (path: string): string => path.split("/").at(-1) ?? path;

/**
 * The previews `names` that have each word of `query` in their path, or in the name of one of their `parts`, by level:
 * without the empty ones.
 */
export const browsePreviews = (
  names: readonly string[],
  query: string,
  parts: ReadonlyMap<string, readonly string[]> = new Map(),
): PreviewGroup[] => {
  const words = comparable(query).split(/\s+/);
  const isFound = (text: string) =>
    words.every((word) => comparable(text).includes(word));
  const found = names.flatMap((name) => {
    const item = { name, label: labelOf(name) };
    if (isFound(name)) return [item];
    const part = parts.get(name)?.find(isFound);
    return part ? [{ ...item, part }] : [];
  });
  return LEVELS.map(({ folder, title }) => ({
    title,
    items: found
      .filter(({ name }) => name.startsWith(`${folder}/`))
      .sort((a, b) => a.label.localeCompare(b.label)),
  })).filter(({ items }) => items.length > 0);
};
