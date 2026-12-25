import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ActionBar gives its actions to Tab, and Escape clears the selection", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/ActionBar");
  const bar = preview.getByRole("group", {
    name: "With the selected places",
    exact: true,
  });
  await expect(bar.getByRole("status")).toHaveText("2 selected");
  await tabTo(page, bar.getByRole("button", { name: "Move" }));
  await tab(page);
  await expect(bar.getByRole("button", { name: "Archive" })).toBeFocused();
  await tab(page);
  await expect(
    bar.getByRole("button", { name: "Clear the selection" }),
  ).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(bar).toBeHidden();
});
