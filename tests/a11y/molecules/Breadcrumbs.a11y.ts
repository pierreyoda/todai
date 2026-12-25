import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Breadcrumbs opens a link with Enter, and not the current page", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/Breadcrumbs");
  const nav = preview.getByRole("navigation", {
    name: "Breadcrumbs",
    exact: true,
  });
  await tabTo(page, nav.getByRole("link", { name: "Harbor" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#harbor$/);
  await tab(page);
  const narrow = preview.getByRole("navigation", { name: "Narrow" });
  await expect(narrow.getByRole("link", { name: "Chantiers" })).toBeFocused();
});
