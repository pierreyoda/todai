import type { PreviewedChange, PullOutcome, SyncStatus } from "./types";

/** E.g. "3 items". */
export const countOf = (count: number, word: string): string =>
  `${count.toLocaleString("en-US")} ${word}${count === 1 ? "" : "s"}`;

/** What becomes of an item, e.g. "New ticket", or "Edited ticket: title, tags". */
export const describeChange = ({ kind, change }: PreviewedChange): string => {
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
