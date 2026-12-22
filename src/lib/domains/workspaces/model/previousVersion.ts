/** What to tell about a workspace's database, or a backup, made before the current format. */
export const PREVIOUS_VERSION = {
  label: "Previous version",
  description:
    "Made by a previous version of todai. Its data is not transferred to the new format yet, and its file is unchanged.",
} as const;
