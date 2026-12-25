import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("the parts of SplitPane are resized by the arrows, Home and End", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/SplitPane");
  const separator = preview.getByRole("separator", {
    name: "Width of the first card",
  });
  const status = preview.getByRole("status");
  await tabTo(page, separator);
  await page.keyboard.press("ArrowRight");
  await expect(status).toHaveText("55%");
  await expect(separator).toHaveAttribute("aria-valuenow", "55");
  await page.keyboard.press("Home");
  await expect(status).toHaveText("20%");
  await page.keyboard.press("End");
  await expect(status).toHaveText("80%");
});

test("a narrow SplitPane shows one part at a time", async ({ page }) => {
  const preview = await openPreview(page, "wrappers/SplitPane");
  const second = preview.getByText("Second").last();
  await expect(second).toBeHidden();
  await tabTo(
    page,
    preview.getByRole("button", { name: "Show the other one" }),
  );
  await page.keyboard.press("Enter");
  await expect(second).toBeVisible();
});
