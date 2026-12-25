import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("SplitButton gives its action, then its menu", async ({ page }) => {
  const preview = await openPreview(page, "organisms/SplitButton");
  const status = preview.getByRole("status");
  await tabTo(page, preview.getByRole("button", { name: "Send primary" }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Last action: Send, primary");

  await tab(page);
  const more = preview.getByRole("button", { name: "Other ways, primary" });
  await expect(more).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(
    preview.getByRole("menuitem", { name: "Send later" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(more).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Last action: Send a copy");
  await expect(more).toBeFocused();
});
