import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Modal keeps the focus, and gives it back", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Modal");
  const button = preview.getByRole("button", { name: "sm" });
  const modal = preview.getByRole("dialog", { name: "Size sm" });

  await tabTo(page, button);
  await page.keyboard.press("Enter");
  await expect(modal).toBeVisible();
  await expect(modal.getByRole("button", { name: "Close" })).toBeFocused();
  for (let i = 0; i < 4; i++) {
    await tab(page);
    // On it, or out of the page, but never behind it
    await expect(preview.locator("button:focus", { hasText: /./ })).toHaveCount(
      0,
    );
  }
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
  await expect(button).toBeFocused();
});

test("Modal sends its form with Enter", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Modal");
  await tabTo(page, preview.getByRole("button", { name: "A form" }));
  await page.keyboard.press("Enter");
  const modal = preview.getByRole("dialog", { name: "Edit the harbor" });
  await tabTo(page, modal.getByRole("textbox", { name: "Name" }));
  await page.keyboard.type("Pier");
  await page.keyboard.press("Enter");
  await expect(modal).toBeHidden();
  await expect(preview.getByRole("status")).toContainText("Saved: ");
  await expect(preview.getByRole("status")).toContainText("Pier");
});

test("Modal leaves Escape to a menu open in it", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Modal");
  await tabTo(page, preview.getByRole("button", { name: "A form" }));
  await page.keyboard.press("Enter");
  const modal = preview.getByRole("dialog", { name: "Edit the harbor" });
  const menuButton = modal.getByRole("button", { name: "A menu" });
  await tabTo(page, menuButton);
  await page.keyboard.press("ArrowDown");
  await expect(
    modal.getByRole("menuitem", { name: "Lighthouse" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(modal.getByRole("menu")).toBeHidden();
  await expect(modal).toBeVisible();
  await expect(menuButton).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
});

test("Modal scrolls with the keyboard between its title and its actions", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Modal");
  await tabTo(page, preview.getByRole("button", { name: "A long content" }));
  await page.keyboard.press("Enter");
  const modal = preview.getByRole("dialog", { name: "A long story" });
  await tabTo(page, modal.locator('[tabindex="0"]'));
  await page.keyboard.press("End");
  await expect(modal.getByText("Day 40")).toBeInViewport();
  await expect(modal.getByRole("heading")).toBeInViewport();
  await tab(page);
  await expect(
    modal.getByRole("button", { name: "Close the book" }),
  ).toBeFocused();
});

test("Modal asks before closing", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Modal");
  await tabTo(page, preview.getByRole("button", { name: "Asked before" }));
  await page.keyboard.press("Enter");
  const modal = preview.getByRole("dialog", { name: "Not saved yet" });
  await page.keyboard.press("Escape");
  await expect(preview.getByText("asked 1 times")).toBeAttached();
  await expect(modal).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
});
