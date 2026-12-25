import { describe, expect, it } from "vitest";

import { notionHue } from "./colors";

describe("notionHue", () => {
  it("gives the hue of the same name, and a gray for the default color", () => {
    expect(notionHue("purple")).toBe("purple");
    expect(notionHue("gray")).toBe("gray");
    expect(notionHue("default")).toBe("gray");
  });
});
