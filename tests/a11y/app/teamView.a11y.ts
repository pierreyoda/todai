import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { openApp, settle } from "./openApp.ts";

/** Team View: the recap of a sprint, and the constellation of the team. */

const tab = (page: Page, name: string) => page.getByRole("tab", { name });
const drawing = (page: Page) =>
  page.getByRole("group", { name: "Who works on what" });

test("the constellation fills the page, and is the one shown at the next visit", async ({
  page,
}) => {
  await page.setViewportSize({ width: 1200, height: 800 });
  await openApp(page, "/recap");
  await expect(
    page.getByRole("heading", { level: 1, name: "Team View" }),
  ).toBeVisible();
  await expect(tab(page, "Recap")).toHaveAttribute("aria-selected", "true");
  await expect(page.getByRole("radiogroup", { name: "Layout" })).toBeVisible();

  await tab(page, "Constellation").click();
  await expect(page.getByRole("radiogroup", { name: "Layout" })).toHaveCount(0);
  const box = await drawing(page).boundingBox();
  // All but the side panel, the title and the words under it
  expect(box?.width).toBeGreaterThan(940);
  expect(box?.height).toBeGreaterThan(670);

  await page.goto("/recap");
  await expect(drawing(page)).toBeVisible();
});

test("the constellation is about the sprint or the chantiers, and tells who is pointed", async ({
  page,
}) => {
  await openApp(page, "/recap", {
    storage: { "todai:team-view-tab": "constellation" },
  });
  const nora = drawing(page).getByRole("button", {
    name: "Nora Lind: 4 tickets in Sprint 24",
  });
  await nora.focus();
  await page.keyboard.press("Enter");
  await expect(nora).toHaveAttribute("aria-pressed", "true");
  await expect(
    page.getByText(
      "4 tickets in Sprint 24 · 1 completed · 1 cancelled · Offline mode",
    ),
  ).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(nora).toHaveAttribute("aria-pressed", "false");

  await page.getByRole("radio", { name: "Chantiers" }).click({ force: true });
  await expect(
    drawing(page).getByRole("button", {
      name: /^Nora Lind: \d+ tickets, 1 cancelled$/,
    }),
  ).toBeVisible();
});

for (const scope of ["Sprint 24", "Chantiers"]) {
  test(`a chantier of the constellation opens its page (${scope})`, async ({
    page,
  }) => {
    // Playwright waits for the chantier to be still: the constellation drifts otherwise
    await page.emulateMedia({ reducedMotion: "reduce" });
    await openApp(page, "/recap", {
      storage: { "todai:team-view-tab": "constellation" },
    });
    await page.getByRole("radio", { name: scope }).check({ force: true });
    const chantier = drawing(page).getByRole("link", {
      name: /^Offline mode:/,
    });
    // It would be lost if the page was loaded again
    await page.evaluate(() => Object.assign(window, { isSamePage: true }));
    await chantier.click();
    await expect(page).toHaveURL(/\/chantiers\/[\w-]+$/);
    await expect(
      page.getByRole("heading", { level: 1, name: "Offline mode" }),
    ).toBeVisible();
    expect(await page.evaluate(() => "isSamePage" in window)).toBe(true);

    await page.goBack();
    await expect(chantier).toBeVisible();
  });
}

test("the tabs follow the arrows", async ({ page }) => {
  await openApp(page, "/recap");
  await tab(page, "Recap").focus();
  await page.keyboard.press("ArrowRight");
  await expect(tab(page, "Constellation")).toBeFocused();
  await expect(
    page.getByRole("tabpanel", { name: "Constellation" }),
  ).toBeVisible();
});

for (const theme of ["dark", "light"] as const) {
  test(`the constellation is accessible (${theme})`, async ({ page }) => {
    // Tall enough for the side panel not to scroll under its button
    await page.setViewportSize({ width: 1280, height: 1100 });
    await openApp(page, "/recap", {
      theme,
      storage: { "todai:team-view-tab": "constellation" },
    });
    await expect(drawing(page).getByRole("button").first()).toBeVisible();
    await settle(page);
    const { violations } = await new AxeBuilder({ page })
      .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
      .analyze();
    expect(violations).toEqual([]);
  });
}
