import { expect, test } from "@playwright/test";
import { CHANTIER_IDS, SPRINT_IDS } from "./data.ts";
import { openApp } from "./openApp";

const TITLE = "Prepare the demo for the harbor masters";

test("a modal opened from a ticket's menu gives the focus back to its button", async ({
  page,
}) => {
  await openApp(page, "/");
  const button = page.getByRole("button", { name: `Actions for “${TITLE}”` });
  await button.click();
  await page.getByRole("menuitem", { name: "Move to", exact: true }).click();
  await page.getByRole("menuitem", { name: "Pick a date…" }).click();
  const modal = page.getByRole("dialog", { name: "Move to" });
  await expect(modal).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(modal).toBeHidden();
  await expect(button).toBeFocused();
});

test("a ticket's title is edited in place with the keyboard", async ({
  page,
}) => {
  await openApp(page, "/");
  const line = page.locator("[data-ticket-id]", { hasText: TITLE });
  await line.getByRole("heading").getByRole("button").focus();
  await page.keyboard.press("Enter");
  const field = page.getByRole("textbox", {
    name: `Title of ticket "${TITLE}"`,
  });
  await expect(field).toBeFocused();
  await field.fill("Prepare the demo");
  await page.keyboard.press("Enter");
  await expect(
    page.getByRole("heading", { name: "Prepare the demo", exact: true }),
  ).toBeVisible();
});

test("a card of the board moves to another column from its menu", async ({
  page,
}) => {
  await openApp(page, "/today/kanban");
  const button = page.getByRole("button", { name: `Actions for “${TITLE}”` });
  await button.focus();
  await page.keyboard.press("Enter");
  const submenu = page.getByRole("menuitem", { name: "Move to column" });
  await expect(submenu).toBeVisible();
  for (let i = 0; i < 20; i++) {
    if (await submenu.evaluate((it) => it === document.activeElement)) break;
    await page.keyboard.press("ArrowDown");
  }
  await page.keyboard.press("ArrowRight");
  const urgent = page.getByRole("menuitem", { name: "Urgent", exact: true });
  await expect(urgent).toBeVisible();
  await urgent.focus();
  await page.keyboard.press("Enter");
  await expect(
    page.getByText(`“${TITLE}” moved to Urgent`, { exact: true }),
  ).toBeAttached();
  await expect(
    page
      .getByRole("region", { name: /^Urgent/ })
      .locator("[data-ticket-id]", { hasText: TITLE }),
  ).toBeVisible();
});

test("a ticket is reordered with the keyboard, and keeps the focus", async ({
  page,
}) => {
  await openApp(page, "/");
  const lines = page
    .getByRole("list", { name: "To do", exact: true })
    .locator("[data-ticket-id]");
  await expect(lines.nth(1)).toContainText(TITLE);
  const handle = page.getByRole("button", { name: `Reorder “${TITLE}”` });
  await handle.focus();
  await page.keyboard.press("Space");
  await page.keyboard.press("ArrowUp");
  await page.keyboard.press("Space");
  await expect(lines.first()).toContainText(TITLE);
  await expect(handle).toBeFocused();
});

test("a pull request's branch is copied from its details with the keyboard", async ({
  page,
}) => {
  // The clipboard of the computer isn't the one of the test
  await page.addInitScript(() => {
    Object.defineProperty(navigator, "clipboard", {
      value: {
        writeText: async (text: string) => {
          document.documentElement.dataset.copied = text;
        },
      },
    });
  });
  await openApp(page, "/");
  await page.getByRole("button", { name: /beacon#96/ }).click();
  const details = page.getByRole("dialog", {
    name: "New palette for the charts",
  });
  await expect(details.getByText("into main")).toBeVisible();
  await details.getByRole("button", { name: "Copy chart-palette" }).focus();
  await page.keyboard.press("Enter");
  await expect(details.getByText("Copied chart-palette")).toBeAttached();
  // Only its branch, without the one that it's merged into
  await expect(page.locator("html")).toHaveAttribute(
    "data-copied",
    "chart-palette",
  );
});

for (const [name, path] of [
  ["chantier", `/chantiers/${CHANTIER_IDS.offline}`],
  ["sprint", `/sprints/${SPRINT_IDS.current}`],
])
  test(`a refresh from Notion of a ${name} shows the new title of a ticket`, async ({
    page,
  }) => {
    await openApp(page, path);
    const line = page.locator("main [data-ticket-id]", {
      hasText: "Lock the pages being edited",
    });
    const id = await line.getAttribute("data-ticket-id");
    await page.evaluate((id) => {
      const { contents } = window.__backend.data;
      for (const { tickets } of Object.values(contents))
        for (const ticket of tickets)
          if (ticket.id === id) ticket.title = "Renamed in Notion";
    }, id);
    await page.getByRole("button", { name: "Refresh", exact: true }).click();
    await expect(
      page.locator(`main [data-ticket-id="${id}"]`).getByRole("heading"),
    ).toHaveText("Renamed in Notion");
  });

for (const [name, path] of [
  ["chantier", `/chantiers/${CHANTIER_IDS.offline}`],
  ["sprint", `/sprints/${SPRINT_IDS.current}`],
])
  test(`a refresh from Notion of a ${name} fetches the status of a new pull request at once`, async ({
    page,
  }) => {
    await openApp(page, path);
    const line = page.locator("main [data-ticket-id]", {
      hasText: "Lock the pages being edited",
    });
    const id = await line.getAttribute("data-ticket-id");
    // As just added by the refresh: known by its address only
    const label = await page.evaluate((id) => {
      const { contents } = window.__backend.data;
      const tickets = Object.values(contents).flatMap((it) => it.tickets);
      const ticket = tickets.find((it) => it.id === id);
      const merged = tickets
        .flatMap(({ links }) => links)
        .find(
          ({ snapshot }) =>
            snapshot?.type === "pull_request" && snapshot.state === "merged",
        );
      if (!ticket || !merged) throw new Error("Not in the data");
      const { snapshot: _, fetchedAt: __, ...link } = merged;
      ticket.links = [
        ...ticket.links,
        {
          ...link,
          id: crypto.randomUUID() as typeof link.id,
          ticketId: ticket.id,
        },
      ];
      return link.label;
    }, id);
    const chip = line.getByRole("listitem").filter({ hasText: label });
    await expect(chip).toHaveCount(0);
    await page.getByRole("button", { name: "Refresh", exact: true }).click();
    await expect(chip).toContainText("merged", { ignoreCase: true });
  });
