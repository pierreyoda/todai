import { readdirSync } from "node:fs";
import { sep } from "node:path";
import { fileURLToPath } from "node:url";
import AxeBuilder from "@axe-core/playwright";
import { expect, test } from "@playwright/test";
import { openPreview, THEMES } from "./preview";

const names = readdirSync(
  fileURLToPath(
    new URL("../../src/routes/design-system/previews", import.meta.url),
  ),
  { recursive: true, encoding: "utf8" },
)
  .filter((path) => path.endsWith(".preview.svelte"))
  .map((path) => path.split(sep).join("/").replace(".preview.svelte", ""))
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
        await page.evaluate((value) => {
          document.documentElement.dataset.theme = value;
        }, theme);
        const { violations } = await new AxeBuilder({ page })
          .include("[data-preview]")
          .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
          .analyze();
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
