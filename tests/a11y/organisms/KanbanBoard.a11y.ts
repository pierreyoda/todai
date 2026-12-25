import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("KanbanBoard moves a card between its columns with the arrows", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/KanbanBoard");
  const board = preview.getByRole("region", { name: "Works" });
  const card = board.getByRole("group", { name: "Paint the door" });
  const column = (name: string) => board.getByRole("region", { name });
  const told = page.locator("#sveltednd-live-region");

  await tabTo(page, card);
  await page.keyboard.press("Space");
  await expect(told).toContainText(
    "Paint the door taken: To do, position 1 of 2",
  );
  // Without a column on its left, it stays there
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowRight");
  await expect(told).toHaveText("Paint the door: Urgent");
  await page.keyboard.press("ArrowRight");
  await expect(told).toHaveText("Paint the door: Doing, position 2 of 2");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("ArrowRight");
  await expect(told).toHaveText("Paint the door: Done, position 2 of 2");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("ArrowLeft");
  await page.keyboard.press("Space");
  await expect(column("Urgent")).toContainText("Paint the door");
  await expect(card).toBeFocused();

  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowRight");
  await page.keyboard.press("Escape");
  await expect(column("Urgent")).toContainText("Paint the door");
});

test("KanbanCard has a menu to move it without dragging", async ({ page }) => {
  const preview = await openPreview(page, "organisms/KanbanBoard");
  const board = preview.getByRole("region", { name: "Works" });
  await tabTo(
    page,
    board.getByRole("button", { name: "Actions for “Paint the door”" }),
  );
  await page.keyboard.press("Enter");
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(board.getByRole("region", { name: "Doing" })).toContainText(
    "Paint the door",
  );
});

test("KanbanCard is opened by Enter", async ({ page }) => {
  const preview = await openPreview(page, "organisms/KanbanBoard");
  const people = preview.getByRole("region", { name: "People" });
  await tabTo(page, people.getByRole("button", { name: "Selected" }).first());
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("note")).toHaveText(
    "Opened: Selected, Harbor team",
  );
});
