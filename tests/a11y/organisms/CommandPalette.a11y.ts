import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { openPreview, setTheme, THEMES, tabTo } from "../preview";

/** Opens the palette of the preview from its button named `name`. */
const openPalette = async (page: Page, name = "Search the harbor") => {
  const preview = await openPreview(page, "organisms/CommandPalette");
  const button = preview.getByRole("button", { name });
  await tabTo(page, button);
  await page.keyboard.press("Enter");
  const palette = preview.getByRole("dialog", { name: "Search or go to" });
  await expect(palette).toBeVisible();
  const field = palette.getByRole("combobox");
  await expect(field).toBeFocused();
  const option = (label: string) =>
    palette.getByRole("option", { name: label, exact: true });
  return { preview, button, palette, field, option };
};

test("CommandPalette moves from a group to the next, and opens a result", async ({
  page,
}) => {
  const { preview, button, palette, field, option } = await openPalette(page);
  const selected = palette.getByRole("option", { selected: true });

  await expect(selected).toContainText("Harbor");
  await expect(field).toHaveAttribute(
    "aria-activedescendant",
    (await selected.getAttribute("id")) ?? "",
  );
  await expect(palette.getByRole("group", { name: "Boats" })).toBeVisible();
  for (let i = 0; i < 3; i++) await page.keyboard.press("ArrowDown");
  await expect(option("Boat 1 of the harbor")).toHaveAttribute(
    "aria-selected",
    "true",
  );
  // To the other end
  for (let i = 0; i < 4; i++) await page.keyboard.press("ArrowUp");
  await expect(option("The day of the storm")).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(option("The day of the storm")).toBeInViewport();
  await expect(field).toBeFocused();

  await page.keyboard.press("Enter");
  await expect(palette).toBeHidden();
  await expect(preview.getByRole("status")).toHaveText(
    "Picked: The day of the storm",
  );
  await expect(button).toBeFocused();
});

test("CommandPalette selects the first result while typing", async ({
  page,
}) => {
  const { palette, field, option } = await openPalette(page);
  const selected = palette.getByRole("option", { selected: true });
  await page.keyboard.press("ArrowDown");
  await page.keyboard.type("boat 1");
  await expect(selected).toContainText("Boat 1 of");
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("lighthouse");
  // By its other text, which tells why
  await expect(palette.getByRole("option")).toHaveCount(1);
  await expect(palette.getByText("Behind the lighthouse")).toBeVisible();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type("nothing like it");
  await expect(palette.getByRole("option")).toHaveCount(0);
  await expect(palette.getByRole("status")).toContainText("No results");
  await expect(field).toHaveAttribute("aria-expanded", "false");
  await page.keyboard.press("Enter");
  await expect(palette).toBeVisible();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Backspace");
  await expect(option("Harbor")).toBeHidden();
  await expect(selected).toContainText("Harbor");
});

test("CommandPalette opens a result in its other way", async ({ page }) => {
  const { preview, palette } = await openPalette(page);
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(palette).toBeHidden();
  await expect(preview.getByRole("status")).toHaveText(
    "Picked: Harbor on the map",
  );
});

test("CommandPalette waits for the results of the typed text", async ({
  page,
}) => {
  const { preview, palette } = await openPalette(page, "With a slow search");
  await page.keyboard.type("storm");
  await page.keyboard.press("Enter");
  // Still the results of the text before
  await expect(palette).toBeVisible();
  await expect(preview.getByRole("status").first()).toHaveText(
    "Picked: nothing",
  );
  await expect(palette).toBeHidden();
  await expect(preview.getByRole("status")).toHaveText(
    "Picked: The day of the storm",
  );
});

test("CommandPalette closes with Escape or its backdrop, and forgets the text", async ({
  page,
}) => {
  const { button, palette, field } = await openPalette(page);
  await page.keyboard.type("boat");
  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();
  await expect(button).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(field).toHaveValue("");
  await page.mouse.click(5, 5);
  await expect(palette).toBeHidden();
  await expect(button).toBeFocused();
});

test("CommandPalette fits a small window", async ({ page }) => {
  await page.setViewportSize({ width: 420, height: 380 });
  const { palette, field, option } = await openPalette(page);
  await page.keyboard.press("ArrowUp");
  await expect(option("The day of the storm")).toBeInViewport({ ratio: 1 });
  await expect(field).toBeInViewport({ ratio: 1 });
  await expect(palette.getByText("close")).toBeInViewport({
    ratio: 1,
  });
  // The title of the first group comes back with its first result
  await page.keyboard.press("ArrowDown");
  await expect(palette.getByText("Harbors")).toBeInViewport({ ratio: 1 });
});

test("CommandPalette is accessible once open", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const { palette } = await openPalette(page, "With an error");
  await expect(
    palette.getByText("The boats could not be searched."),
  ).toBeVisible();
  for (const text of ["", "o", "nothing like it"]) {
    await page.keyboard.press("ControlOrMeta+a");
    if (text) await page.keyboard.type(text);
    for (const theme of THEMES) {
      await setTheme(page, theme);
      const { violations } = await new AxeBuilder({ page })
        .include("dialog[open]")
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .analyze();
      expect(
        violations.map(({ id, nodes }) => `${theme} ${id}: ${nodes[0]?.html}`),
      ).toEqual([]);
    }
  }
});
