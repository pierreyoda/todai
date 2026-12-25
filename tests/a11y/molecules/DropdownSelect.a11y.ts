import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("DropdownSelect changes its value with the keyboard", async ({ page }) => {
  const preview = await openPreview(page, "molecules/DropdownSelect");
  const select = preview.getByRole("button", { name: "Place", exact: true });

  await tabTo(page, select);
  await expect(select).toHaveAccessibleDescription(/Harbor/);
  await page.keyboard.press("ArrowDown");
  const menu = preview.getByRole("menu");
  await expect(menu.getByRole("menuitemradio").first()).toBeFocused();
  await page.keyboard.press("p");
  await page.keyboard.press("Enter");
  await expect(menu).toBeHidden();
  await expect(select).toContainText("Pier");
  await expect(select).toBeFocused();

  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(select).toContainText("Pier");
  await expect(select).toBeFocused();
});
