import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldDuration is typed, or changed by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldDuration");
  const crossing = preview.getByRole("spinbutton", { name: "Crossing" });
  const status = preview.getByRole("status");
  await tabTo(page, crossing);
  await page.keyboard.press("ArrowDown");
  await expect(crossing).toHaveValue("1h 15min");
  await crossing.selectText();
  await page.keyboard.type("2.5h");
  await expect(status).toHaveText("150 minutes");
  await tab(page);
  await expect(crossing).toHaveValue("2h 30min");
});
