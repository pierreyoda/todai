import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Page without a control is scrolled by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "wrappers/Page");
  const area = preview.getByRole("region", { name: "Page md" });
  await tabTo(page, area);
  // Held: WebKit only scrolls while the key is down
  await page.keyboard.down("ArrowDown");
  await expect
    .poll(() => area.evaluate((el) => el.scrollTop))
    .toBeGreaterThan(0);
  await page.keyboard.up("ArrowDown");
});
