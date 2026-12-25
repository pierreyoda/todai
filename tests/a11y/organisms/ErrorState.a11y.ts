import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("ErrorState tries again with Enter and Space", async ({ page }) => {
  const preview = await openPreview(page, "organisms/ErrorState");
  await tabTo(page, preview.getByRole("button", { name: "Try again" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Tried 2 times")).toBeVisible();
  await page.keyboard.press("Space");
  await expect(preview.getByText("Tried 3 times")).toBeVisible();
});
