import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldDateRange takes its two ends in any order", async ({ page }) => {
  const preview = await openPreview(page, "organisms/FieldDateRange");
  const field = preview.getByRole("button", { name: "Days" });
  const panel = page.getByRole("dialog");

  await tabTo(page, field);
  await page.keyboard.press("Enter");
  await expect(
    panel.getByRole("button", { name: "October 5, 2026" }),
  ).toBeFocused();
  await page.keyboard.press("PageDown");
  await page.keyboard.press("Enter");
  await expect(panel.getByRole("status")).toHaveText("Now pick the last day");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Enter");
  await expect(panel).toBeHidden();
  await expect(field).toHaveText("Thu, Oct 29, 2026 – Thu, Nov 5, 2026");
  await expect(field).toBeFocused();

  // The first end alone changes nothing
  await page.keyboard.press("Enter");
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await expect(field).toHaveText("Thu, Oct 29, 2026 – Thu, Nov 5, 2026");
});
