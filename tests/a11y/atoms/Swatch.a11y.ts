import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Tab enters a group of Swatch on its picked color, then leaves it", async ({
  page,
}) => {
  const preview = await openPreview(page, "atoms/Swatch");
  const group = preview.getByRole("radiogroup");
  await tabTo(page, group.getByRole("radio", { name: "Orange" }));
  await tab(page);
  await expect(group.locator(":focus")).toHaveCount(0);
});

test("The arrows pick another Swatch", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Swatch");
  const group = preview.getByRole("radiogroup");
  const status = preview.getByRole("status");
  await tabTo(page, group.getByRole("radio", { name: "Orange" }));
  await page.keyboard.press("ArrowRight");
  await expect(group.getByRole("radio", { name: "Amber" })).toBeFocused();
  await expect(group.getByRole("radio", { name: "Amber" })).toBeChecked();
  await expect(status).toHaveText("Amber");
  await page.keyboard.press("ArrowUp");
  await expect(status).toHaveText("Orange");
});
