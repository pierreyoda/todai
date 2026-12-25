import { defineConfig, devices } from "@playwright/test";

/*
 * What only a browser can tell: the accessibility of the shared components in the two themes, and their keys.
 * WebKit is the engine of the application on macOS and Linux.
 */
const port = Number(process.env.A11Y_PORT ?? 1433);
process.env.A11Y_PORT = String(port);
const baseURL = `http://127.0.0.1:${port}`;

export default defineConfig({
  testDir: "tests/a11y",
  testMatch: "**/*.a11y.ts",
  outputDir: "node_modules/.a11y",
  fullyParallel: true,
  forbidOnly: !!process.env.CI,
  workers: process.env.CI ? 2 : 4,
  reporter: process.env.CI ? "github" : "line",
  use: { ...devices["Desktop Safari"], baseURL, timezoneId: "UTC" },
  webServer: {
    command: `pnpm exec vite dev --config tests/a11y/vite.config.ts --port ${port}`,
    url: baseURL,
    timeout: 60_000,
  },
});
