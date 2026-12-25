import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { openPreview, setTheme, THEMES, tabTo } from "../preview";

/** The other tests only see the previews before anything is open. */
const OPENED = [
  ["organisms/Dropdown", "Actions"],
  ["organisms/Dropdown", "Sprints"],
  ["organisms/Popover", "Details"],
  ["organisms/HoverCard", "Note of the harbor"],
  ["organisms/Modal", "A form"],
  ["organisms/Modal", "A long content"],
  ["organisms/ConfirmDialog", "Danger"],
  ["organisms/UnsavedLeaveModal", "Leave"],
  ["organisms/Drawer", "Right"],
  ["organisms/SplitButton", "Other ways, primary"],
] as const;

const expectAccessible = async (page: Page, scope: string) => {
  for (const theme of THEMES) {
    await setTheme(page, theme);
    const { violations } = await new AxeBuilder({ page })
      .include(scope)
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(
      violations.flatMap(({ id, nodes }) =>
        nodes.map(({ failureSummary }) => `${theme}: ${id}: ${failureSummary}`),
      ),
    ).toEqual([]);
  }
};

for (const [name, button] of OPENED) {
  test(`${name} is accessible once "${button}" opened it`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    const preview = await openPreview(page, name);
    await tabTo(page, preview.getByRole("button", { name: button }));
    await page.keyboard.press("Enter");
    await expect(
      preview.locator(":popover-open, dialog[open]").first(),
    ).toBeVisible();
    await expectAccessible(page, ":popover-open, dialog[open]");
  });
}

for (const [name, label] of [
  ["organisms/FieldCombobox", "Place"],
  ["organisms/FieldTokens", "Tags"],
] as const) {
  test(`${name} is accessible with its list open`, async ({ page }) => {
    await page.emulateMedia({ reducedMotion: "reduce" });
    const preview = await openPreview(page, name);
    await tabTo(page, preview.getByRole("combobox", { name: label }));
    await page.keyboard.press("ArrowDown");
    await expect(preview.getByRole("listbox")).toBeVisible();
    await expectAccessible(page, `[data-preview="${name}"]`);
  });
}
