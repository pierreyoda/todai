import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Popover opens, gives its content to Tab, and gives the focus back", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Popover");
  const button = preview.getByRole("button", { name: "Details" });
  const panel = preview.getByRole("dialog", { name: "Lighthouse" });

  await tabTo(page, button);
  await page.keyboard.press("Enter");
  await expect(panel).toBeFocused();
  await expect(button).toHaveAttribute("aria-expanded", "true");
  await tab(page);
  await expect(
    panel.getByRole("button", { name: "Open the page" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(button).toBeFocused();

  await page.keyboard.press("Space");
  await expect(panel).toBeVisible();
  // Leaving it closes it
  await tab(page);
  await tab(page);
  await expect(panel).toBeHidden();
  await expect(button).not.toBeFocused();
});

test("Popover opened by its parent is closed by its content", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Popover");
  const button = preview.getByRole("button", { name: "Open it" });
  await tabTo(page, button);
  for (let i = 0; i < 2; i++) {
    await page.keyboard.press("Enter");
    await tab(page);
    await expect(preview.getByRole("button", { name: "Done" })).toBeFocused();
    await page.keyboard.press("Enter");
    await expect(preview.getByRole("button", { name: "Done" })).toBeHidden();
    await expect(button).toBeFocused();
  }
});
