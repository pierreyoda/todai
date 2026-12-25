import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Button is activated by Enter and Space", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Button");
  const status = preview.getByRole("status");

  await tabTo(page, preview.getByRole("button", { name: "primary" }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Pressed 1 times");
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "secondary" }),
  ).toBeFocused();
  await page.keyboard.press("Space");
  await expect(status).toHaveText("Pressed 2 times");
});

test("Button does nothing while pending", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Button");
  await tabTo(page, preview.getByRole("button", { name: "Pending" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Pressed 0 times");
});

test("Button with an href is a link that Enter opens", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Button");
  await tabTo(page, preview.getByRole("link", { name: "A link" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#calendar$/);
});
