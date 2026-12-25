import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Radio is a single stop, changed by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Radio");
  await tabTo(page, preview.getByRole("radio", { name: "Ketch" }));
  await page.keyboard.press("ArrowDown");
  await expect(preview.getByRole("status")).toHaveText("Yawl");
  await expect(preview.getByRole("radio", { name: "Yawl" })).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(preview.getByRole("status")).toHaveText("Ketch");
});
