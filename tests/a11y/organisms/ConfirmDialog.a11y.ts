import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ConfirmDialog starts on its safest button", async ({ page }) => {
  const preview = await openPreview(page, "organisms/ConfirmDialog");
  const status = preview.getByRole("status");

  await tabTo(page, preview.getByRole("button", { name: "Neutral" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("button", { name: "Open" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Confirmed 1 times");

  const danger = preview.getByRole("button", { name: "Danger" });
  await tabTo(page, danger);
  await page.keyboard.press("Enter");
  const dialog = preview.getByRole("alertdialog", {
    name: "Delete the lighthouse?",
  });
  await expect(dialog).toHaveAccessibleDescription(/can't be undone/);
  await expect(dialog.getByRole("button", { name: "Cancel" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(dialog).toBeHidden();
  await expect(danger).toBeFocused();
  await expect(status).toHaveText("Confirmed 1 times");

  await page.keyboard.press("Enter");
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Confirmed 2 times");
});

test("ConfirmDialog can't be left while pending", async ({ page }) => {
  const preview = await openPreview(page, "organisms/ConfirmDialog");
  await tabTo(page, preview.getByRole("button", { name: "Pending" }));
  await page.keyboard.press("Enter");
  const dialog = preview.getByRole("alertdialog");
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Enter");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeVisible();
  await expect(preview.getByText("Confirmed 0 times")).toBeAttached();
});
