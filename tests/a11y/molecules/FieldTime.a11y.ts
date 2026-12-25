import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldTime is typed, or changed by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldTime");
  const time = preview.getByRole("spinbutton", { name: "Departure" });
  const status = preview.getByRole("status");
  await tabTo(page, time);
  await page.keyboard.press("ArrowUp");
  await expect(status).toHaveText("09:45");
  await time.selectText();
  await page.keyboard.type("6h07 pm");
  await expect(status).toHaveText("18:07");
  await tab(page);
  await expect(time).toHaveValue("18:07");
});
