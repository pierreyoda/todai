import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("InlineMessage lets Tab go to its actions", async ({ page }) => {
  const preview = await openPreview(page, "molecules/InlineMessage");
  await tabTo(page, preview.getByRole("button", { name: "Choose it" }));
  await page.keyboard.press("Enter");
  await expect(preview.locator("[data-count]")).toHaveText("Chosen 1 times");
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "Push again" }),
  ).toBeFocused();
});
