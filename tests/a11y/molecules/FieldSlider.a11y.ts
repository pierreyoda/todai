import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldSlider is changed by the arrows, Home and End", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldSlider");
  const light = preview.getByRole("slider", { name: "Light" });
  await tabTo(page, light);
  await page.keyboard.press("ArrowRight");
  await expect(light).toHaveAttribute("aria-valuetext", "70%");
  await page.keyboard.press("End");
  await expect(light).toHaveValue("100");
  await page.keyboard.press("Home");
  await expect(light).toHaveValue("0");
});
