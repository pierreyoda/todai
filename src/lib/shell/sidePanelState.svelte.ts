import { IS_MAC } from "#shared/utils/platform.ts";

const STORAGE_KEY = "todai:side-panel-collapsed";

const readCollapsed = () => {
  try {
    return localStorage.getItem(STORAGE_KEY) === "true";
  } catch {
    return false;
  }
};

/**
 * Whether the side panel is collapsed to a rail of icons. Each page has its own side panel: they all follow it, and it's
 * kept on this machine, across restarts.
 */
class SidePanelState {
  #collapsed = $state(readCollapsed());

  get collapsed(): boolean {
    return this.#collapsed;
  }

  toggle() {
    this.#collapsed = !this.#collapsed;
    try {
      localStorage.setItem(STORAGE_KEY, String(this.#collapsed));
    } catch {
      // Only until todai is restarted, then
    }
  }
}

export const sidePanel = new SidePanelState();

/** Toggles the side panel, as the sidebar of macOS apps (e.g. Finder, Notes): Ctrl+Shift+S elsewhere. */
export const TOGGLE_SHORTCUT = IS_MAC
  ? { label: "⌃⌘S", ariaKeyShortcuts: "Control+Meta+S" }
  : { label: "Ctrl+Shift+S", ariaKeyShortcuts: "Control+Shift+S" };

export const isToggleShortcut = (event: KeyboardEvent): boolean => {
  if (event.altKey || event.key.toLowerCase() !== "s") return false;
  return IS_MAC
    ? event.ctrlKey && event.metaKey && !event.shiftKey
    : event.ctrlKey && event.shiftKey && !event.metaKey;
};
