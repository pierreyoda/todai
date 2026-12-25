import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";

const open = async (page: Page, address = "/design-system") => {
  await page.goto(address);
  await expect(
    page.getByRole("heading", { level: 1, name: "Design system" }),
  ).toBeVisible({ timeout: 20_000 });
  return {
    panel: page.getByRole("complementary", { name: "Components" }),
    search: page.getByRole("searchbox", { name: "Search components" }),
    shown: page.locator("main [data-preview]"),
  };
};

test("a component is found by its name, then shown alone at its own address", async ({
  page,
}) => {
  const { panel, search, shown } = await open(page);
  await expect(page.getByRole("heading", { name: "Tokens" })).toBeVisible();
  await expect(
    panel.getByRole("link", { name: "Tokens", exact: true }),
  ).toHaveAttribute("aria-current", "page");

  await search.fill("date field");
  const found = panel.getByRole("navigation");
  await expect(found).toHaveCount(1);
  await expect(found.getByRole("link")).toHaveText([
    "FieldDate",
    "FieldDateRange",
  ]);
  await found.getByRole("link", { name: "FieldDateRange" }).click();
  await expect(shown).toHaveCount(1);
  await expect(shown).toHaveAttribute(
    "data-preview",
    "organisms/FieldDateRange",
  );
  await expect(page).toHaveTitle("FieldDateRange · Design system");
  // To go on from there
  await expect(search).toHaveValue("date field");

  await search.fill("button");
  await search.press("Enter");
  await expect(shown).toHaveAttribute("data-preview", "atoms/Button");
  await expect(page).toHaveURL(/\?component=atoms\/Button$/);
  await expect(search).toBeFocused();
  await page.goBack();
  await expect(shown).toHaveAttribute(
    "data-preview",
    "organisms/FieldDateRange",
  );

  // It has no preview of its own
  await search.fill("KanbanCard");
  await expect(found.getByRole("link")).toHaveText(["KanbanBoard KanbanCard"]);

  await search.fill("nothing like it");
  await expect(panel.getByRole("status")).toHaveText(
    "No component has this name.",
  );
});

test("a component opened by its address is in view in the panel", async ({
  page,
}) => {
  const { panel, shown } = await open(
    page,
    "/design-system?component=wrappers/Toolbar",
  );
  await expect(shown).toHaveAttribute("data-preview", "wrappers/Toolbar");
  await expect(panel.getByRole("link", { name: "Toolbar" })).toBeInViewport();

  await page.goto("/design-system?component=atoms/Unknown");
  await expect(page.getByText("atoms/Unknown has no preview.")).toBeVisible();
});

test("all the components lead to theirs", async ({ page }) => {
  test.slow();
  const { panel, shown } = await open(page);
  await panel.getByRole("link", { name: "All components" }).click();
  await expect.poll(() => shown.count()).toBeGreaterThan(100);
  await shown.getByRole("link", { name: "atoms/Badge", exact: true }).click();
  await expect(shown).toHaveCount(1);
  await expect(shown).toHaveAttribute("data-preview", "atoms/Badge");
});

test("the panel is accessible in the two themes", async ({ page }) => {
  await page.emulateMedia({ reducedMotion: "reduce" });
  const { panel } = await open(page, "/design-system?component=atoms/Button");
  for (const theme of ["Light", "Dark"]) {
    await panel.getByRole("radio", { name: theme }).check({ force: true });
    await expect(page.locator("html")).toHaveAttribute(
      "data-theme",
      theme.toLowerCase(),
    );
    await page.waitForTimeout(400);
    const { violations } = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(violations.map(({ id, nodes }) => [id, nodes[0].html])).toEqual([]);
  }
});
