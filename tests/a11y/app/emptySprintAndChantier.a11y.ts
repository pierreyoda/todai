import { expect, test } from "@playwright/test";
import { CHANTIER_IDS, SPRINT_IDS } from "./data.ts";
import { openApp } from "./openApp.ts";

test("a sprint alone in the workspace, with no ticket, shows its empty state", async ({
  page,
}) => {
  // Names are literal. The change runs in the page and cannot read this scope.
  const app = await openApp(page, `/sprints/${SPRINT_IDS.current}`, {
    change: ({ data }) => {
      for (const content of Object.values(data.contents)) {
        content.sprints = content.sprints.filter(
          ({ name }) => name === "Sprint 24",
        );
        content.chantiers = [];
        content.tickets = [];
      }
    },
  });
  await expect(page.getByRole("main")).toContainText("Sprint 24");
  await expect(page.getByText("Nothing in this sprint yet")).toBeVisible();
  expect(app.errors).toEqual([]);
  expect(await app.unknownCommands()).toEqual([]);
});

test("a chantier alone in the workspace, with no ticket, shows its empty state", async ({
  page,
}) => {
  // The name is literal. The change runs in the page and cannot read this scope.
  const app = await openApp(page, `/chantiers/${CHANTIER_IDS.offline}`, {
    change: ({ data }) => {
      for (const content of Object.values(data.contents)) {
        content.chantiers = content.chantiers.filter(
          ({ name }) => name === "Offline mode",
        );
        content.sprints = [];
        content.tickets = [];
      }
    },
  });
  await expect(page.getByRole("main")).toContainText("Offline mode");
  await expect(page.getByText("Nothing in this chantier yet")).toBeVisible();
  expect(app.errors).toEqual([]);
  expect(await app.unknownCommands()).toEqual([]);
});

test("a deleted sprint leads to a message with a link back to the sprints", async ({
  page,
}) => {
  const app = await openApp(page, `/sprints/${SPRINT_IDS.current}`, {
    change: ({ data }) => {
      for (const content of Object.values(data.contents))
        content.sprints = content.sprints.filter(
          ({ name }) => name !== "Sprint 24",
        );
    },
  });
  await expect(
    page.getByText("This sprint doesn't exist anymore"),
  ).toBeVisible();
  await page.getByRole("link", { name: "All the sprints" }).click();
  await expect(page).toHaveURL(/\/sprints$/);
  expect(app.errors).toEqual([]);
  expect(await app.unknownCommands()).toEqual([]);
});

test("a deleted chantier leads to a message with a link back to the chantiers", async ({
  page,
}) => {
  const app = await openApp(page, `/chantiers/${CHANTIER_IDS.offline}`, {
    change: ({ data }) => {
      for (const content of Object.values(data.contents))
        content.chantiers = content.chantiers.filter(
          ({ name }) => name !== "Offline mode",
        );
    },
  });
  await expect(
    page.getByText("This chantier doesn't exist anymore"),
  ).toBeVisible();
  await page.getByRole("link", { name: "All the chantiers" }).click();
  await expect(page).toHaveURL(/\/chantiers$/);
  expect(app.errors).toEqual([]);
  expect(await app.unknownCommands()).toEqual([]);
});
