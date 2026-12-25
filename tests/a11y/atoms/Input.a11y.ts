import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Input takes a text, and Tab leaves it", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Input");
  const input = preview.getByRole("textbox", { name: "With a button" });
  await tabTo(page, input);
  await page.keyboard.type("s");
  await expect(input).toHaveValue(/s/);
  await tab(page);
  const clear = preview.getByRole("button", { name: "Clear" });
  await expect(clear).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(input).toHaveValue("");
});

test("Input is focused by a click on what surrounds it", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Input");
  const input = preview.getByRole("textbox", { name: "With an icon" });
  const box = await input.boundingBox();
  if (!box) throw new Error("not shown");
  await page.mouse.click(box.x - 10, box.y + box.height / 2);
  await expect(input).toBeFocused();
});
