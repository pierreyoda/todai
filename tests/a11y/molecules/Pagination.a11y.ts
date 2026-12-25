import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Pagination goes from page to page with the keyboard", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/Pagination");
  const status = preview.getByRole("status");
  const nav = preview.getByRole("navigation", { name: "Pages", exact: true });
  const next = nav.getByRole("button", { name: "Next page" });

  await tabTo(page, nav.getByRole("button", { name: "Page 3", exact: true }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Page 3 of 12");
  await tabTo(page, next);
  // Still focused at the end, where it does nothing
  for (let i = 0; i < 10; i++) await page.keyboard.press("Space");
  await expect(status).toHaveText("Page 12 of 12");
  await expect(next).toBeFocused();
  await tab(page, { back: true });
  await expect(nav.getByRole("button", { name: "Page 12" })).toBeFocused();
});
