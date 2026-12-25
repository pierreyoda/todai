import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldTokens adds and removes values with the keyboard", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/FieldTokens");
  const field = preview.getByRole("combobox", { name: "Tags" });
  const list = preview.getByRole("listbox", { name: "Tags" });
  await tabTo(page, field);
  await page.keyboard.type("li");
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Tags: harbor, lighthouse.")).toBeVisible();
  await expect(field).toHaveValue("");
  // Without those that it has
  await expect(list.getByRole("option")).toHaveText(["Pier", "Island"]);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(
    preview.getByText("Tags: harbor, lighthouse, pier."),
  ).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(list).toBeHidden();
  await page.keyboard.press("Backspace");
  await expect(preview.getByText("Tags: harbor, lighthouse.")).toBeVisible();

  const remove = preview.getByRole("button", { name: "Remove Harbor" }).first();
  await tabTo(page, remove);
  await page.keyboard.press("Enter");
  await expect(preview.getByText("Tags: lighthouse.")).toBeVisible();
  await expect(field).toBeFocused();
});

test("FieldTokens creates values, up to its maximum", async ({ page }) => {
  const preview = await openPreview(page, "organisms/FieldTokens");
  const field = preview.getByRole("combobox", { name: "Boats" });
  await tabTo(page, field);
  for (const name of ["Tern", "Gull"]) {
    await page.keyboard.type(name);
    await page.keyboard.press("Enter");
  }
  await expect(preview.getByText("Boats: Tern, Gull.")).toBeVisible();
  await page.keyboard.type("Puffin");
  await page.keyboard.press("Enter");
  await expect(preview.getByText("2 at most").first()).toBeVisible();
  await expect(preview.getByText("Boats: Tern, Gull.")).toBeVisible();
});
