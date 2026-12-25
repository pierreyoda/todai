import { expect, test } from "@playwright/test";
import { tabTo } from "../preview";
import { openApp } from "./openApp";

test("the theme is chosen with the arrows, applies at once, and is kept", async ({
  page,
}) => {
  await openApp(page, "/");
  await tabTo(page, page.getByRole("link", { name: "Appearance" }));
  await page.keyboard.press("Enter");
  // A new page: the focus is on its title, from where Tab goes on
  await expect(
    page.getByRole("heading", { name: "Appearance", level: 1 }),
  ).toBeFocused();

  const root = page.locator("html");
  const dark = page.getByRole("radio", { name: "Dark" });
  await tabTo(page, dark);
  await expect(dark).toBeChecked();
  await expect(root).toHaveAttribute("data-theme", "dark");

  await page.keyboard.press("ArrowUp");
  const light = page.getByRole("radio", { name: "Light" });
  await expect(light).toBeFocused();
  await expect(light).toBeChecked();
  await expect(root).toHaveAttribute("data-theme", "light");

  await page.reload();
  await expect(light).toBeChecked();
  await expect(root).toHaveAttribute("data-theme", "light");
});

test("the System theme follows the one of the computer", async ({ page }) => {
  await page.emulateMedia({ colorScheme: "dark" });
  await openApp(page, "/settings/appearance");
  const system = page.getByRole("radio", { name: "System" });
  await tabTo(page, page.getByRole("radio", { name: "Dark" }));
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("ArrowUp");
  await expect(system).toBeChecked();

  const root = page.locator("html");
  await expect(root).toHaveAttribute("data-theme", "dark");
  await page.emulateMedia({ colorScheme: "light" });
  await expect(root).toHaveAttribute("data-theme", "light");
});
