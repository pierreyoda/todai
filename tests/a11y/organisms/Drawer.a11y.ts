import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Drawer is opened and closed with the keyboard", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Drawer");
  const drawer = preview.getByRole("dialog", { name: "Lighthouse" });
  for (const name of ["Right", "Left"]) {
    const button = preview.getByRole("button", { name });
    await tabTo(page, button);
    await page.keyboard.press("Enter");
    await tabTo(page, drawer.getByRole("button", { name: "Done" }));
    await page.keyboard.press("Escape");
    await expect(drawer).toBeHidden();
    await expect(button).toBeFocused();
  }
});
