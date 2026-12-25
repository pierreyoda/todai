import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Toast is acted on, and dismissed, with the keyboard", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Toast");
  const last = preview.locator("[data-last]");
  await tabTo(page, preview.getByRole("button", { name: "Undo" }));
  await page.keyboard.press("Enter");
  await expect(last).toHaveText("Last: undone");
  await tab(page);
  await page.keyboard.press("Space");
  await expect(last).toHaveText("Last: dismissed");
});
