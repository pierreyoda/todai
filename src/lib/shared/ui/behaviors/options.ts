import { comparable } from "../../utils/text";

/** A choice of a `FieldCombobox` or a `FieldTokens`. */
export type Option = {
  value: string;
  label: string;
  /** Muted, at its end: e.g. what sets it apart. */
  detail?: string;
  /** Chosen by the user, e.g. a tag's: shown by a dot. */
  color?: string | null;
  disabled?: boolean;
};

/** Those whose label contains what's typed, whatever its case and accents: first those that start with it. */
export const matchingOptions = <T extends Option>(
  options: readonly T[],
  typed: string,
): T[] => {
  const query = comparable(typed);
  if (!query) return [...options];
  const starting: T[] = [];
  const containing: T[] = [];
  for (const option of options) {
    const at = comparable(option.label).indexOf(query);
    if (at === 0) starting.push(option);
    else if (at > 0) containing.push(option);
  }
  return [...starting, ...containing];
};

/** What's typed as a new value: null if it's empty, or already one of `options`. */
export const newValue = (
  options: readonly Option[],
  typed: string,
): string | null => {
  const query = comparable(typed);
  const isKnown = options.some(
    ({ value, label }) =>
      comparable(label) === query || comparable(value) === query,
  );
  return query && !isKnown ? typed.trim() : null;
};

/**
 * The index `step` further among `items`, back to the other end after the last one, and without the disabled ones.
 * `from` is -1 when there is none yet. Returns -1 if they're all disabled.
 */
export const stepOption = (
  items: readonly { disabled?: boolean }[],
  from: number,
  step: 1 | -1,
): number => {
  const count = items.length;
  const start = from === -1 && step === -1 ? count : from;
  for (let i = 1; i <= count; i++) {
    const index = (((start + i * step) % count) + count) % count;
    if (!items[index]?.disabled) return index;
  }
  return -1;
};
