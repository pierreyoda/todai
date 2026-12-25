import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldDate opens its calendar, and gives the focus back", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/FieldDate");
  const field = preview.getByRole("button", { name: "First day" });
  const panel = page.getByRole("dialog");

  await tabTo(page, field);
  await expect(field).toHaveAccessibleDescription("Wed, Oct 14, 2026");
  await page.keyboard.press("Enter");
  await expect(
    panel.getByRole("button", { name: "October 14, 2026" }),
  ).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Escape");
  await expect(panel).toBeHidden();
  await expect(field).toBeFocused();
  await expect(field).toHaveText("Wed, Oct 14, 2026");

  // On the day of the value again
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(panel).toBeHidden();
  await expect(field).toHaveText("Wed, Oct 21, 2026");
  await expect(field).toBeFocused();

  await tab(page);
  await page.keyboard.press("Enter");
  await expect(field).toHaveText("Pick a day");
  await expect(field).toBeFocused();
});
