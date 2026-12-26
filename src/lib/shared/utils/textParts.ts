/** A piece of a text, matching a search or not: e.g. to show the matches highlighted with `Highlight`. */
export type TextPart = {
  text: string;
  match: boolean;
};

/** The whole text of `parts`. */
export const textOf = (parts: readonly TextPart[]): string =>
  parts.map((part) => part.text).join("");

/** A character as compared with those of a search: possibly none, e.g. an accent alone, or several. */
const comparableChar = (char: string): string =>
  char
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "")
    .toLowerCase();

/** The parts of `text` that contain one of the words of `query`, whatever their case and their accents, and the others. */
export const matchParts = (text: string, query: string): TextPart[] => {
  const words = [...query]
    .map(comparableChar)
    .join("")
    .split(/\s+/)
    .filter((word) => word !== "");
  const chars = [...text];
  // As compared, with the index in `chars` that each of its characters comes from
  let compared = "";
  const origins: number[] = [];
  for (const [i, char] of chars.entries()) {
    const plain = comparableChar(char);
    compared += plain;
    for (let j = 0; j < plain.length; j++) origins.push(i);
  }

  const matched = new Set<number>();
  for (const word of words) {
    let at = compared.indexOf(word);
    while (at !== -1) {
      const last = origins[at + word.length - 1];
      for (let i = origins[at]; i <= last; i++) matched.add(i);
      at = compared.indexOf(word, at + 1);
    }
  }

  const parts: TextPart[] = [];
  for (const [i, char] of chars.entries()) {
    const last = parts.at(-1);
    // An accent apart from its letter stays with it
    const match = matched.has(i) || (!comparableChar(char) && !!last?.match);
    if (last?.match === match) last.text += char;
    else parts.push({ text: char, match });
  }
  return parts;
};

const WORDS = /[\p{L}\p{N}\p{M}]+/gu;

const wordsOf = (text: string): string[] =>
  [...text].map(comparableChar).join("").match(WORDS) ?? [];

/** Whether each word of `query` is the start of a word of `text`, whatever their case and their accents. */
export const hasWords = (text: string, query: string): boolean => {
  const words = wordsOf(text);
  return wordsOf(query).every((typed) =>
    words.some((word) => word.startsWith(typed)),
  );
};

/** The words of `text` that start with one of `query`, and what's between them: as the backend marks what it finds. */
export const markWords = (text: string, query: string): TextPart[] => {
  const typed = wordsOf(query);
  const parts: TextPart[] = [];
  let end = 0;
  for (const { 0: word, index } of text.matchAll(WORDS)) {
    const [plain = ""] = wordsOf(word);
    if (!typed.some((it) => plain.startsWith(it))) continue;
    if (index > end) parts.push({ text: text.slice(end, index), match: false });
    parts.push({ text: word, match: true });
    end = index + word.length;
  }
  if (end < text.length) parts.push({ text: text.slice(end), match: false });
  return parts;
};
