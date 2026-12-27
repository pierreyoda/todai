import { expect, type Page, test } from "@playwright/test";
import { violationsIn } from "../axe";
import { setTheme, THEMES } from "../preview";
import { CHANTIER_IDS, SPRINT_IDS } from "./data.ts";
import { openApp, settle } from "./openApp.ts";

/** The tickets cancelled in Notion: apart from the progress of the others. */

const SPRINT = `/sprints/${SPRINT_IDS.current}`;
const CHANTIER = `/chantiers/${CHANTIER_IDS.offline}`;

const legendItem = (page: Page, name: string) =>
  page.getByRole("button", { name: new RegExp(`^\\d+ ${name}`) });

test("a sprint tells its cancelled tickets, without counting them", async ({
  page,
}) => {
  await openApp(page, SPRINT);
  await expect(page.getByText("2 of 14 tickets")).toBeVisible();
  await expect(page.getByText("2 cancelled").first()).toBeVisible();
  // Still in the list
  await expect(
    page.locator("main [data-ticket-id]", {
      hasText: "Lock the pages being edited",
    }),
  ).toHaveCount(1);
});

test("the donut of a chantier highlights its cancelled tickets", async ({
  page,
}) => {
  await openApp(page, CHANTIER);
  const cancelled = legendItem(page, "cancelled");
  await expect(cancelled).toHaveText(/2\s*cancelled/);
  const center = page.getByText("22%", { exact: true });
  await expect(center).toBeVisible();
  await cancelled.focus();
  await expect(center).toHaveCount(0);
  await cancelled.blur();
  await expect(center).toBeVisible();
});

test("the constellation tells how far a chantier is, with the key of each part", async ({
  page,
}) => {
  await openApp(page, "/recap", {
    storage: { "todai:team-view-tab": "constellation" },
  });
  const facts = ["22% completed", "1 almost done", "3 in progress"];
  for (const fact of facts) await expect(page.getByText(fact)).toHaveCount(0);
  await page
    .getByRole("group", { name: "Who works on what" })
    .getByRole("link", { name: /^Offline mode/ })
    .focus();
  for (const fact of [...facts, "2 cancelled"])
    await expect(page.getByText(fact, { exact: true })).toBeVisible();
});

test("the meaning of a status is chosen in the settings, and changes the progress", async ({
  page,
}) => {
  await openApp(page, "/settings/integrations");
  const change = page.getByRole("button", {
    name: /^Change the almost done and cancelled statuses/,
  });
  await change.click();
  const modal = page.getByRole("dialog", { name: "Statuses of the tickets" });
  const dropped = modal.getByRole("combobox", { name: /^Progress .*Dropped/ });
  await expect(dropped.locator("option:checked")).toHaveText("Cancelled");
  await dropped.selectOption({ label: "Completed" });
  await modal.getByRole("button", { name: "Save" }).click();
  await expect(modal).toHaveCount(0);
  await expect(page.getByText("No status counts as cancelled")).toBeVisible();

  // Without a reload, for the simulated workspace to keep it
  await page.getByRole("link", { name: "Chantiers", exact: true }).click();
  await page.getByRole("link", { name: "Offline mode" }).click();
  await expect(legendItem(page, "completed")).toBeVisible();
  await expect(legendItem(page, "cancelled")).toHaveCount(0);
});

test("the date column of a status is chosen in the settings", async ({
  page,
}) => {
  await openApp(page, "/settings/integrations");
  await expect(
    page.getByText("Charts: completed on Date released"),
  ).toBeVisible();
  const change = page.getByRole("button", {
    name: /^Change the almost done and cancelled statuses/,
  });
  const modal = page.getByRole("dialog", { name: "Statuses of the tickets" });
  const date = modal.getByRole("combobox", { name: "Date of “Released”" });
  await change.click();
  await date.selectOption({ label: "Due" });
  await modal.getByRole("button", { name: "Cancel" }).click();
  await change.click();
  await expect(date.locator("option:checked")).toHaveText("Date released");
  await date.selectOption({ label: "Due" });
  await modal.getByRole("button", { name: "Save" }).click();
  await expect(page.getByText("Charts: completed on Due")).toBeVisible();
  await change.click();
  await date.selectOption({ label: "No date" });
  await modal.getByRole("button", { name: "Save" }).click();
  await expect(
    page.getByText("Charts: completed on the last edit in Notion"),
  ).toBeVisible();
});

test("the window of the statuses is accessible", async ({ page }) => {
  await openApp(page, "/settings/integrations");
  await page
    .getByRole("button", {
      name: /^Change the almost done and cancelled statuses/,
    })
    .click();
  await expect(page.getByRole("dialog")).toBeVisible();
  await settle(page);
  for (const theme of THEMES) {
    await setTheme(page, theme);
    const violations = await violationsIn(page, {
      include: "[role=dialog], dialog",
      tags: null,
    });
    expect(
      violations.map((v) => v.id),
      theme,
    ).toEqual([]);
  }
});
