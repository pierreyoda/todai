import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldCombobox searches and picks with the keyboard", async ({ page }) => {
  const preview = await openPreview(page, "organisms/FieldCombobox");
  const field = preview.getByRole("combobox", { name: "Place" });
  const list = preview.getByRole("listbox", { name: "Place" });
  const option = (name: string) => list.getByRole("option", { name });
  const isActive = async (name: string) =>
    expect(field).toHaveAttribute(
      "aria-activedescendant",
      (await option(name).getAttribute("id")) ?? "",
    );

  await tabTo(page, field);
  await expect(list).toBeHidden();
  await page.keyboard.press("ArrowDown");
  await expect(option("Lighthouse")).toHaveAttribute("aria-selected", "true");
  await isActive("Lighthouse");
  await page.keyboard.press("ArrowUp");
  await isActive("Harbor");
  await page.keyboard.press("ArrowUp");
  await isActive("Buoy 20");
  await expect(option("Buoy 20")).toBeInViewport();
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await expect(field).toHaveValue("Lighthouse");

  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("jetee");
  await expect(list.getByRole("option")).toHaveCount(1);
  await page.keyboard.press("Enter");
  await expect(list).toBeHidden();
  await expect(field).toHaveValue("Jetée");
  await expect(field).toBeFocused();
  await expect(preview.getByText("Place: jetty")).toBeVisible();

  // What isn't picked is dropped, and an empty field has no value
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("nothing like it");
  await expect(field).toHaveAttribute("aria-expanded", "false");
  await tab(page);
  await expect(field).toHaveValue("Jetée");
  await tabTo(page, field);
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Backspace");
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Place: none")).toBeVisible();
});

test("FieldCombobox creates what's typed", async ({ page }) => {
  const preview = await openPreview(page, "organisms/FieldCombobox");
  const field = preview.getByRole("combobox", { name: "Boat" });
  await tabTo(page, field);
  await page.keyboard.type("Tern");
  await expect(
    preview.getByRole("option", { name: "Create “Tern”" }),
  ).toBeVisible();
  await page.keyboard.press("Enter");
  await expect(field).toHaveValue("Tern");
  await expect(preview.getByText("boat: Tern")).toBeVisible();
});

test("FieldCombobox keeps Escape from its modal", async ({ page }) => {
  const preview = await openPreview(page, "organisms/FieldCombobox");
  await tabTo(page, preview.getByRole("button", { name: "Open", exact: true }));
  await page.keyboard.press("Enter");
  const modal = preview.getByRole("dialog", { name: "Move the boat" });
  await tabTo(page, modal.getByRole("combobox", { name: "To" }));
  await page.keyboard.press("ArrowDown");
  await expect(modal.getByRole("listbox")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(modal.getByRole("listbox")).toBeHidden();
  await expect(modal).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
});
