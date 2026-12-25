import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Link is opened by Enter", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Link");
  await tabTo(page, preview.getByRole("link", { name: "Lighthouse" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#lighthouse$/);
});
