import { expect, test } from "@playwright/test";
import { openApp } from "./openApp.ts";

test("a click beside the checkbox of an added chantier selects it, and Shift extends the selection", async ({
  page,
}) => {
  await openApp(page, "/chantiers");
  await page.getByRole("button", { name: /^From the sprints/ }).click();
  const boxes = page.getByRole("checkbox", { name: /^Select (?!all)/ });
  await boxes.first().scrollIntoViewIfNeeded();

  // Its row shows the checkbox once it's pointed
  await page
    .getByRole("listitem")
    .filter({ has: page.getByRole("checkbox", { name: /^Select (?!all)/ }) })
    .first()
    .hover({ position: { x: 300, y: 12 } });
  const box = await boxes.first().boundingBox();
  if (!box) throw new Error("No checkbox");
  // The box that is drawn is 16px wide, in the middle of it
  expect(box.width).toBe(40);
  await page.mouse.click(box.x + 3, box.y + box.height / 2);
  await expect(page).toHaveURL(/\/chantiers$/);
  await expect(boxes.first()).toBeChecked();

  await boxes.nth(2).click({ modifiers: ["Shift"] });
  await expect(boxes.nth(1)).toBeChecked();
  await expect(boxes.nth(2)).toBeChecked();
  await expect(
    page.getByRole("group", { name: "With the selected chantiers" }),
  ).toBeVisible();
});
