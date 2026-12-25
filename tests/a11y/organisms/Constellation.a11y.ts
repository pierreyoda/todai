import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Constellation highlights with the pointer, a click and the keyboard", async ({
  page,
}) => {
  // Playwright waits for what it points at to be still
  await page.emulateMedia({ reducedMotion: "reduce" });
  const preview = await openPreview(page, "organisms/charts/Constellation");
  const told = preview.getByText(/^Highlighted:/);
  const nora = preview.getByRole("button", { name: "Nora Lind: 7 tickets" });
  const milo = preview.getByRole("button", { name: "Milo Arden: 4 tickets" });

  await nora.hover();
  await expect(told).toHaveText("Highlighted: Nora Lind");
  await told.hover();
  await expect(told).toHaveText("Highlighted: none");

  // Kept without the pointer, until Escape
  await nora.click();
  await told.hover();
  await expect(told).toHaveText("Highlighted: Nora Lind");
  await page.keyboard.press("Escape");
  await expect(told).toHaveText("Highlighted: none");

  await tabTo(page, milo);
  await expect(told).toHaveText("Highlighted: Milo Arden");
  await page.keyboard.press("Enter");
  await expect(milo).toHaveAttribute("aria-pressed", "true");
  await page.keyboard.press("Space");
  await expect(milo).toHaveAttribute("aria-pressed", "false");
});

test("Constellation opens the page of a group that has one", async ({
  page,
}) => {
  // Playwright waits for what it points at to be still
  await page.emulateMedia({ reducedMotion: "reduce" });
  const preview = await openPreview(page, "organisms/charts/Constellation");
  const map = preview.getByRole("link", { name: "Harbor map" });
  await tabTo(page, map);
  await expect(preview.getByText(/^Highlighted:/)).toHaveText(
    "Highlighted: map",
  );
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/#map$/);

  const others = preview.getByRole("button", { name: "Others" });
  await others.click();
  await expect(others).toHaveAttribute("aria-pressed", "true");
});
