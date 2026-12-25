import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldRadio is changed by the arrows, without its disabled options", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/FieldRadio");
  const boats = preview.getByRole("radiogroup", { name: "Boat", exact: true });
  await tabTo(page, boats.getByRole("radio", { name: "Sloop" }));
  await page.keyboard.press("ArrowDown");
  await expect(boats.getByRole("radio", { name: "Ketch" })).toBeChecked();
  await page.keyboard.press("ArrowDown");
  await expect(boats.getByRole("radio", { name: "Yawl" })).not.toBeChecked();
  await page.keyboard.press("ArrowUp");
  await expect(boats.getByRole("radio", { name: "Sloop" })).toBeChecked();
});

test("FieldRadio is named by the labels, and described by the rest", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/FieldRadio");
  const later = preview.getByRole("radio", { name: "Later", exact: true });
  await expect(later).toHaveAccessibleDescription("Once the fog is gone.");
  await preview.getByText("Once the fog is gone.").click();
  await expect(later).toBeChecked();
});
