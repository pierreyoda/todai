import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("TreeList opens, closes and selects its items", async ({ page }) => {
  const preview = await openPreview(page, "organisms/TreeList");
  const tree = preview.getByRole("tree", { name: "Places", exact: true });
  const item = (name: string) => tree.getByRole("treeitem", { name });

  // Enters on the selected one
  await tabTo(page, item("Crane"));
  await page.keyboard.press("ArrowDown");
  await expect(item("Dock")).toBeFocused();
  await expect(item("Dock")).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("ArrowRight");
  await expect(item("Dock")).toHaveAttribute("aria-expanded", "true");
  await page.keyboard.press("ArrowRight");
  await expect(item("Rope")).toBeFocused();
  await expect(item("Rope")).toHaveAttribute("aria-level", "3");
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("status")).toHaveText("Selected: rope");

  await page.keyboard.press("ArrowLeft");
  await expect(item("Dock")).toBeFocused();
  await page.keyboard.press("ArrowLeft");
  await expect(item("Rope")).toHaveCount(0);

  await page.keyboard.press("l");
  await expect(item("Lighthouse")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(item("Harbor")).toBeFocused();

  // A single stop
  await tab(page);
  await expect(
    preview
      .getByRole("tree", { name: "More places" })
      .getByRole("treeitem", { name: "Harbor" }),
  ).toBeFocused();
});
