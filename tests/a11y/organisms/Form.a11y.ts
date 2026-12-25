import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Form is sent by Enter in a text field, or by its button", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Form");
  const status = preview.getByRole("status").first();

  await tabTo(page, preview.getByRole("textbox", { name: "Name of the boat" }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Sent 1 times");

  // A new line in a long text
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Sent 1 times");
  await tab(page);
  await tab(page);
  await expect(preview.getByRole("button", { name: "Save" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Sent 2 times");
});

test("Form is sent by a button out of it", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Form");
  await tabTo(page, preview.getByRole("button", { name: "Create" }));
  await page.keyboard.press("Space");
  await expect(preview.getByRole("status").first()).toHaveText("Sent 1 times");
});

test("Form isn't sent again while pending", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Form");
  await tabTo(page, preview.getByRole("textbox", { name: "Name of the lamp" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status").first()).toHaveText("Sent 0 times");
});
