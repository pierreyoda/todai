import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Chip opens with Enter", async ({ page }) => {
  const preview = await openPreview(page, "molecules/Chip");
  await tabTo(page, preview.getByRole("link", { name: "harbor#128" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#pull$/);

  const chip = preview.getByRole("button", { name: /harbor#96/ });
  await tabTo(page, chip);
  await page.keyboard.press("Enter");
  await expect(chip).toHaveAttribute("aria-expanded", "true");
});

test("Chip is removed by its button, Delete and Backspace", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/Chip");
  const status = preview.getByRole("status");
  await expect(status).toHaveText("3 filters");

  await tabTo(page, preview.getByRole("button", { name: "Remove Harbor" }));
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("2 filters");
  await tabTo(page, preview.getByRole("button", { name: "Remove Lighthouse" }));
  await page.keyboard.press("Backspace");
  await expect(status).toHaveText("1 filters");

  // From the chip itself, which can also be used
  await tabTo(
    page,
    preview.getByRole("button", { name: "Archipelago", exact: true }),
  );
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("2 filters");
  await page.keyboard.press("Delete");
  await expect(status).toHaveText("0 filters");
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "Remove all" }),
  ).toBeFocused();
});
