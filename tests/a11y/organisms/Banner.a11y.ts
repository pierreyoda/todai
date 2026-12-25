import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Banner opens its content, and is dismissed", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Banner");
  const banner = preview.getByRole("complementary", {
    name: "3 unfinished tickets",
  });
  await tabTo(page, banner.getByRole("button", { name: "Review" }));
  await page.keyboard.press("Enter");
  await expect(banner.getByText("Oil the lamp")).toBeVisible();
  await page.keyboard.press("Space");
  await expect(banner.getByText("Oil the lamp")).toHaveCount(0);
  await tab(page);
  await tab(page);
  await expect(
    banner.getByRole("button", { name: "Hide until tomorrow" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(banner).toHaveCount(0);
});
