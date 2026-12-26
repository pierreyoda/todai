import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../../preview";

test("the arrows move between the dots of a DotPlot, and Enter opens them", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/charts/DotPlot");
  const plot = preview.getByRole("group", { name: "Repairs by days" }).first();
  const status = preview.getByRole("status");
  await tabTo(page, plot.getByRole("button", { name: "Harbor map 1, 1 days" }));
  await page.keyboard.press("ArrowRight");
  await expect(
    plot.getByRole("button", { name: "Harbor map 2, 1 days" }),
  ).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Opened: Harbor map 2");

  // Too many at the same place: they're in a list
  const several = plot.getByRole("button", { name: "7 in Cranes, 2 days" });
  await several.focus();
  await page.keyboard.press("Enter");
  const menu = page.getByRole("menu");
  await expect(menu.getByRole("menuitem")).toHaveCount(7);
  await page.keyboard.press("ArrowDown");
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Opened: Cranes 1");
  await expect(menu).toBeHidden();

  // A single stop
  await several.focus();
  await tab(page);
  await expect(plot.locator(":focus")).toHaveCount(0);
});

test("a click opens the list of a dot of a DotPlot, and closes it", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/charts/DotPlot");
  const several = preview
    .getByRole("button", { name: "7 in Cranes, 2 days" })
    .first();
  await several.click();
  await expect(page.getByRole("menu")).toBeVisible();
  await several.click();
  await expect(page.getByRole("menu")).toBeHidden();
});
