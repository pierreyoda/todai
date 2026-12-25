import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("SearchField is cleared by Escape, which then leaves it", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/SearchField");
  const search = preview.getByRole("searchbox", { name: "Search boats" });
  const status = preview.getByRole("status");
  await tabTo(page, search);
  await page.keyboard.type("ketch");
  await expect(status).toHaveText("ketch");
  await page.keyboard.press("Escape");
  await expect(status).toHaveText("Everything");
  await expect(search).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(search).not.toBeFocused();
});

test("SearchField has a button to clear it, and a shortcut", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/SearchField");
  const search = preview.getByRole("searchbox", { name: "Search boats" });
  await page.keyboard.press("ControlOrMeta+f");
  await expect(search).toBeFocused();
  await page.keyboard.type("yawl");
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(search).toHaveValue("");
  await expect(search).toBeFocused();
});
