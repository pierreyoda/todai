import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("contextMenu is opened by its keys, and gives the focus back", async ({
  page,
}) => {
  const preview = await openPreview(page, "behaviors/contextMenu");
  const row = preview.getByRole("button", { name: "Harbor" });
  const menu = preview.getByRole("menu");
  await tabTo(page, row);
  for (const key of ["Shift+F10", "ContextMenu"]) {
    await page.keyboard.press(key);
    await expect(menu).toBeVisible();
    await page.keyboard.press("ArrowDown");
    await expect(menu.getByRole("menuitem", { name: "Rename" })).toBeFocused();
    await page.keyboard.press("Escape");
    await expect(menu).toBeHidden();
    await expect(row).toBeFocused();
  }
});
