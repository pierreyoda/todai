import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ScrollArea without a control is scrolled by the arrows", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/ScrollArea");
  const area = preview.getByRole("region", { name: "Without a control" });
  await tabTo(page, area);
  // Held: WebKit only scrolls while the key is down
  await page.keyboard.down("ArrowDown");
  await expect
    .poll(() => area.evaluate((el) => el.scrollTop))
    .toBeGreaterThan(0);
  await page.keyboard.up("ArrowDown");
});

test("a horizontal ScrollArea is scrolled by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "wrappers/ScrollArea");
  const area = preview.getByRole("region", { name: "Columns" });
  await tabTo(page, area);
  // Held: WebKit only scrolls while the key is down
  await page.keyboard.down("ArrowRight");
  await expect
    .poll(() => area.evaluate((el) => el.scrollLeft))
    .toBeGreaterThan(0);
  await page.keyboard.up("ArrowRight");
});

test("ScrollArea with controls, or with nothing to scroll, has no focus of its own", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/ScrollArea");
  await tabTo(page, preview.getByRole("region", { name: "Fading" }));
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "Button 1", exact: true }),
  ).toBeFocused();
  await expect(
    preview.getByRole("region", { name: "Without anything to scroll" }),
  ).not.toHaveAttribute("tabindex");
});
