import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("SidebarToggle collapses and expands the side panel, and keeps the focus", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Sidebar");
  const panel = preview.getByRole("complementary").first();
  const collapse = panel.getByRole("button", {
    name: "Collapse the side panel",
  });
  await tabTo(page, collapse);
  await page.keyboard.press("Enter");
  await expect(panel).toHaveAttribute("data-sidebar", "collapsed");
  const expand = panel.getByRole("button", { name: "Expand the side panel" });
  await expect(expand).toBeFocused();
  await page.keyboard.press("Space");
  await expect(panel).toHaveAttribute("data-sidebar", "expanded");
});

test("SidebarSection is closed and opened by Enter and Space", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Sidebar");
  const panel = preview.getByRole("complementary").first();
  const toggle = panel.getByRole("button", { name: "Tags", exact: true });
  await tabTo(page, toggle);
  await page.keyboard.press("Enter");
  await expect(toggle).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("Space");
  await expect(toggle).toHaveAttribute("aria-expanded", "true");
  await tab(page);
  await expect(
    panel.getByRole("button", { name: "Create a tag" }),
  ).toBeFocused();
});

test("a collapsed Sidebar still leads to its pages, and hides what it has no room for", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Sidebar");
  const panel = preview.getByRole("complementary").nth(1);
  await tabTo(page, panel.getByRole("link", { name: /^Notes/ }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#notes$/);
  await expect(
    panel.getByRole("button", { name: "Create a tag" }),
  ).toBeHidden();
  await expect(
    panel.getByRole("button", { name: "Options for Harbor" }),
  ).toBeHidden();
});
