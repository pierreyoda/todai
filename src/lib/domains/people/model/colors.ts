import type { Hue } from "#shared/ui/props.ts";

/**
 * All easy to tell apart in both themes, from each other and from the accent, which is for the user: at least 11 apart in
 * OKLab (out of 100), when 4 is hard to see. Others of the design system are too close to one of these (e.g. brown), to
 * the accent (pink) or to an error (red). Last, those that look like one before them in the light theme: only for large teams.
 */
export const PERSON_HUES = [
  "blue",
  "orange",
  "green",
  "purple",
  "rose",
  "ochre",
  "indigo",
  "orchid",
  "teal",
  "lime",
] as const satisfies readonly Hue[];

/** How many of them are for all the teams: enough for most of the people to keep their color when someone comes. */
const USUAL_HUES = 8;

/** FNV-1a: texts that look alike get different numbers. */
const hashOf = (text: string): number => {
  let hash = 0x811c9dc5;
  for (const char of text)
    hash = Math.imul(hash ^ char.charCodeAt(0), 0x01000193) >>> 0;
  // Its low bits alone are too regular
  hash = Math.imul(hash ^ (hash >>> 16), 0x45d9f3b) >>> 0;
  return (hash ^ (hash >>> 16)) >>> 0;
};

/**
 * The color of each of the people `ids`, from Notion's IDs of them: a different one for each, until there are more people
 * than colors. Each color is then for as few people as possible.
 *
 * It only depends on who's there: the same on all the computers of a team, whatever their order. Everyone has an order of
 * preference for the colors, so that most of them keep theirs when someone comes or leaves.
 */
export const spreadHues = (ids: readonly string[]): Map<string, Hue> => {
  const palette = PERSON_HUES.slice(0, Math.max(USUAL_HUES, ids.length));
  const wishes = ids
    .flatMap((id) => {
      const plainId = id.toLowerCase().replaceAll("-", "");
      return palette.map((hue) => ({
        id,
        hue,
        rank: hashOf(`${plainId} ${hue}`),
        plainId,
      }));
    })
    .sort((a, b) => a.rank - b.rank || (a.plainId < b.plainId ? -1 : 1));

  const hues = new Map<string, Hue>();
  const counts = new Map<Hue, number>();
  const rounds = Math.ceil(ids.length / palette.length);
  for (let round = 1; round <= rounds; round++)
    for (const { id, hue } of wishes) {
      const count = counts.get(hue) ?? 0;
      if (hues.has(id) || count >= round) continue;
      hues.set(id, hue);
      counts.set(hue, count + 1);
    }
  return hues;
};
