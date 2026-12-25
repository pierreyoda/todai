import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Toaster gives and takes back the focus with F6 and Escape", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Toaster");
  const origin = preview.getByRole("button", { name: "Delete" });
  const toast = preview.getByRole("status").filter({ hasText: "Deleted" });

  // Nothing to go to
  await tabTo(page, origin);
  await page.keyboard.press("F6");
  await expect(origin).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(toast).toBeVisible();
  await expect(origin).toBeFocused();
  for (const key of ["F6", "Escape"]) {
    await page.keyboard.press("F6");
    await expect(toast).toBeFocused();
    await page.keyboard.press(key);
    await expect(origin).toBeFocused();
  }
});

test("Toaster keeps a message while it has the focus", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Toaster");
  const origin = preview.getByRole("button", { name: "Delete" });
  const toast = preview.getByRole("status").filter({ hasText: "Deleted" });
  await tabTo(page, origin);
  await page.keyboard.press("Enter");
  await page.keyboard.press("F6");
  // Longer than it's shown for
  await page.waitForTimeout(3500);
  await expect(toast).toBeFocused();

  await tab(page);
  await expect(toast.getByRole("button", { name: "Undo" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(preview.locator("[data-undone]")).toHaveText("Undone 1 times");
  await expect(toast).toHaveCount(0);
  await expect(origin).toBeFocused();
});

test("Toaster goes to the last message, then to the one left", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Toaster");
  await tabTo(page, preview.getByRole("button", { name: "Delete" }));
  await page.keyboard.press("Enter");
  await tab(page);
  await page.keyboard.press("Enter");
  await page.keyboard.press("F6");
  const failed = preview.getByRole("alert");
  await expect(failed).toBeFocused();
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(failed).toHaveCount(0);
  await expect(
    preview.getByRole("status").filter({ hasText: "Deleted" }),
  ).toBeFocused();
});
