import type { Attachment } from "svelte/attachments";
import { IS_MAC } from "#shared/utils/platform.ts";

/** What of a keyboard event tells its shortcut. */
type Keys = Pick<
  KeyboardEvent,
  "key" | "metaKey" | "ctrlKey" | "altKey" | "shiftKey"
>;

type ShortcutOptions = {
  /** Without its event, which is then handled: the browser does nothing with it. */
  onPress: () => void;
  disabled?: boolean;
  /** Listens to the element only, e.g. for a key of a list: anywhere in the window otherwise. */
  local?: boolean;
};

/**
 * Whether these keys are `shortcut`, e.g. `Mod+Shift+K` or `/`. `Mod` is Command on macOS and Control elsewhere: `Meta`,
 * `Ctrl`, `Alt` and `Shift` are the keys themselves.
 */
export const isShortcut = (
  event: Keys,
  shortcut: string,
  isMac = IS_MAC,
): boolean => {
  const parts = shortcut.toLowerCase().split("+");
  const key = parts.pop() ?? "";
  const has = (modifier: string) => parts.includes(modifier);
  // Shift often gives the character itself, e.g. `?`
  const isSymbol = key.length === 1 && key.toUpperCase() === key;
  return (
    event.key.toLowerCase() === key &&
    event.metaKey === (has("meta") || (isMac && has("mod"))) &&
    event.ctrlKey === (has("ctrl") || (!isMac && has("mod"))) &&
    event.altKey === has("alt") &&
    (isSymbol || event.shiftKey === has("shift"))
  );
};

const EDITABLE =
  'input:not([type="checkbox"], [type="radio"], [type="button"]), textarea, select, [contenteditable]:not([contenteditable="false"])';

/**
 * Calls `onPress` for a shortcut, while the element is on the screen. Not from behind a modal, nor for a character typed in
 * a field.
 *
 * ```svelte
 * <input {@attach shortcut("Mod+F", { onPress: () => input.select() })} />
 * ```
 */
export const shortcut =
  (
    keys: string,
    { onPress, disabled = false, local = false }: ShortcutOptions,
  ): Attachment<HTMLElement> =>
  (element) => {
    if (disabled) return;
    const onKeydown = (event: Event) => {
      if (!(event instanceof KeyboardEvent)) return;
      if (event.defaultPrevented || event.isComposing) return;
      if (!isShortcut(event, keys)) return;
      const isTyped = !event.metaKey && !event.ctrlKey && !event.altKey;
      if (isTyped && (event.target as Element).matches?.(EDITABLE)) return;
      const modal = document.querySelector("dialog:modal");
      if (modal && !modal.contains(element)) return;
      event.preventDefault();
      onPress();
    };
    const target = local ? element : window;
    target.addEventListener("keydown", onKeydown);
    return () => target.removeEventListener("keydown", onKeydown);
  };
