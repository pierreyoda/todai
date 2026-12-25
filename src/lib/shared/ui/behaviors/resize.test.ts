import { describe, expect, it } from "vitest";

import { resizedByKey } from "./resize.svelte";

describe("resizedByKey", () => {
  const options = { value: 50, min: 20, max: 80, step: 5 };

  it("changes the size by one step, in its orientation only", () => {
    expect(resizedByKey("ArrowRight", options)).toBe(55);
    expect(resizedByKey("ArrowLeft", options)).toBe(45);
    expect(resizedByKey("ArrowDown", options)).toBeNull();
    const vertical = { ...options, orientation: "vertical" } as const;
    expect(resizedByKey("ArrowDown", vertical)).toBe(55);
    expect(resizedByKey("ArrowLeft", vertical)).toBeNull();
  });

  it("stays between its limits", () => {
    expect(resizedByKey("ArrowRight", { ...options, value: 78 })).toBe(80);
    expect(resizedByKey("Home", options)).toBe(20);
    expect(resizedByKey("End", options)).toBe(80);
  });
});
