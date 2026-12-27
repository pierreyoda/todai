import { describe, expect, it, vi } from "vitest";

import { everyInSequence, repeatInSequence } from "./sequence";

describe("repeatInSequence", () => {
  it("calls the step until it resolves to false", async () => {
    const step = vi
      .fn<() => Promise<boolean>>()
      .mockResolvedValueOnce(true)
      .mockResolvedValue(false);
    await repeatInSequence(step);
    expect(step).toHaveBeenCalledTimes(2);
  });
});

describe("everyInSequence", () => {
  it("starts a call only once the previous one ended", async () => {
    const events: string[] = [];
    const passed = await everyInSequence([1, 2], async (item) => {
      events.push(`start ${item}`);
      await Promise.resolve();
      events.push(`end ${item}`);
      return true;
    });
    expect(passed).toBe(true);
    expect(events).toEqual(["start 1", "end 1", "start 2", "end 2"]);
  });

  it("stops at the first false", async () => {
    const test = vi.fn((item: number) => Promise.resolve(item < 2));
    await expect(everyInSequence([1, 2, 3], test)).resolves.toBe(false);
    expect(test).toHaveBeenCalledTimes(2);
  });

  it("passes without any item", async () => {
    const test = vi.fn(() => Promise.resolve(false));
    await expect(everyInSequence([], test)).resolves.toBe(true);
    expect(test).not.toHaveBeenCalled();
  });
});
