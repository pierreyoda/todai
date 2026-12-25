import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldColor is changed by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldColor");
  const colors = preview.getByRole("radiogroup", { name: "Color" });
  await tabTo(page, colors.getByRole("radio", { name: "Red" }));
  await page.keyboard.press("Space");
  await expect(preview.getByRole("status")).toHaveText("#E5484D");
  await page.keyboard.press("ArrowRight");
  await expect(preview.getByRole("status")).toHaveText("#F76B15");
});
