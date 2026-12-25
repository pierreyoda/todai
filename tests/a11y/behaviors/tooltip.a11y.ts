import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("tooltip is shown by the focus, and hidden by Escape", async ({
  page,
}) => {
  const preview = await openPreview(page, "behaviors/tooltip");
  const top = preview.getByRole("button", { name: "top" });
  await tabTo(page, top);
  await expect(page.getByText("On the top")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.getByText("On the top")).toBeHidden();
  await expect(top).toBeFocused();
  await tabTo(page, preview.getByRole("button", { name: "right" }));
  await expect(page.getByText("On the right")).toBeVisible();
});
