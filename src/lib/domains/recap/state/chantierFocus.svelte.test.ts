import type { UUID } from "node:crypto";
import { describe, expect, it } from "vitest";
import { ChantierFocus } from "./chantierFocus.svelte";

const id = (name: string) => name as UUID;

describe("ChantierFocus", () => {
  it("fades the others while the pointer is on one", () => {
    const focus = new ChantierFocus(() => new Set([id("a"), id("b")]));
    expect(focus.isFaded(id("b"))).toBe(false);
    focus.hover(id("a"));
    expect(focus.isFaded(id("a"))).toBe(false);
    expect(focus.isFaded(id("b"))).toBe(true);
    expect(focus.isFaded(null)).toBe(true);
    focus.hover(null);
    expect(focus.isFaded(id("b"))).toBe(false);
  });

  it("keeps the picked one, whatever the pointer is on", () => {
    const focus = new ChantierFocus(() => new Set([id("a"), id("b")]));
    focus.toggle(id("a"));
    focus.hover(id("b"));
    expect(focus.pinned).toBe("a");
    expect(focus.isFaded(id("b"))).toBe(true);
    focus.toggle(id("b"));
    expect(focus.pinned).toBe("b");
    focus.toggle(id("b"));
    expect(focus.pinned).toBeNull();
    focus.toggle(id("a"));
    focus.clear();
    expect(focus.pinned).toBeNull();
  });

  it("lets go of a chantier that isn't shown anymore", () => {
    const shown = $state({ ids: new Set([id("a")]) });
    const focus = new ChantierFocus(() => shown.ids);
    focus.toggle(id("a"));
    shown.ids = new Set([id("b")]);
    expect(focus.pinned).toBeNull();
    expect(focus.isFaded(id("b"))).toBe(false);
  });
});
