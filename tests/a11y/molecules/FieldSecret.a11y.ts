import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldSecret shows and hides its value", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldSecret");
  const token = preview.getByLabel("Token");
  await expect(token).toHaveAttribute("type", "password");
  await tabTo(page, token);
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(token).toHaveAttribute("type", "text");
  await expect(token).toHaveValue("the-tide-is-high");
  await page.keyboard.press("Space");
  await expect(token).toHaveAttribute("type", "password");
});
