import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Collapse opens and closes with Enter and Space", async ({ page }) => {
  const preview = await openPreview(page, "molecules/Collapse");
  const toggle = preview.getByRole("button", { name: /^Tags/ });
  const content = preview.getByText("Three tags");

  await expect(content).toHaveCount(0);
  await tabTo(page, toggle);
  await page.keyboard.press("Enter");
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await expect(content).toBeVisible();
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
});

test("Collapse keeps the focus out of what it hides", async ({ page }) => {
  const preview = await openPreview(page, "molecules/Collapse");
  const toggle = preview.getByRole("button", { name: /^This week/ });
  await tabTo(page, toggle);
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "an action" }),
  ).toBeFocused();
  await tab(page, { back: true });
  await page.keyboard.press("Enter");
  await tab(page);
  await expect(preview.getByRole("button", { name: /^Tags/ })).toBeFocused();
});
