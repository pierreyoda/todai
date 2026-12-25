import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldSwitch is changed by Space, or a click on its label", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/FieldSwitch");
  const light = preview.getByRole("switch", { name: "Turn the light on" });
  await tabTo(page, light);
  await page.keyboard.press("Space");
  await expect(light).toBeChecked();
  await preview.getByText("Turn the light on").click();
  await expect(light).not.toBeChecked();
});

test("FieldSwitch does nothing while pending", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldSwitch");
  const pending = preview.getByRole("switch", { name: "Pending" });
  await tabTo(page, pending);
  await page.keyboard.press("Space");
  await expect(pending).toBeChecked();
});
