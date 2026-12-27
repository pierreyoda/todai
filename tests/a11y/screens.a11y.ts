import { readdirSync } from "node:fs";
import { dirname, sep } from "node:path";
import { fileURLToPath } from "node:url";
import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { CHANTIER_IDS, SPRINT_IDS } from "./app/data";
import { type AppOptions, openApp } from "./app/openApp";
import { setTheme, THEMES } from "./preview";

/** What to open for the routes with a parameter. */
const PATHS: Record<string, string> = {
  "/calendar/notes/[day]": "/calendar/notes/2026-12-11",
  "/chantiers/[id]": `/chantiers/${CHANTIER_IDS.offline}`,
  "/sprints/[id]": `/sprints/${SPRINT_IDS.current}`,
};

/** All the pages, but the one of the design system: it has its own tests. */
const routes = readdirSync(
  fileURLToPath(new URL("../../src/routes", import.meta.url)),
  { recursive: true, encoding: "utf8" },
)
  .filter((path) => path.endsWith("+page.svelte"))
  .map((path) => {
    const folders = dirname(path)
      .split(sep)
      .filter((folder) => folder !== "." && !folder.startsWith("("));
    return `/${folders.join("/")}`;
  })
  .filter((route) => route !== "/design-system")
  .sort();

const expectNoErrors = async (
  page: Page,
  path: string,
  options?: AppOptions,
) => {
  const app = await openApp(page, path, options);
  await expect(page.getByRole("main")).toBeVisible();
  expect(await app.unknownCommands()).toEqual([]);
  expect(app.errors).toEqual([]);
};

for (const route of routes) {
  const path = PATHS[route] ?? route;

  test(`${route} opens without an error`, async ({ page }) => {
    await expectNoErrors(page, path);
  });

  test(`${route} opens without an error in an empty workspace`, async ({
    page,
  }) => {
    // The empty workspace has no sprint and no chantier. Those pages show them as missing. See emptySprintAndChantier.a11y.ts.
    await expectNoErrors(page, path, { data: "empty" });
  });

  test(`${route} is accessible in all the themes`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    // Without any scroll in the side panel: a link that is half out of it would be too small a target
    await page.setViewportSize({ width: 1280, height: 1100 });
    await openApp(page, path);
    for (const theme of THEMES) {
      await setTheme(page, theme);
      const { violations } = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .analyze();
      expect
        .soft(
          violations.flatMap(({ id, nodes }) =>
            nodes.map(
              ({ html, failureSummary }) =>
                `${theme}: ${id}: ${html}\n${failureSummary}`,
            ),
          ),
        )
        .toEqual([]);
    }
  });
}

test("the first launch asks for a workspace", async ({ page }) => {
  await expectNoErrors(page, "/", { data: "none" });
  await expect(page).toHaveURL(/\/settings\/workspace$/);
});

test("the simulated backend keeps what is changed", async ({ page }) => {
  await openApp(page, "/");
  const field = page.getByRole("combobox", { name: "New ticket" });
  await field.fill("Water the plants");
  await field.press("Enter");
  const ticket = page.getByText("Water the plants", { exact: true });
  await expect(ticket).toBeVisible();

  await page.getByRole("link", { name: "Kanban" }).click();
  await expect(page).toHaveURL(/\/today\/kanban$/);
  await expect(ticket).toBeVisible();
});

test("without any workspace, the settings offer to create one", async ({
  page,
}) => {
  await expectNoErrors(page, "/settings/workspace", { data: "none" });
  await expect(
    page.getByRole("button", { name: "Create a new Workspace" }),
  ).toBeVisible();
});
