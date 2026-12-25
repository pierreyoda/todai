import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("HoverCard is shown and left with the keyboard", async ({ page }) => {
  const preview = await openPreview(page, "organisms/HoverCard");
  const button = preview.getByRole("button", { name: "Note of the harbor" });
  const panel = preview.getByRole("dialog", { name: "Note of the harbor" });

  await tabTo(page, button);
  await expect(panel).toBeHidden();
  await page.keyboard.press("Enter");
  await expect(panel).toBeVisible();
  await page.keyboard.press("Space");
  await expect(panel).toBeHidden();

  await page.keyboard.press("Enter");
  // What scrolls, then the link
  await tabTo(page, panel.locator('[tabindex="0"]'));
  await tab(page);
  await expect(panel.getByRole("link", { name: "Open note" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(button).toBeFocused();

  // Leaving it hides it
  await page.keyboard.press("Enter");
  await tabTo(page, panel.getByRole("link", { name: "Open note" }));
  await tab(page);
  await expect(panel).toBeHidden();
});
