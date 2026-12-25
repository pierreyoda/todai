import { afterEach, expect, it, vi } from "vitest";
import { type RecentItem, RecentItems } from "./recentItems.svelte";

const stub = (values: Record<string, string> = {}) => {
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => values[key] ?? null,
    setItem: (key: string, value: string) => {
      values[key] = value;
    },
  });
  return values;
};
afterEach(() => vi.unstubAllGlobals());

const ticket = (id: string): RecentItem => ({ kind: "ticket", id });

it("keeps what was opened, the last one first, by workspace", () => {
  const values = stub();
  const recent = new RecentItems();
  recent.add("harbor", ticket("a"));
  recent.add("harbor", { kind: "sprint", id: "a" });
  recent.add("pier", ticket("b"));
  recent.add("harbor", ticket("a"));

  const expected = [ticket("a"), { kind: "sprint", id: "a" }];
  expect(recent.in("harbor")).toEqual(expected);
  expect(new RecentItems().in("harbor")).toEqual(expected);
  expect(recent.in("beacon")).toEqual([]);
  // Nothing else than what they are
  expect(JSON.parse(values["todai:recent:pier"])).toEqual([ticket("b")]);
});

it("keeps 20 of them", () => {
  stub();
  const recent = new RecentItems();
  for (let i = 1; i <= 25; i++) recent.add("harbor", ticket(String(i)));
  expect(recent.in("harbor")).toHaveLength(20);
  expect(recent.in("harbor")[0]).toEqual(ticket("25"));
});

it("does without a storage, or with something else in it", () => {
  vi.stubGlobal("localStorage", undefined);
  const recent = new RecentItems();
  recent.add("harbor", ticket("a"));
  expect(recent.in("harbor")).toEqual([ticket("a")]);

  stub({
    "todai:recent:harbor": '[{"kind":"tag","id":"a"},null,3,{"kind":"note"}]',
    "todai:recent:pier": "{",
  });
  expect(new RecentItems().in("harbor")).toEqual([]);
  expect(new RecentItems().in("pier")).toEqual([]);
});
