import { IS_MAC } from "#shared/utils/platform.ts";

export const PALETTE_SHORTCUT = "Mod+P";
/** As shown to the user. */
export const PALETTE_KEYS = IS_MAC ? "⌘P" : "Ctrl+P";

class PaletteState {
  isOpen = $state(false);

  open() {
    this.isOpen = true;
  }
}

/** The command palette, that the shell shows above any page. */
export const palette = new PaletteState();
