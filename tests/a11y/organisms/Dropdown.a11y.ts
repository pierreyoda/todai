import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Dropdown is opened, moved in and closed with the keyboard", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Dropdown");
  const button = preview.getByRole("button", { name: "Actions" });
  const menu = preview.getByRole("menu", { name: "Actions" });
  const item = (name: string) => menu.getByRole("menuitem", { name });

  await tabTo(page, button);
  await page.keyboard.press("Enter");
  await expect(item("Edit…")).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(item("Delete")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(item("Edit…")).toBeFocused();
  await page.keyboard.press("End");
  await expect(item("Delete")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();

  await page.keyboard.press("ArrowDown");
  await expect(item("Edit…")).toBeFocused();
  await tab(page);
  await expect(menu).toBeHidden();
  await expect(button).toBeFocused();
  await page.keyboard.press("ArrowUp");
  await expect(item("Delete")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Last action: Delete");
  await expect(button).toBeFocused();
});

test("Dropdown opens its submenus with the arrows", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Dropdown");
  const moveTo = preview.getByRole("menuitem", { name: "Move to" });
  const today = preview.getByRole("menuitem", { name: "Today" });

  await tabTo(page, preview.getByRole("button", { name: "Actions" }));
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await expect(moveTo).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(today).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(today).toBeHidden();
  await expect(moveTo).toBeFocused();

  // One level at a time
  await page.keyboard.press("Enter");
  await expect(today).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(today).toBeHidden();
  await expect(moveTo).toBeFocused();

  // The checked items leave it open
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowRight");
  const harbor = preview.getByRole("menuitemcheckbox", { name: "Harbor" });
  await expect(harbor).toBeFocused();
  await expect(harbor).toHaveAttribute("aria-checked", "true");
  await page.keyboard.press("Space");
  await expect(harbor).toHaveAttribute("aria-checked", "false");
  await expect(harbor).toBeFocused();
});

test("Dropdown goes to the next item starting with a letter", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Dropdown");
  const button = preview.getByRole("button", { name: "Sprints" });
  await tabTo(page, button);
  await page.keyboard.press("Enter");
  await expect(
    preview.getByRole("menuitemradio", { name: "Harbor" }),
  ).toBeFocused();
  for (const name of ["Lighthouse 3", "Lighthouse 2", "Lighthouse 1"]) {
    await page.keyboard.press("l");
    await expect(preview.getByRole("menuitemradio", { name })).toBeFocused();
  }
  await page.waitForTimeout(600);
  await page.keyboard.press("h");
  await expect(
    preview.getByRole("menuitemradio", { name: "Harbor" }),
  ).toBeFocused();
});

test("Dropdown opened by its parent gives the focus back", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Dropdown");
  const button = preview.getByRole("button", { name: "Open it" });
  await tabTo(page, button);
  await page.keyboard.press("Enter");
  const menu = preview.getByRole("menu", { name: "Opened by its parent" });
  await expect(menu).toBeFocused();
  await page.keyboard.press("ArrowDown");
  await expect(menu.getByRole("menuitem", { name: "Harbor" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();
});

test("Dropdown gives the focus back to a button with a tooltip", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Dropdown");
  const button = preview.getByRole("button", { name: "Sprints" });
  const tooltip = page.locator('body > [popover="manual"]');
  await tabTo(page, button);
  await expect(tooltip).toHaveText("Sprints");
  await page.keyboard.press("ArrowDown");
  await expect(
    preview.getByRole("menuitemradio", { name: "Harbor" }),
  ).toBeFocused();
  await expect(tooltip).toBeHidden();
  await page.keyboard.press("Escape");
  await expect(button).toBeFocused();
  await expect(tooltip).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(tooltip).toBeHidden();
  await expect(button).toBeFocused();
  expect(preview.errors).toEqual([]);
});
