import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldTextArea adds lines, and Tab leaves it", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldTextArea");
  const goal = preview.getByRole("textbox", { name: "Goal" });
  await tabTo(page, goal);
  await page.keyboard.type("a");
  await page.keyboard.press("Enter");
  await expect(goal).toHaveValue("a\n");
  await tab(page);
  await expect(preview.getByRole("textbox", { name: "Log" })).toBeFocused();
});
