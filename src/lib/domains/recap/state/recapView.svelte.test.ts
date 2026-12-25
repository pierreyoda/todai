import { afterEach, expect, it, vi } from "vitest";
import { RecapView } from "./recapView.svelte";

const fakeStorage = () => {
  const values = new Map<string, string>();
  return {
    getItem: (key: string) => values.get(key) ?? null,
    setItem: (key: string, value: string) => void values.set(key, value),
  };
};
afterEach(() => vi.unstubAllGlobals());

it("keeps the tab, the layout and the filter for the next visits, not the sprint", () => {
  vi.stubGlobal("localStorage", fakeStorage());
  const view = new RecapView();
  expect([view.layout, view.onlyInProgress]).toEqual(["chantier", false]);
  expect(view.tab).toBe("recap");
  view.tab = "constellation";
  view.layout = "grid";
  view.onlyInProgress = true;
  view.sprintId = "a-b-c-d-e";

  const next = new RecapView();
  expect(next.tab).toBe("constellation");
  expect([next.layout, next.onlyInProgress]).toEqual(["grid", true]);
  expect(next.sprintId).toBeNull();
  next.onlyInProgress = false;
  expect(new RecapView().onlyInProgress).toBe(false);
});

it("starts by chantier without a storage, or with an unknown value in it", () => {
  vi.stubGlobal("localStorage", undefined);
  const view = new RecapView();
  view.layout = "status";
  expect(view.layout).toBe("status");

  const storage = fakeStorage();
  storage.setItem("todai:recap-layout", "circle");
  vi.stubGlobal("localStorage", storage);
  expect(new RecapView().layout).toBe("chantier");
});
