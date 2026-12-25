import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ButtonGroup lets Tab move between its buttons", async ({ page }) => {
  const preview = await openPreview(page, "molecules/ButtonGroup");
  const group = preview.getByRole("group", { name: "Period" });
  await tabTo(page, group.getByRole("button", { name: "Day" }));
  await tab(page);
  await expect(group.getByRole("button", { name: "Week" })).toBeFocused();
  await tab(page, { back: true });
  await expect(group.getByRole("button", { name: "Day" })).toBeFocused();
});
