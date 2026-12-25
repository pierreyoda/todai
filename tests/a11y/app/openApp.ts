import type { Page } from "@playwright/test";
import { type Backend, installBackend } from "./backend.ts";
import { NOW } from "./builders.ts";
import { createData, type DataVariant } from "./data.ts";

export type AppOptions = {
  /** What the application starts with: `full` by default. */
  data?: DataVariant;
  /** Changes it before the application starts. Runs in the page: it can't use anything from out of its body. */
  change?: (backend: Backend) => void;
  theme?: "dark" | "light";
  /** What the application kept in the browser, by key. */
  storage?: Record<string, string>;
} & Partial<Pick<Backend, "pending" | "failing">>;

const POLL = 60;

/** Waits until the page shows what it asked to the backend, i.e. until it doesn't ask for more. */
export const settle = async (page: Page, timeout = 30_000): Promise<void> => {
  await page.waitForSelector("main", { timeout });
  const isSettled = await page.evaluate(
    async ([delay, tries]) => {
      let asked = -1;
      for (let i = 0; i < tries; i++) {
        const { calls, inFlight } = window.__backend;
        if (inFlight === 0 && calls.length === asked) return true;
        asked = calls.length;
        await new Promise((resolve) => setTimeout(resolve, delay));
      }
      return false;
    },
    [POLL, timeout / POLL],
  );
  if (!isSettled) throw new Error("The page never stops asking the backend");
};

/**
 * Opens the application at `path` on a simulated backend, always on the same day. `errors` holds what it logged, and
 * `unknownCommands` tells the commands that this backend doesn't have.
 */
export const openApp = async (
  page: Page,
  path: string,
  {
    data = "full",
    change,
    theme = "dark",
    storage = {},
    pending,
    failing,
  }: AppOptions = {},
) => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });

  await page.clock.setFixedTime(NOW);
  await page.addInitScript(installBackend, {
    data: JSON.stringify(createData(data)),
    pending,
    failing,
  });
  if (change) await page.addInitScript(`(${change})(window.__backend)`);
  await page.addInitScript(
    (stored) => {
      // Once: a page that's loaded again keeps what was changed in it
      if (sessionStorage.getItem("stored")) return;
      sessionStorage.setItem("stored", "true");
      localStorage.clear();
      for (const [key, value] of Object.entries(stored))
        localStorage.setItem(key, value);
    },
    { "todai:theme": theme, ...storage },
  );
  await page.goto(path);
  await settle(page);

  return {
    errors,
    unknownCommands: () => page.evaluate(() => window.__backend.unknown),
  };
};
