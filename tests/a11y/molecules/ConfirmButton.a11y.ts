import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ConfirmButton acts only once confirmed", async ({ page }) => {
  const preview = await openPreview(page, "molecules/ConfirmButton");
  const count = preview.locator("[data-count]");

  await tabTo(
    page,
    preview.getByRole("button", { name: "Delete", exact: true }),
  );
  await page.keyboard.press("Enter");
  const confirm = preview.getByRole("button", { name: "Confirm", exact: true });
  await expect(confirm).toBeFocused();
  await expect(count).toHaveText("Done 0 times");
  await page.keyboard.press("Space");
  await expect(count).toHaveText("Done 1 times");
  await expect(confirm).toHaveCount(0);
});

test("ConfirmButton gives up with Escape, or when it's left", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/ConfirmButton");
  const button = preview.getByRole("button", { name: "Delete", exact: true });
  const confirm = preview.getByRole("button", { name: "Confirm", exact: true });

  await tabTo(page, button);
  await page.keyboard.press("Enter");
  await expect(confirm).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(confirm).toBeFocused();
  await tab(page);
  await expect(button).toBeVisible();
  await expect(preview.locator("[data-count]")).toHaveText("Done 0 times");
});

test("ConfirmButton keeps the name of what it's about", async ({ page }) => {
  const preview = await openPreview(page, "molecules/ConfirmButton");
  await tabTo(page, preview.getByRole("button", { name: "Delete the backup" }));
  await page.keyboard.press("Enter");
  await expect(
    preview.getByRole("button", { name: "Confirm: Delete the backup" }),
  ).toBeFocused();
});
