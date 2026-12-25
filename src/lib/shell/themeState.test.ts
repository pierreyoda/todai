import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const setTheme = vi.fn(async (_theme: "light" | "dark" | null) => {});
vi.mock("@tauri-apps/api/window", () => ({
  getCurrentWindow: () => ({ setTheme }),
}));

/** The theme of the system: `change` tells its listeners. */
const system = {
  isLight: false,
  listeners: new Set<() => void>(),
  change(isLight: boolean) {
    this.isLight = isLight;
    for (const listener of this.listeners) listener();
  },
};
let stored: Map<string, string>;
let dataset: Record<string, string>;
let attributes: Set<string>;

/** As when todai starts: what's stored is kept. */
const load = async () => {
  vi.resetModules();
  return (await import("./themeState.svelte")).theme;
};

beforeEach(() => {
  stored = new Map();
  dataset = {};
  attributes = new Set();
  system.isLight = false;
  system.listeners.clear();
  setTheme.mockClear();
  vi.stubGlobal("window", { __TAURI_INTERNALS__: {} });
  vi.stubGlobal("document", {
    documentElement: {
      dataset,
      toggleAttribute: (name: string, force: boolean) =>
        force ? attributes.add(name) : attributes.delete(name),
    },
  });
  vi.stubGlobal("requestAnimationFrame", (run: () => void) => run());
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => stored.get(key) ?? null,
    setItem: (key: string, value: string) => stored.set(key, value),
  });
  vi.stubGlobal("matchMedia", () => ({
    get matches() {
      return system.isLight;
    },
    addEventListener: (_: string, run: () => void) => system.listeners.add(run),
    removeEventListener: (_: string, run: () => void) =>
      system.listeners.delete(run),
  }));
});
afterEach(() => vi.unstubAllGlobals());

describe("theme", () => {
  it("follows the system by default", async () => {
    const theme = await load();
    theme.start();
    expect(theme.choice).toBe("system");
    expect(dataset.theme).toBe("dark");
    expect(setTheme).toHaveBeenLastCalledWith(null);

    system.change(true);
    expect(dataset.theme).toBe("light");
  });

  it("applies a choice at once, whatever the system does", async () => {
    const theme = await load();
    theme.start();
    theme.choose("light");
    expect(dataset.theme).toBe("light");
    expect(setTheme).toHaveBeenLastCalledWith("light");

    theme.choose("dark");
    system.change(true);
    expect(dataset.theme).toBe("dark");
  });

  it("follows the system again once it's the choice", async () => {
    const theme = await load();
    theme.start();
    theme.choose("dark");
    system.isLight = true;
    theme.choose("system");
    expect(dataset.theme).toBe("light");
    expect(setTheme).toHaveBeenLastCalledWith(null);
  });

  it("is kept across restarts", async () => {
    (await load()).choose("light");
    const theme = await load();
    theme.start();
    expect(theme.choice).toBe("light");
    expect(dataset.theme).toBe("light");
  });

  it("ignores an unknown stored value", async () => {
    stored.set("todai:theme", "sepia");
    expect((await load()).choice).toBe("system");
  });

  it("doesn't animate the change", async () => {
    let next = () => {};
    vi.stubGlobal("requestAnimationFrame", (run: () => void) => {
      next = run;
    });
    const theme = await load();
    theme.choose("light");
    expect(dataset.theme).toBe("light");
    expect([...attributes]).toEqual(["data-theme-change"]);
    next();
    next();
    expect([...attributes]).toEqual([]);
  });

  it("stops following the system", async () => {
    const theme = await load();
    theme.start()();
    expect(system.listeners.size).toBe(0);
  });
});
