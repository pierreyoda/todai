import { expect, test } from "@playwright/test";
import { openPreview, tab } from "../preview";

test("PageHeader gives the focus to its title, before its actions", async ({
  page,
}) => {
  const preview = await openPreview(page, "wrappers/PageHeader");
  await expect(
    preview.getByRole("heading", { name: "Sprints", level: 1 }),
  ).toBeFocused();
  await tab(page);
  await expect(
    preview.getByRole("button", { name: "Import from Notion" }),
  ).toBeFocused();
});
