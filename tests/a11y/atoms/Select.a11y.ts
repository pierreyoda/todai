import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("Select is reached by Tab, and its value is changed", async ({ page }) => {
  const preview = await openPreview(page, "atoms/Select");
  const select = preview.getByRole("combobox", { name: "Without a value" });
  await tabTo(page, select);
  // The menu of the system is out of reach of the tests
  await select.selectOption("Ketch");
  await expect(select).toHaveValue("ketch");
  await expect(select.getByText("Pick a boat…")).toHaveCount(0);
});
