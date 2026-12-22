import { type Day, formatDay, formatMonth, type Month } from "#core/time";
import type { PreviewedChange, PullOutcome, SyncStatus } from "./types";

/** E.g. "3 items". */
export const countOf = (count: number, word: string): string =>
  `${count.toLocaleString("en-US")} ${word}${count === 1 ? "" : "s"}`;

/** How to call an item: the notes of a month, by it. */
export const changeName = ({
  kind,
  name,
}: Pick<PreviewedChange, "kind" | "name">): string =>
  kind === "notes"
    ? `Your notes of ${formatMonth(name.slice(-"2026-12".length) as Month)}`
    : name || "(untitled)";

/** Up to how many days the notes that changed are told by: they leave no room for the rest beyond. */
const MAX_NOTE_DAYS = 3;

/** What becomes of an item, e.g. "New ticket", or "Edited ticket: title, tags". */
export const describeChange = ({ kind, change }: PreviewedChange): string => {
  if (kind === "notes" && change.kind === "edited") {
    // Its fields are the days, all of the month that names it
    const days = change.fields.map((day) => formatDay(day as Day));
    return days.length <= MAX_NOTE_DAYS
      ? `Edited notes: ${days.join(", ")}`
      : `Edited ${days.length} notes`;
  }
  switch (change.kind) {
    case "added":
      return `New ${kind}`;
    case "deleted":
      return `Deleted ${kind}`;
    case "restored":
      return `Restored ${kind}`;
    case "edited":
      return change.fields.length > 0
        ? `Edited ${kind}: ${change.fields.join(", ")}`
        : `Edited ${kind}`;
  }
};

/** The changes by what a push does with them. */
export const byState = (changes: readonly PreviewedChange[]) => ({
  toPush: changes.filter(({ state }) => state === "toPush"),
  inReview: changes.filter(({ state }) => state === "inReview"),
  undone: changes.filter(({ state }) => state === "undone"),
});

/** What a pull that found no conflict did. */
export const describePull = ({ changed }: PullOutcome): string =>
  changed === 0
    ? "Already up to date with your team"
    : `Pulled ${countOf(changed, "changed item")} from your team`;

/** Whether the user should have a look at the synchronization: nothing else tells about these but the team's page. */
export const needsAttention = (
  status: Pick<SyncStatus, "proposal" | "incorrect"> | null | undefined,
): boolean =>
  !!status &&
  (status.proposal?.state === "closed" || status.incorrect.length > 0);
