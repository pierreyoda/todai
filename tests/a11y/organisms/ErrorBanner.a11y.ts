import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ErrorBanner lets Tab go to its actions, without taking the focus", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/ErrorBanner");
  await expect(page.locator("body")).toBeFocused();
  await tabTo(page, preview.getByRole("button", { name: "Try again" }));
  await tab(page);
  await expect(preview.getByRole("button", { name: "Dismiss" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Could not save the note")).toHaveCount(0);

  const again = preview.getByRole("button", { name: "Fail again" });
  await tabTo(page, again);
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Could not save the note")).toBeVisible();
  await expect(
    preview.getByRole("button", { name: "Dismiss" }),
  ).not.toBeFocused();
});
