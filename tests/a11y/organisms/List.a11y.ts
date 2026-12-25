import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("List has a name, and Tab goes from a row to the next one", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/List");
  const list = preview.getByRole("list", { name: "Plain" });
  await expect(list.getByRole("listitem")).toHaveCount(3);

  await tabTo(page, list.getByRole("link", { name: "Paint the boat" }));
  await tab(page);
  await expect(
    list.getByRole("link", { name: "Repair the net" }),
  ).toBeFocused();
});
