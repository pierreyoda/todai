import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../preview";

test("Table is sorted by its titles, one way then the other", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Table");
  const table = preview.getByRole("table", { name: "Boats" });
  const names = table.getByRole("rowheader");
  const name = table.getByRole("columnheader", { name: "Name" });
  const length = table.getByRole("columnheader", { name: "Length" });

  await expect(name).toHaveAttribute("aria-sort", "ascending");
  await expect(names).toHaveText(["Albatross", "Heron", "Seagull"]);

  await tabTo(page, name.getByRole("button"));
  await page.keyboard.press("Enter");
  await expect(name).toHaveAttribute("aria-sort", "descending");
  await expect(names).toHaveText(["Seagull", "Heron", "Albatross"]);

  await tab(page);
  await expect(length.getByRole("button")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(length).toHaveAttribute("aria-sort", "ascending");
  await expect(name).toHaveAttribute("aria-sort", "none");
  await expect(names).toHaveText(["Albatross", "Seagull", "Heron"]);

  await tab(page);
  await expect(
    table.getByRole("button", { name: "Remove Albatross" }),
  ).toBeFocused();
});

test("Table without a control takes the focus, for the arrows to scroll it", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/Table");
  const frame = preview.getByRole("region", { name: "Many places" });
  await tabTo(page, frame);
  // Released at once, WebKit ends the scroll before it starts
  await page.keyboard.press("ArrowDown", { delay: 100 });
  await expect
    .poll(() => frame.evaluate((element) => element.scrollTop))
    .toBeGreaterThan(0);
});
