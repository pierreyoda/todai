import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("IconButton is activated by Enter and Space", async ({ page }) => {
  const preview = await openPreview(page, "atoms/IconButton");
  await tabTo(page, preview.getByRole("button", { name: "Edit" }));
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await expect(preview.getByRole("status")).toHaveText("Pressed 2 times");
});

test("IconButton tells whether it's pressed", async ({ page }) => {
  const preview = await openPreview(page, "atoms/IconButton");
  const urgent = preview.getByRole("button", { name: "Urgent" });
  await expect(urgent).toHaveAttribute("aria-pressed", "true");
  await tabTo(page, urgent);
  await page.keyboard.press("Space");
  await expect(urgent).toHaveAttribute("aria-pressed", "false");
});

test("IconButton does nothing while pending", async ({ page }) => {
  const preview = await openPreview(page, "atoms/IconButton");
  await tabTo(page, preview.getByRole("button", { name: "Adding" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Pressed 0 times");
});

test("IconButton shows its label once focused, until Escape", async ({
  page,
}) => {
  const preview = await openPreview(page, "atoms/IconButton");
  await tabTo(page, preview.getByRole("button", { name: "Edit" }));
  const tooltip = page.locator("[popover]", { hasText: "Edit" });
  await expect(tooltip).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tooltip).toBeHidden();
});

test("IconButton with an href is a link that Enter opens", async ({ page }) => {
  const preview = await openPreview(page, "atoms/IconButton");
  await tabTo(page, preview.getByRole("link", { name: "Open" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#harbor$/);
});
