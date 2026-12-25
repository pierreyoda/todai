import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Tabs show a content as the arrows, Home and End move", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Tabs");
  const list = preview.getByRole("tablist", { name: "Parts of the harbor" });
  const tabOf = (name: string) => list.getByRole("tab", { name });
  const panel = preview.getByRole("tabpanel").first();

  await tabTo(page, tabOf("Notes"));
  await page.keyboard.press("ArrowRight");
  await expect(tabOf("Days")).toBeFocused();
  await expect(tabOf("Days")).toHaveAttribute("aria-selected", "true");
  await expect(panel).toHaveText("The content of days");
  // Past the disabled one, then back to the first
  await page.keyboard.press("ArrowRight");
  await expect(tabOf("Boats")).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(tabOf("Notes")).toBeFocused();
  await page.keyboard.press("End");
  await expect(tabOf("Boats")).toBeFocused();
  await page.keyboard.press("Home");
  await expect(panel).toHaveText("The content of notes");

  await tab(page);
  await expect(panel).toBeFocused();
  await tab(page, { back: true });
  await expect(tabOf("Notes")).toBeFocused();
});

test("Tabs can keep what's typed in their contents", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Tabs");
  const field = preview.getByRole("textbox", { name: "Name of the notes" });
  await tabTo(page, field);
  await page.keyboard.type("Lamp");

  const list = preview.getByRole("tablist", { name: "Kept parts" });
  // Back to its content, then to its tab
  await tab(page, { back: true });
  await tab(page, { back: true });
  await expect(list.getByRole("tab", { name: "Notes" })).toBeFocused();
  await page.keyboard.press("ArrowRight");
  await expect(field).toBeHidden();
  await page.keyboard.press("ArrowLeft");
  await expect(field).toHaveValue("Lamp");
});
