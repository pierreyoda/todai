import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Wizard goes from a step to the next one, and back", async ({ page }) => {
  const preview = await openPreview(page, "organisms/Wizard");
  const wizard = preview.getByRole("region", { name: "Prepare a trip" });
  const status = preview.getByRole("status").first();
  const field = (name: string) => wizard.getByRole("textbox", { name });

  await tabTo(page, field("Name of the boat"));
  // Not filled in yet
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Step 1");
  await page.keyboard.type("Seagull");
  await page.keyboard.press("Enter");
  await expect(wizard.getByRole("heading", { name: "Crew" })).toBeFocused();
  await expect(wizard.locator("[aria-current=step]")).toContainText("Crew");

  await tab(page);
  await expect(field("Name of the crew")).toBeFocused();
  await page.keyboard.type("Ada");
  await tab(page);
  await expect(wizard.getByRole("button", { name: "Back" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(field("Name of the boat")).toHaveValue("Seagull");

  await tab(page);
  await page.keyboard.press("Enter");
  await tab(page);
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Step 3");
  await tab(page);
  await page.keyboard.type("North");
  await page.keyboard.press("Enter");
  await expect(status).toHaveText("Finished");
});
