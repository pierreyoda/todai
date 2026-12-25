import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("A block of Code that's too long takes the focus, and the arrows scroll it", async ({
  page,
}) => {
  const preview = await openPreview(page, "atoms/Code");
  const block = preview.getByLabel("Path");
  await tabTo(page, block);
  await page.keyboard.press("ArrowRight");
  await expect
    .poll(() => block.evaluate((el) => el.scrollLeft))
    .toBeGreaterThan(0);
  // The others are shown whole
  await expect(preview.locator("pre[tabindex]")).toHaveCount(1);
});
