import { readdirSync } from "node:fs";
import { sep } from "node:path";
import { fileURLToPath } from "node:url";
import { expect, test } from "@playwright/test";
import { violationsIn } from "./axe";
import { openPreview, setTheme, THEMES } from "./preview";
import { currentSelection } from "./selection/selection.ts";

const { components } = currentSelection();
const names = readdirSync(
  fileURLToPath(
    new URL("../../src/routes/design-system/previews", import.meta.url),
  ),
  { recursive: true, encoding: "utf8" },
)
  .filter((path) => path.endsWith(".preview.svelte"))
  .map((path) => path.split(sep).join("/").replace(".preview.svelte", ""))
  .filter((name) => components === "all" || components.includes(name))
  .sort();

/** Neither the theme of the application nor the one of the system may make a component unreadable. */
for (const name of names) {
  test(`${name} is accessible in all the themes`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    const preview = await openPreview(page, name);
    expect(preview.errors).toEqual([]);

    for (const system of THEMES) {
      await page.emulateMedia({ colorScheme: system, reducedMotion: "reduce" });
      for (const theme of THEMES) {
        await setTheme(page, theme);
        const violations = await violationsIn(page, {
          include: "[data-preview]",
        });
        expect(
          violations.flatMap(({ id, nodes }) =>
            nodes.map(
              ({ html, failureSummary }) =>
                `${theme} on ${system}: ${id}: ${html}\n${failureSummary}`,
            ),
          ),
        ).toEqual([]);
      }
    }
  });
}
