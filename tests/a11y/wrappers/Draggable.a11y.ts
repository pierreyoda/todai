import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Draggable goes to another DropZone from the keyboard", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/Draggable");
  const harbor = preview.getByRole("group", { name: "Harbor" }).first();
  const lighthouse = preview.getByRole("group", { name: "Lighthouse" }).first();
  const told = page.locator("#sveltednd-live-region");

  await tabTo(page, harbor.getByRole("group", { name: "Paint the door" }));
  await page.keyboard.press("Space");
  await expect(told).toContainText("Paint the door taken: Harbor");
  await page.keyboard.press("ArrowDown");
  await expect(told).toHaveText("Paint the door: Lighthouse");
  await page.keyboard.press("Space");
  await expect(told).toHaveText("Paint the door dropped: Lighthouse");
  await expect(lighthouse).toContainText("Paint the door");
  await expect(
    lighthouse.getByRole("group", { name: "Paint the door" }),
  ).toBeFocused();
});

test("Draggable is moved by its handle, and put back by Escape", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/Draggable");
  const handle = preview.getByRole("button", {
    name: "Reorder “Paint the door”",
  });
  const harbor = preview.getByRole("group", { name: "Harbor" }).last();

  await tabTo(page, handle);
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowDown");
  // The focus stays on what's being moved
  await page.keyboard.press("Tab");
  await expect(handle).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#sveltednd-live-region")).toHaveText(
    "Paint the door is back in its place",
  );
  await expect(harbor).toContainText("Paint the door");
  await expect(handle).toBeFocused();
});
