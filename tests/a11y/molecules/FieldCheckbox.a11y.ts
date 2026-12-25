import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldCheckbox is changed by Space, or a click on its label", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/FieldCheckbox");
  const reefs = preview.getByRole("checkbox", { name: "I know the reefs" });
  await tabTo(page, reefs);
  await page.keyboard.press("Space");
  await expect(reefs).toBeChecked();
  await expect(preview.getByRole("alert")).toHaveCount(0);
  await preview.getByText("I know the reefs").click();
  await expect(reefs).not.toBeChecked();
});
