import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Calendar follows the keys of a date picker", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Calendar");
  const grid = preview.getByRole("grid").first();
  const day = (name: string) => grid.getByRole("button", { name });
  const press = async (key: string, name: string) => {
    await page.keyboard.press(key);
    await expect(day(name)).toBeFocused();
  };

  await tabTo(page, day("October 14, 2026"));
  await press("ArrowRight", "October 15, 2026");
  await press("ArrowDown", "October 22, 2026");
  await press("ArrowUp", "October 15, 2026");
  await press("Home", "October 12, 2026");
  await press("End", "October 18, 2026");
  await press("PageDown", "November 18, 2026");
  await press("PageUp", "October 18, 2026");
  await press("Shift+PageUp", "October 18, 2025");
  await press("Shift+PageDown", "October 18, 2026");
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Selected: 2026-10-18");

  // Out of the limits: reachable, but not selected
  await press("PageUp", "September 18, 2026");
  await page.keyboard.press("Space");
  await expect(preview.getByRole("status")).toHaveText("Selected: 2026-10-18");

  // A single stop of Tab
  await tab(page);
  await expect(grid.locator(":focus")).toHaveCount(0);
});
