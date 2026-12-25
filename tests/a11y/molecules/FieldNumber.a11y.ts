import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("FieldNumber is typed, or changed by the arrows", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldNumber");
  const crew = preview.getByRole("spinbutton", { name: "Crew" });
  await tabTo(page, crew);
  await page.keyboard.press("ArrowUp");
  await expect(crew).toHaveValue("5");
  await page.keyboard.press("PageUp");
  await expect(crew).toHaveValue("12");
  await expect(crew).toHaveAttribute("aria-valuenow", "12");
});

test("FieldNumber tells what it expects once it's left", async ({ page }) => {
  const preview = await openPreview(page, "molecules/FieldNumber");
  const crew = preview.getByRole("spinbutton", { name: "Crew" });
  await tabTo(page, crew);
  await page.keyboard.type("0");
  await expect(preview.getByRole("alert")).toHaveCount(0);
  await tab(page);
  await expect(preview.getByRole("alert")).toHaveText(
    "Enter a number from 1 to 12",
  );
  await expect(crew).toHaveAttribute("aria-invalid", "true");

  await tab(page, { back: true });
  await page.keyboard.press("ArrowDown");
  await expect(crew).toHaveValue("3");
  await expect(preview.getByRole("alert")).toHaveCount(0);
});
