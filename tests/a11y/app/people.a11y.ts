import AxeBuilder from "@axe-core/playwright";
import { expect, type Page, test } from "@playwright/test";
import { THEMES } from "../preview";
import { CHANTIER_IDS, SPRINT_IDS } from "./data.ts";
import { openApp, settle } from "./openApp.ts";

const SPRINT = `/sprints/${SPRINT_IDS.current}`;
const CHANTIER = `/chantiers/${CHANTIER_IDS.offline}`;

const rowOf = (page: Page) =>
  page.getByRole("group", { name: "Whose tickets are shown" });
const personIn = (page: Page, name: string) =>
  rowOf(page).getByRole("button", { name: new RegExp(`^${name}\\b`) });
const pressed = (page: Page) =>
  rowOf(page).locator("[aria-pressed=true]").allInnerTexts();
const ticketsOf = (page: Page) => page.locator("main [data-ticket-id]");
const clear = (page: Page) =>
  page.getByRole("button", { name: "Show everyone's tickets" }).first();

test("a person shows only their tickets, as a list and as a board, until they're released", async ({
  page,
}) => {
  await openApp(page, SPRINT);
  const all = await ticketsOf(page).count();
  await personIn(page, "Milo").click();
  await expect(ticketsOf(page)).toHaveCount(3);
  await expect(
    page.getByText("Milo: 0% completed, 0 of 3 tickets"),
  ).toBeVisible();

  // Those of the first one or of the second one
  await personIn(page, "Ines").click();
  await expect(page.getByText(/^Milo and Ines: /)).toBeVisible();
  const both = await ticketsOf(page).count();
  expect(both).toBeGreaterThan(3);
  expect(both).toBeLessThan(all);

  await page.getByRole("radio", { name: "Board" }).click({ force: true });
  await expect(ticketsOf(page)).toHaveCount(both);
  expect(await pressed(page)).toHaveLength(2);

  await clear(page).click();
  await expect(ticketsOf(page)).toHaveCount(all);
  expect(await pressed(page)).toEqual([]);
});

test("the row works with the keyboard", async ({ page }) => {
  await openApp(page, SPRINT);
  await personIn(page, "Milo").focus();
  await page.keyboard.press("Space");
  await expect(ticketsOf(page)).toHaveCount(3);
  await expect(personIn(page, "Milo")).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(personIn(page, "Milo")).toHaveAttribute("aria-pressed", "false");
});

test("the same people are pressed on the other pages, and for the next visits", async ({
  page,
}) => {
  await openApp(page, SPRINT);
  await personIn(page, "Milo").click();
  await page.getByRole("link", { name: "Chantiers" }).click();
  await expect(personIn(page, "Milo")).toHaveAttribute("aria-pressed", "true");
  await expect(page.getByText(/^4 of 11 tickets/)).toBeVisible();

  // One without a ticket of theirs can still be opened
  await page.getByRole("link", { name: "Faster search" }).click();
  await expect(page.getByText("Milo has no ticket here")).toBeVisible();

  await page.goto(CHANTIER);
  await settle(page);
  await expect(personIn(page, "Milo")).toHaveAttribute("aria-pressed", "true");
  await expect(ticketsOf(page)).toHaveCount(4);

  // No effect on the others
  await page.goto("/backlog");
  await settle(page);
  await expect(rowOf(page)).toHaveCount(0);
  await expect(clear(page)).toHaveCount(0);
  await expect(ticketsOf(page).first()).toBeVisible();
});

test("the user is pressed where the former filter “Mine” was on", async ({
  page,
}) => {
  await openApp(page, SPRINT, { storage: { "todai:sprint-people": "mine" } });
  await expect(personIn(page, "Nora")).toHaveAttribute("aria-pressed", "true");
  await expect(ticketsOf(page)).toHaveCount(4);
});

test("someone who isn't in the team anymore isn't pressed anymore", async ({
  page,
}) => {
  await openApp(page, SPRINT);
  await personIn(page, "Milo").click();
  await page.goto("/settings/team");
  await page.getByRole("button", { name: "Remove Milo Arden" }).click();
  await page.getByRole("link", { name: /^Sprints/ }).click();
  await page.getByRole("link", { name: "Sprint 24" }).first().click();
  await expect(rowOf(page)).toBeVisible();
  await expect(personIn(page, "Milo")).toHaveCount(0);
  expect(await pressed(page)).toEqual([]);
});

for (const path of [SPRINT, "/chantiers", CHANTIER])
  for (const theme of THEMES)
    test(`${path.replace(/[\w-]{20,}/, "[id]")} is accessible with someone pressed (${theme})`, async ({
      page,
    }) => {
      await page.emulateMedia({ reducedMotion: "reduce" });
      // Without any scroll in the side panel: a link that is half out of it would be too small a target
      await page.setViewportSize({ width: 1280, height: 1100 });
      await openApp(page, path, { theme });
      await personIn(page, "Milo").click();
      await page.mouse.move(0, 0);
      await expect(clear(page)).toBeVisible();
      const { violations } = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .analyze();
      expect(
        violations.map(({ id, nodes }) => [id, nodes.map(({ html }) => html)]),
      ).toEqual([]);
    });
