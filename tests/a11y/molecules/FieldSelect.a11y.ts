import { expect, test } from "@playwright/test";
import { openPreview, tabTo } from "../preview";

test("FieldSelect is reached by Tab, and its value is changed", async ({
  page,
}) => {
  const preview = await openPreview(page, "molecules/FieldSelect");
  const select = preview.getByRole("combobox", { name: "Boat" });
  await tabTo(page, select);
  // The menu of the system is out of reach of the tests
  await select.selectOption("Ketch");
  await expect(select).toHaveValue("ketch");
});
