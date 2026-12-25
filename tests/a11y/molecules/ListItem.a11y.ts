import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("ListItem is pressed as a whole, apart from its actions", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/ListItem");
  const status = preview.getByRole("status");
  const row = preview.getByRole("button", { name: "A button" });

  await tabTo(page, row);
  await expect(row).toHaveAccessibleDescription(/apart from its actions/);
  await page.keyboard.press("Enter");
  await page.keyboard.press("Space");
  await expect(status).toHaveText("Opened 2 times, edited 0 times");

  await tab(page);
  const edit = preview
    .getByRole("listitem")
    .filter({ hasText: "A button" })
    .getByRole("button", { name: "Edit" });
  await expect(edit).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Opened 2 times, edited 1 times");
});

test("ListItem shows its actions when it has the focus, in place of its tags", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/ListItem");
  const row = preview
    .getByRole("listitem")
    .filter({ hasText: "Paint the boat" });
  const actions = row.locator(".actions");
  const trailing = row.locator(".trailing");

  await expect(actions).toHaveCSS("opacity", "0");
  await tabTo(page, row.getByRole("checkbox"));
  await expect(actions).toHaveCSS("opacity", "1");
  await expect(trailing).toHaveCSS("opacity", "0");
  await tab(page);
  await expect(row.getByRole("button", { name: "Edit" })).toBeFocused();
});

test("ListItem opens its link with Enter", async ({ page }) => {
  const preview = await openPreview(page, "molecules/ListItem");
  await tabTo(page, preview.getByRole("link", { name: "A link" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#harbor$/);
});

test("ListItem is the label of its checkbox, wherever it's pressed", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/ListItem");
  const checkbox = preview.getByRole("checkbox", {
    name: "Lighthouse Its day changes",
  });

  await tabTo(page, checkbox);
  await expect(checkbox).toBeChecked();
  await page.keyboard.press("Space");
  await expect(checkbox).not.toBeChecked();
  // At its end, where nothing can be pressed
  await preview.getByText("12", { exact: true }).click({ force: true });
  await expect(checkbox).toBeChecked();
});
