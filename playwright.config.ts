import { defineConfig, devices } from "@playwright/test";
import { currentSelection } from "./tests/a11y/selection/selection.ts";

/*
 * What only a browser can tell: the accessibility of the shared components in the two themes, and their keys.
 * WebKit is the engine of the application on macOS and Linux.
 */
const port = Number(process.env.A11Y_PORT ?? 1433);
process.env.A11Y_PORT = String(port);
const config = "--config tests/a11y/server.ts --mode development";
const { suites, tests } = currentSelection();
const baseURL = `http://127.0.0.1:${port}`;

/** The tests of the application itself, rather than those of the shared components. */
const APP = ["**/a11y/app/*.a11y.ts", "**/a11y/screens.a11y.ts"];

export default defineConfig({
  testDir: "tests/a11y",
  projects: [
    {
      name: "design-system",
      testMatch:
        tests === "all"
          ? "**/*.a11y.ts"
          : tests.map((path) => `**/a11y/${path}`),
      testIgnore: APP,
    },
    { name: "app", testMatch: suites.includes("app") ? APP : [] },
  ],
  outputDir: "node_modules/.a11y",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  workers: process.env.CI ? 2 : 4,
  // Before the limit of the job, which would stop it without the list of the slowest tests
  globalTimeout: process.env.CI ? 9 * 60_000 : 0,
  reporter: process.env.CI
    ? [["./tests/a11y/progress.ts"], ["github"]]
    : "line",
  use: { ...devices["Desktop Safari"], baseURL, timezoneId: "UTC" },
  webServer: {
    // Built once: the development server sends hundreds of modules to each test
    command: `pnpm exec vite build ${config} --logLevel error && pnpm exec vite preview ${config} --host 127.0.0.1 --port ${port} --strictPort`,
    // Keeps the design system, and the warnings of Svelte
    env: { NODE_ENV: "development" },
    url: baseURL,
    timeout: 120_000,
  },
});
