const platform = typeof navigator === "undefined" ? "" : navigator.platform;

/** Whether todai runs on macOS: its shortcuts then use Cmd rather than Ctrl, and its symbols (e.g. ⌘). */
export const IS_MAC = platform.startsWith("Mac");

/** The label of an action revealing a file or folder in the platform's file manager. */
export const SHOW_IN_FILE_MANAGER = IS_MAC
  ? "Show in Finder"
  : platform.startsWith("Win")
    ? "Show in Explorer"
    : "Show in Files";
