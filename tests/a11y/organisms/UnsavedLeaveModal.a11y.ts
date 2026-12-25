import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("UnsavedLeaveModal stays by default, and leaves when asked", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/UnsavedLeaveModal");
  const status = preview.getByText("Still here");
  const button = preview.getByRole("button", { name: "Leave", exact: true });
  await tabTo(page, button);
  await page.keyboard.press("Enter");
  const dialog = preview.getByRole("alertdialog");
  await expect(dialog.getByRole("button", { name: "Stay" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(status).toBeVisible();
  await expect(button).toBeFocused();

  await page.keyboard.press("Enter");
  await tab(page);
  await expect(
    dialog.getByRole("button", { name: "Leave anyway" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Left", { exact: true })).toBeVisible();
});
