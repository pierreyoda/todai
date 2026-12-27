import { expect, test } from "@playwright/test";
import { openApp } from "./openApp";

for (const { title, path, command, name } of [
  {
    title: "links",
    path: "/settings/integrations",
    command: "set_workspace_links_behaviors",
    name: /^Suggest completing a ticket/,
  },
  {
    title: "automatic backups",
    path: "/settings/backups",
    command: "set_workspace_auto_backup",
    name: /^Back up daily/,
  },
] as const)
  test(`the ${title} settings show what's saved again when saving fails`, async ({
    page,
  }) => {
    await openApp(page, path, { failing: { [command]: "Disk full" } });
    const checkbox = page.getByRole("checkbox", { name });
    await expect(checkbox).toBeChecked();
    await checkbox.focus();
    await page.keyboard.press("Space");
    await expect(page.getByText(/^Could not save the/)).toBeVisible();
    await expect(checkbox).toBeEnabled();
    await expect(checkbox).toBeChecked();
  });
