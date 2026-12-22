/** Where a note stands with the team. */
export type NoteSharing = {
  /** Whether its author shares it: what the next push makes true for the team. */
  shared: boolean;
  /** Whether the team already has it, in its files or in the open pull request, as of the last synchronization. */
  published: boolean;
};

/** The state of a note, in a few words, then what it means. */
export const describeSharing = ({
  shared,
  published,
}: NoteSharing): { label: string; hint: string } => {
  if (shared)
    return published
      ? {
          label: "Shared with your team",
          hint: "What you change in it is shared each time you push.",
        }
      : {
          label: "Shared by your next push",
          hint: "Your team can't read it until then. After that, GitHub keeps its versions, even if you stop sharing it.",
        };
  return published
    ? {
        label: "Private after your next push",
        hint: "Until then, your team can still read it.",
      }
    : { label: "Private", hint: "Only you can read it." };
};
