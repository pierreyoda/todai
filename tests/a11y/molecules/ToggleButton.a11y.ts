import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("ToggleButton is turned on and off by Enter and Space", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/ToggleButton");
  const button = preview.getByRole("button", { name: "Urgent only" });
  await tabTo(page, button);
  await expect(button).toHaveAttribute("aria-pressed", "false");
  await page.keyboard.press("Enter");
  await expect(button).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Space");
  await expect(button).toHaveAttribute("aria-pressed", "false");
});
