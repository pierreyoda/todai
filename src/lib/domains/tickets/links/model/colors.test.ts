import { expect, it } from "vitest";
import { stateHue, statusColor } from "./colors";

it("colors where an item is as GitHub does", () => {
  expect(stateHue("open")).toBe("green");
  expect(stateHue("draft")).toBe("gray");
  expect(stateHue("merged")).toBe("purple");
  expect(stateHue("closed")).toBe("red");
});

it("colors a status by what it means", () => {
  expect(statusColor({ tone: "merged" })).toEqual({ hue: "purple" });
  expect(statusColor({ tone: "bad" })).toEqual({ tone: "danger" });
  expect(statusColor({ tone: "warn" })).toEqual({ tone: "warning" });
});

it("colors a Notion status as Notion does", () => {
  expect(statusColor({ tone: "neutral", color: "blue" })).toEqual({
    hue: "blue",
  });
  expect(statusColor({ tone: "neutral", color: "default" })).toEqual({
    hue: "gray",
  });
});
