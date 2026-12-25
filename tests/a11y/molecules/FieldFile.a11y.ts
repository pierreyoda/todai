import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldFile takes a path, typed or picked", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldFile");
  const path = preview.getByRole("textbox", { name: "Database" });
  await tabTo(page, path);
  await page.keyboard.type("/tmp");
  await expect(path).toHaveValue("/tmp");
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(path).toHaveValue("/harbor/lighthouse.sqlite3");
});
