import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Pressable is activated by Enter and Space", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Pressable");
  const status = preview.getByRole("status");
  await tabTo(page, preview.getByRole("button", { name: "row" }).first());
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Pressed 1 times");
  await tab(page);
  await page.keyboard.press("Space");
  await expect(status).toHaveText("Pressed 2 times");
});

test("Pressable with an href is a link that Enter opens, past a disabled one", async ({
  page,
}) => {
  const preview = await openPreview(page, "atoms/Pressable");
  await tabTo(page, preview.getByRole("button", { name: "pill" }).last());
  await tab(page);
  await expect(preview.getByRole("link", { name: "A link" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#lighthouse$/);
});
