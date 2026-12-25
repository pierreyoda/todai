import { afterEach, expect, it, vi } from "vitest";
import { PressedPeople } from "./pressedPeople.svelte";

const stub = (values: Record<string, string> = {}) =>
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => values[key] ?? null,
    setItem: (key: string, value: string) => {
      values[key] = value;
    },
  });
afterEach(() => vi.unstubAllGlobals());

it("keeps who's pressed for the next visits, by workspace", () => {
  stub();
  const pressed = new PressedPeople();
  pressed.toggle("harbor", "zoe");
  pressed.toggle("harbor", "nobody");
  pressed.toggle("pier", "tom");
  pressed.toggle("harbor", "zoe");

  const next = new PressedPeople();
  expect(next.in("harbor")).toEqual(["nobody"]);
  expect(next.in("pier")).toEqual(["tom"]);
  expect(next.in("beacon")).toEqual([]);
});

it("starts with the user where the filter “Mine” was on, until it's changed", () => {
  stub({ "todai:sprint-people": "mine" });
  const pressed = new PressedPeople();
  expect(pressed.in("harbor")).toEqual(["me"]);
  pressed.set("harbor", []);
  expect(new PressedPeople().in("harbor")).toEqual([]);
  expect(new PressedPeople().in("pier")).toEqual(["me"]);
});

it("does without a storage, or with something else in it", () => {
  vi.stubGlobal("localStorage", undefined);
  const pressed = new PressedPeople();
  pressed.toggle("harbor", "zoe");
  expect(pressed.in("harbor")).toEqual(["zoe"]);

  stub({ "todai:pressed-people": '{"harbor":3}' });
  expect(new PressedPeople().in("harbor")).toEqual([]);
});
