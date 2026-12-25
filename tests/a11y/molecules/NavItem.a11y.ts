import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("NavItem with a page is opened by Enter", async ({ page }) => {
  const preview = await openPreview(page, "molecules/NavItem");
  await tabTo(page, preview.getByRole("link", { name: /^Backlog/ }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#backlog$/);
});

test("NavItem without a page is pressed by Enter and Space", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/NavItem");
  const status = preview.getByRole("status");
  await tabTo(page, preview.getByRole("button", { name: /^Pull/ }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Pulled 1 times");
  await page.keyboard.press("Space");
  await expect(status).toHaveText("Pulled 2 times");
});

test("NavItem is selected with the keyboard, and shows its action with the focus", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/NavItem");
  const tag = preview.getByRole("button", { name: /^Night/ });
  await tabTo(page, tag);
  await page.keyboard.press("Space");
  await expect(tag).toHaveAttribute("aria-pressed", "true");
  await tab(page);
  const action = preview.getByRole("button", { name: "Options for Night" });
  await expect(action).toBeFocused();
  await expect(action.locator("..")).toHaveCSS("opacity", "1");
});

test("a collapsed NavItem tells its label in a tooltip with the focus", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/NavItem");
  await tabTo(page, preview.getByRole("link", { name: /^Today/ }).last());
  await expect(page.locator("[popover]:popover-open")).toContainText("Today");
});
