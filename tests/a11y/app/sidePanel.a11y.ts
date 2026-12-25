import { expect, test } from "@playwright/test";
import { tabTo } from "../preview";
import { openApp } from "./openApp";

test("the side panel stays from a page to the next, and the focus goes to the page", async ({
  page,
}) => {
  await openApp(page, "/");
  const panel = page.getByRole("complementary", { name: "Side panel" });
  const element = await panel.elementHandle();
  await tabTo(page, panel.getByRole("link", { name: "Backups" }));
  await page.keyboard.press("Enter");
  await expect(page.getByRole("heading", { level: 1 })).toBeFocused();
  await expect(panel.getByRole("link", { name: "Backups" })).toHaveAttribute(
    "aria-current",
    "page",
  );
  expect(await element?.evaluate((it) => it.isConnected)).toBe(true);
  // Only for the pages that they filter
  await expect(panel.getByRole("button", { name: "Tags" })).toHaveCount(0);
});

test("a tag is renamed from its menu with the keyboard, and gets the focus back", async ({
  page,
}) => {
  await openApp(page, "/");
  const panel = page.getByRole("complementary", { name: "Side panel" });
  await tabTo(page, panel.getByRole("button", { name: /^Docs/ }));
  await page.keyboard.press("Shift+F10");
  await expect(page.getByRole("menuitem", { name: "Rename" })).toBeVisible();
  // First of the menu
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  const field = panel.getByRole("textbox", { name: 'Name of tag "Docs"' });
  await expect(field).toBeFocused();
  await field.fill("Guides");
  await page.keyboard.press("Enter");
  await expect(panel.getByRole("button", { name: /^Guides/ })).toBeFocused();
});

test("a tag picked in the side panel is pressed", async ({ page }) => {
  await openApp(page, "/backlog");
  const panel = page.getByRole("complementary", { name: "Side panel" });
  const tag = panel.getByRole("button", { name: /^Docs/ });
  await tabTo(page, tag);
  await page.keyboard.press("Space");
  await expect(tag).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Space");
  await expect(tag).toHaveAttribute("aria-pressed", "false");
});
