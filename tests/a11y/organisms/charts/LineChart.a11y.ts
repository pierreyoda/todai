import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../../preview";

const NAME = "organisms/charts/LineChart";

test("the arrows tell each value of a LineChart", async ({ page }) => {
  const preview = await openPreview(page, NAME);
  const chart = preview.getByRole("slider", { name: "Points done by day" });
  const first = chart.first();
  await tabTo(page, first);
  await expect(first).toHaveAttribute(
    "aria-valuetext",
    "Day 8, Done 112, Total 214",
  );
  await expect(first.locator(".tip")).toContainText("Day 8");
  await page.keyboard.press("ArrowLeft");
  await expect(first).toHaveAttribute(
    "aria-valuetext",
    "Day 7, Done 101, Total 208",
  );
  await page.keyboard.press("Home");
  await page.keyboard.press("ArrowLeft");
  await expect(first).toHaveAttribute("aria-valuenow", "0");
  await page.keyboard.press("End");
  await expect(first).toHaveAttribute("aria-valuenow", "8");
  await page.keyboard.press("Escape");
  await expect(first.locator(".tip")).toHaveCount(0);
});

test("pointing at a LineChart shows the details of the day", async ({
  page,
}) => {
  const preview = await openPreview(page, NAME);
  const chart = preview.getByRole("slider").first();
  const { width = 0 } = (await chart.boundingBox()) ?? {};
  await chart.hover({ position: { x: width * 0.2, y: 100 } });
  await expect(chart.locator(".tip")).toContainText("Day 3  Done 27 Total 194");
  await page.mouse.move(0, 0);
  await expect(chart.locator(".tip")).toHaveCount(0);
});
