import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("TextArea adds lines, and Tab leaves it", async ({ page }) => {
  const preview = await openPreview(page, "atoms/TextArea");
  const area = preview.getByRole("textbox", { name: "Monospace" });
  await tabTo(page, area);
  await page.keyboard.press("Enter");
  await expect(area).toHaveValue(/\n/);
  await tab(page);
  await expect(preview.getByRole("textbox", { name: "Growing" })).toBeFocused();
});

test("TextArea grows with its text", async ({ page }) => {
  const preview = await openPreview(page, "atoms/TextArea");
  const area = preview.getByRole("textbox", { name: "Growing" });
  const heightOf = async () => (await area.boundingBox())?.height ?? 0;
  const before = await heightOf();
  await tabTo(page, area);
  for (let i = 0; i < 4; i++) await page.keyboard.press("Enter");
  await expect.poll(heightOf).toBeGreaterThanOrEqual(before + 24 * 4 - 1);
});
