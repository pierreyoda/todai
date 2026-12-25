import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("SegmentedControl is entered once by Tab, and changed by the arrows", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/SegmentedControl");
  const status = preview.getByRole("status");
  const group = preview.getByRole("radiogroup", { name: "View", exact: true });

  await tabTo(page, group.getByRole("radio", { name: "List" }));
  await page.keyboard.press("ArrowRight");
  await expect(group.getByRole("radio", { name: "Board" })).toBeFocused();
  await expect(status).toHaveText("Shown as board");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await expect(status).toHaveText("Shown as grid");

  await tab(page);
  const small = preview.getByRole("radiogroup", { name: "Small view" });
  await expect(small.getByRole("radio", { name: "Grid" })).toBeFocused();
});

test("SegmentedControl skips a disabled value", async ({ page }) => {
  const preview = await openPreview(page, "molecules/SegmentedControl");
  const group = preview.getByRole("radiogroup", {
    name: "People",
    exact: true,
  });
  await tabTo(page, group.getByRole("radio", { name: "Everyone" }));
  await page.keyboard.press("ArrowLeft");
  await expect(group.getByRole("radio", { name: "Mine" })).toBeChecked();
});
