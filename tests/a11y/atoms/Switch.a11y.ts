import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Switch is changed by Space and Enter", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Switch");
  const toggle = preview.getByRole("switch", { name: "Medium" });
  await tabTo(page, toggle);
  await page.keyboard.press("Space");
  await expect(toggle).toBeChecked();
  await page.keyboard.press("Enter");
  await expect(toggle).not.toBeChecked();
});
