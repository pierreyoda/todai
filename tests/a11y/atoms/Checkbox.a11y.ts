import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Checkbox is changed by Space", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Checkbox");
  const all = preview.getByRole("checkbox", { name: "All" });
  const second = preview.getByRole("checkbox", { name: "Second" });
  const isPartial = () =>
    all.evaluate((el) => (el as HTMLInputElement).indeterminate);
  expect(await isPartial()).toBe(true);

  await tabTo(page, all);
  await page.keyboard.press("Space");
  await expect(all).toBeChecked();
  await expect(second).toBeChecked();
  await tabTo(page, second);
  await page.keyboard.press("Space");
  await expect(second).not.toBeChecked();
  expect(await isPartial()).toBe(true);
});

test("Checkbox with aria-disabled keeps its value, but is told", async ({
  page,
}) => {
  const preview = await openPreview(page, "atoms/Checkbox");
  const checkbox = preview.getByRole("checkbox", { name: "Tells why" });
  await tabTo(page, checkbox);
  await page.keyboard.press("Space");
  await expect(preview.getByRole("status")).toHaveText("Told 1 times");
  await expect(checkbox).toBeChecked();
});
