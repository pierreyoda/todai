import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

const open = async (page: Parameters<typeof openPreview>[0]) => {
  const preview = await openPreview(page, "organisms/SortableList");
  return {
    preview,
    order: preview.getByRole("note"),
    handle: preview.getByRole("button", { name: "Reorder “To do”" }),
    told: page.locator("#sveltednd-live-region"),
  };
};

test("SortableList moves a row with Space and the arrows", async ({ page }) => {
  const { order, handle, told } = await open(page);
  await tabTo(page, handle);
  await page.keyboard.press("Space");
  await expect(told).toContainText("To do taken: position 1 of 4");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("ArrowDown");
  await expect(told).toHaveText("To do: position 3 of 4");
  await expect(order).toHaveText("Order: To do, In progress, In review, Done");
  await page.keyboard.press("Space");
  await expect(order).toHaveText("Order: In progress, In review, To do, Done");
  await expect(told).toHaveText("To do dropped: position 3 of 4");
  await expect(handle).toBeFocused();
});

test("SortableList puts a row back with Escape", async ({ page }) => {
  const { order, handle } = await open(page);
  await tabTo(page, handle);
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Escape");
  await expect(order).toHaveText("Order: To do, In progress, In review, Done");
  await expect(handle).toBeFocused();
});

test("SortableList moves a row at once with Alt", async ({ page }) => {
  const { preview, order, handle } = await open(page);
  await tabTo(page, handle);
  await page.keyboard.press("Alt+ArrowDown");
  await expect(order).toHaveText("Order: In progress, To do, In review, Done");
  await expect(preview.getByRole("status").first()).toHaveText(
    "To do: position 2 of 4",
  );
  await expect(handle).toBeFocused();
  await page.keyboard.press("Alt+ArrowUp");
  await expect(order).toHaveText("Order: To do, In progress, In review, Done");
  await expect(handle).toBeFocused();
});

test("SortableList moves a row with clicks only", async ({ page }) => {
  const { order, handle } = await open(page);
  await handle.hover();
  await handle.click();
  await expect(page.getByRole("menuitem", { name: "Move up" })).toBeDisabled();
  await page.getByRole("menuitem", { name: "Move to the bottom" }).click();
  await expect(order).toHaveText("Order: In progress, In review, Done, To do");
  await expect(page.getByRole("menu")).toBeHidden();
  await expect(handle).toBeFocused();
  // Again on the same handle: closed by it, too
  await handle.click();
  await expect(page.getByRole("menu")).toBeVisible();
  await handle.click();
  await expect(page.getByRole("menu")).toBeHidden();
});

test("SortableList in a row leaves the keys of its controls", async ({
  page,
}) => {
  const { preview } = await open(page);
  const places = preview.getByRole("list", { name: "Places" });
  const harbor = places.getByRole("group", { name: "Harbor" });
  await tabTo(page, harbor);
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Space");
  await expect(places.getByRole("listitem").nth(1)).toContainText("Harbor");
  await expect(harbor).toBeFocused();

  await tabTo(page, places.getByRole("button", { name: "Remove Harbor" }));
  await page.keyboard.press("Enter");
  await expect(places.getByRole("listitem")).toHaveCount(3);
});

test("SortableList is reordered by dragging a handle", async ({ page }) => {
  const { preview, order, handle } = await open(page);
  await handle.hover();
  await handle.dragTo(preview.getByText("In review").first(), {
    targetPosition: { x: 10, y: 18 },
  });
  await expect(order).toHaveText("Order: In progress, In review, To do, Done");
});
