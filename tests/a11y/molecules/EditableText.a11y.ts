import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("EditableText is changed and saved by Enter", async ({ page }) => {
  const preview = await openPreview(page, "molecules/EditableText");
  await tabTo(page, preview.getByRole("button", { name: "Lighthouse" }));
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("textbox", { name: "Name" })).toBeFocused();
  await page.keyboard.type("s");
  await page.keyboard.press("Enter");
  await expect(
    preview.getByRole("button", { name: "Lighthouses" }),
  ).toBeFocused();
  await expect(preview.getByRole("status")).toHaveText("Saved 1 times");
});

test("EditableText is left unchanged by Escape, or once empty", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/EditableText");
  const text = preview.getByRole("button", { name: "Lighthouse" });
  await tabTo(page, text);
  await page.keyboard.press("Enter");
  await page.keyboard.type("s");
  await page.keyboard.press("Escape");
  await expect(text).toBeFocused();
  await page.keyboard.press("Enter");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Delete");
  await page.keyboard.press("Enter");
  await expect(text).toBeFocused();
  await expect(preview.getByRole("status")).toHaveText("Saved 0 times");
});

test("EditableText is saved by Tab, which goes on", async ({ page }) => {
  const preview = await openPreview(page, "molecules/EditableText");
  await tabTo(page, preview.getByRole("button", { name: "Lighthouse" }));
  await page.keyboard.press("Enter");
  await page.keyboard.type("s");
  await tab(page);
  await expect(preview.getByRole("status")).toHaveText("Saved 1 times");
  await expect(
    preview.getByRole("button", { name: "Another text style" }),
  ).toBeFocused();
});

test("EditableText on some lines gets one more from Shift+Enter", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/EditableText");
  await tabTo(page, preview.getByRole("button", { name: /Painted/ }));
  await page.keyboard.press("Enter");
  await page.keyboard.press("Shift+Enter");
  await page.keyboard.type("stripes");
  await page.keyboard.press("Enter");
  await expect(preview.getByRole("button", { name: /stripes/ })).toBeFocused();
});
