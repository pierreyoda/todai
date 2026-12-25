import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("an interactive Card is pressed by Enter and Space, apart from its other button", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/Card");
  const status = preview.getByRole("status");
  await tabTo(
    page,
    preview.getByRole("button", { name: "Harbor", exact: true }),
  );
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Harbor picked, 0 opened");
  await page.keyboard.press("Space");
  await expect(status).toHaveText("None picked, 0 opened");
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "Open Harbor" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("None picked, 1 opened");
});

test("an interactive Card is pressed anywhere, but on its other button", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/Card");
  const status = preview.getByRole("status");
  const card = preview.getByRole("article").filter({ hasText: "Beacon" });
  const box = await card.boundingBox();
  if (!box) throw new Error("The card isn't shown");
  await page.mouse.click(box.x + box.width - 8, box.y + box.height - 8);
  await expect(status).toHaveText("Beacon picked, 0 opened");
  await preview.getByRole("button", { name: "Open Beacon" }).click();
  await expect(status).toHaveText("Beacon picked, 1 opened");
});
