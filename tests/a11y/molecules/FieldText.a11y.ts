import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldText tells its error as the text changes", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldText");
  const name = preview.getByRole("textbox", { name: "Name" });
  await tabTo(page, name);
  await page.keyboard.type("A lighthouse on a very high cliff");
  await expect(preview.getByRole("alert")).toHaveText("Too long");
  await expect(name).toHaveAccessibleDescription(/Too long/);
  await expect(name).toBeFocused();
});
