import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FilterBar removes its filters, then gives the focus to its search", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/FilterBar");
  const bar = preview.getByRole("search", { name: "Filter the tickets" });
  const clear = bar.getByRole("button", { name: "Clear filters" });

  await tabTo(page, bar.getByRole("button", { name: "Remove Harbor" }));
  await page.keyboard.press("Enter");
  await expect(bar.getByText("Harbor")).toHaveCount(0);

  await tabTo(page, clear);
  await page.keyboard.press("Enter");
  await expect(clear).toHaveCount(0);
  await expect(bar.getByRole("searchbox")).toBeFocused();
});
