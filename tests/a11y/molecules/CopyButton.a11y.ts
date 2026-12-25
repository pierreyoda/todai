import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("CopyButton copies with Enter and Space, and says so", async ({
  page,
}) => {
  // The clipboard of the computer isn't the one of the test
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", {
      value: { writeText: async () => {} },
    });
  });
  const preview = await openPreview(page, "molecules/CopyButton");
  const button = preview.getByRole("button", { name: "Copy HARBOR-128" });
  const copied = preview.getByText("Copied HARBOR-128");
  for (const key of ["Enter", "Space"]) {
    await tabTo(page, button);
    await page.keyboard.press(key);
    await expect(copied).toBeAttached();
    await expect(button).toBeFocused();
    await expect(copied).not.toBeAttached();
  }
});
