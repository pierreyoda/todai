import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Slider is changed by the arrows, Home and End", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Slider");
  const status = preview.getByRole("status");
  await tabTo(page, preview.getByRole("slider", { name: "Light" }));
  await page.keyboard.press("ArrowRight");
  await expect(status).toHaveText("45");
  await page.keyboard.press("ArrowDown");
  await expect(status).toHaveText("40");
  await page.keyboard.press("End");
  await expect(status).toHaveText("100");
  await page.keyboard.press("Home");
  await expect(status).toHaveText("0");
});
