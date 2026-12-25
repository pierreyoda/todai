import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Timeline moves between its tasks with the arrows", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Timeline");
  const bar = (name: string) => preview.getByRole("button", { name });

  await tabTo(page, bar("Repair the pier"));
  await page.keyboard.press("ArrowRight");
  await expect(bar("Paint")).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(bar("New lamp")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(bar("Repair the pier")).toBeFocused();
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Opened: New lamp");

  // A single stop of Tab
  await tab(page);
  await expect(preview.locator("[data-timeline-bar]:focus")).toHaveCount(0);
});
