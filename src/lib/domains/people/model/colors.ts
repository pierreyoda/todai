import type { Hue } from "#shared/ui/props.ts";

/** Without gray, which is for nobody in particular, nor red, which looks like an error. */
const PERSON_HUES = [
  "blue",
  "orange",
  "green",
  "pink",
  "yellow",
  "purple",
  "brown",
] as const satisfies readonly Hue[];

/**
 * The color of the person `id`, from Notion's ID of them: the same one on all the pages and all the computers, whatever
 * their order. Two people can have the same one: their initials or their name go with it.
 */
export const hueOf = (id: string): Hue => {
  // FNV-1a: IDs that look alike get different colors
  let hash = 0x811c9dc5;
  for (const char of id.toLowerCase().replaceAll("-", "")) {
    hash = Math.imul(hash ^ char.charCodeAt(0), 0x01000193) >>> 0;
  }
  return PERSON_HUES[hash % PERSON_HUES.length] ?? "blue";
};
