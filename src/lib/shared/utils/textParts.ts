/** A piece of a text, matching a search or not: e.g. to show the matches highlighted with `HighlightedText`. */
export type TextPart = {
  text: string;
  match: boolean;
};

/** The whole text of `parts`. */
export const textOf = (parts: readonly TextPart[]): string =>
  parts.map((part) => part.text).join("");
