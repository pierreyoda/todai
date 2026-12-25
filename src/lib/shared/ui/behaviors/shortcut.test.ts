import { describe, expect, it } from "vitest";

import { isShortcut } from "./shortcut";

const press = (key: string, modifiers: Partial<KeyboardEvent> = {}) => ({
  key,
  metaKey: false,
  ctrlKey: false,
  altKey: false,
  shiftKey: false,
  ...modifiers,
});

describe("isShortcut", () => {
  it("takes Command on macOS and Control elsewhere for Mod", () => {
    const command = press("f", { metaKey: true });
    const control = press("f", { ctrlKey: true });
    expect(isShortcut(command, "Mod+F", true)).toBe(true);
    expect(isShortcut(control, "Mod+F", true)).toBe(false);
    expect(isShortcut(control, "Mod+F", false)).toBe(true);
    expect(isShortcut(command, "Mod+F", false)).toBe(false);
  });

  it("refuses the other modifiers", () => {
    const event = press("F", { metaKey: true, shiftKey: true });
    expect(isShortcut(event, "Mod+F", true)).toBe(false);
    expect(isShortcut(event, "Mod+Shift+F", true)).toBe(true);
    expect(
      isShortcut(press("s", { ctrlKey: true, metaKey: true }), "Ctrl+Meta+S"),
    ).toBe(true);
  });

  it("doesn't look at Shift for a symbol", () => {
    expect(isShortcut(press("?", { shiftKey: true }), "?")).toBe(true);
    expect(isShortcut(press("/"), "/")).toBe(true);
    expect(isShortcut(press("Escape"), "Escape")).toBe(true);
  });
});
