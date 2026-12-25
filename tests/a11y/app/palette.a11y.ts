import { expect, type Locator, type Page, test } from "@playwright/test";
import { tabTo } from "../preview";
import { CHANTIER_IDS, SPRINT_IDS } from "./data";
import { type AppOptions, openApp, settle } from "./openApp";

const paletteOf = (page: Page) => {
  const palette = page.getByRole("dialog", { name: "Search or go to" });
  return {
    palette,
    field: palette.getByRole("combobox"),
    selected: palette.getByRole("option", { selected: true }),
    group: (name: string) => palette.getByRole("group", { name, exact: true }),
    groups: () =>
      palette
        .getByRole("group")
        .evaluateAll((all) =>
          all.map(
            (it) =>
              document
                .getElementById(it.getAttribute("aria-labelledby") ?? "")
                ?.textContent?.trim() ?? "",
          ),
        ),
  };
};

const openPalette = async (page: Page) => {
  const parts = paletteOf(page);
  await page.keyboard.press("ControlOrMeta+p");
  await expect(parts.field).toBeFocused();
  return parts;
};

/** Types `text`, then waits for its results. */
const type = async (
  page: Page,
  { field }: { field: Locator },
  text: string,
) => {
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.type(text);
  await expect(field).toHaveValue(text);
  await expect(field).not.toHaveAttribute("aria-busy");
};

const openAppAt = async (page: Page, path: string, options?: AppOptions) => {
  const app = await openApp(page, path, options);
  return {
    expectNoErrors: async () => {
      expect(await app.unknownCommands()).toEqual([]);
      expect(app.errors).toEqual([]);
    },
  };
};

test("the palette opens with its shortcut, closes, and gives the focus back", async ({
  page,
}) => {
  const app = await openAppAt(page, "/backlog");
  // Whether the page keeps the shortcut from the system, that would print it
  await page.evaluate(() => {
    addEventListener("keydown", (event) => {
      if (event.key === "p")
        document.body.dataset.kept = String(event.defaultPrevented);
    });
  });
  const kept = page.locator("body");
  const link = page.getByRole("link", { name: "Calendar" });
  await tabTo(page, link);

  const { palette, field, groups } = await openPalette(page);
  await expect(kept).toHaveAttribute("data-kept", "true");
  expect(await groups()).toEqual(["Pages"]);
  await page.keyboard.type("sprint");
  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();
  await expect(link).toBeFocused();

  await openPalette(page);
  await expect(field).toHaveValue("");
  await page.keyboard.press("ControlOrMeta+p");
  await expect(palette).toBeHidden();
  await expect(link).toBeFocused();
  await app.expectNoErrors();
});

test("the palette opens from the side panel, even collapsed", async ({
  page,
}) => {
  await openAppAt(page, "/");
  const panel = page.getByRole("complementary", { name: "Side panel" });
  const { palette, field } = paletteOf(page);
  await panel.getByRole("button", { name: /^Search/ }).click();
  await expect(field).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(palette).toBeHidden();

  await panel.getByRole("button", { name: /Collapse/ }).click();
  await panel.getByRole("button", { name: /^Search/ }).hover();
  await expect(
    page.locator("[popover]").filter({ hasText: /Search.*P/ }),
  ).toBeVisible();
});

test("the palette doesn't open above a window, nor without a workspace", async ({
  page,
}) => {
  await openAppAt(page, "/backlog");
  const parts = await openPalette(page);
  await type(page, parts, "forgive typos");
  await page.keyboard.press("Enter");
  const window = page.getByRole("dialog", { name: "Edit an existing ticket" });
  await expect(window).toBeVisible();
  await page.keyboard.press("ControlOrMeta+p");
  await expect(window).toBeVisible();
  await expect(parts.palette).toBeHidden();

  const other = await page.context().newPage();
  await openApp(other, "/settings/workspace", {
    change: (backend) => {
      backend.data.workspaces = [];
    },
  });
  await other.keyboard.press("ControlOrMeta+p");
  await expect(paletteOf(other).palette).toBeHidden();
});

test("the palette finds everything of the workspace, in its groups", async ({
  page,
}) => {
  const app = await openAppAt(page, "/");
  const parts = await openPalette(page);
  const { palette, selected, group, groups } = parts;

  // The name of a page, and tickets
  await type(page, parts, "sprint");
  expect(await groups()).toEqual(["Sprints", "Pages", "Tickets"]);
  await expect(selected).toContainText("Sprint 24");
  await expect(selected).toContainText("Current sprint");

  await type(page, parts, "milo");
  expect(await groups()).toEqual(["People", "Tickets", "Notes"]);
  await expect(selected).toContainText("Milo Arden");

  await type(page, parts, "offline");
  await expect(group("Chantiers").getByRole("option")).toContainText([
    "Offline mode",
  ]);

  await type(page, parts, "the");
  await expect(
    palette.getByText("More tickets agree. Type more words.").first(),
  ).toBeVisible();
  await expect(group("Tickets").getByRole("option")).toHaveCount(8);

  await type(page, parts, "lightest");
  expect(await groups()).toEqual(["Notes"]);
  await expect(selected).toContainText("the second library is the lightest");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/calendar\/notes\/2026-12-08$/);
  await app.expectNoErrors();
});

test("the palette finds a ticket by its Notion ID", async ({ page }) => {
  await openAppAt(page, "/");
  const parts = await openPalette(page);
  await type(page, parts, "round the totals");
  const row = parts.group("Tickets").getByRole("option");
  const id = /HAR-\d+/.exec((await row.textContent()) ?? "")?.[0] ?? "";
  expect(id).not.toBe("");
  await type(page, parts, id.toLowerCase());
  await expect(parts.selected).toContainText("Round the totals");
  await type(page, parts, id.replace("HAR-", ""));
  await expect(parts.selected).toContainText("Round the totals");
});

test("a ticket opens above the page, then gives the focus back", async ({
  page,
}) => {
  const path = `/chantiers/${CHANTIER_IDS.offline}`;
  await openAppAt(page, path);
  const link = page.getByRole("link", { name: "Backlog" });
  await tabTo(page, link);
  const parts = await openPalette(page);
  await type(page, parts, "forgive typos");
  await page.keyboard.press("Enter");

  const window = page.getByRole("dialog", { name: "Edit an existing ticket" });
  await expect(window.getByLabel("Title")).toHaveValue(
    "Make the search forgive typos",
  );
  await expect(page).toHaveURL(new RegExp(`${path}$`));
  await page.keyboard.press("Escape");
  await expect(window).toBeHidden();
  await expect(link).toBeFocused();
});

test("Enter waits for the results of what's typed", async ({ page }) => {
  await openAppAt(page, "/");
  const { palette } = await openPalette(page);
  await page.keyboard.type("backlog");
  await page.keyboard.press("Enter");
  await expect(palette).toBeHidden();
  await expect(page).toHaveURL(/\/backlog$/);
});

test("the palette stays usable when the search fails", async ({ page }) => {
  await openApp(page, "/", { failing: { search_palette: "Out of order" } });
  const parts = await openPalette(page);
  await type(page, parts, "search");
  await expect(
    parts.palette.getByText("Could not search the tickets and the notes"),
  ).toBeVisible();
  expect(await parts.groups()).toEqual(["Chantiers"]);
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(new RegExp(`${CHANTIER_IDS.search}$`));
});

test("the palette shows first what was opened last, in this workspace", async ({
  page,
}) => {
  await openAppAt(page, `/sprints/${SPRINT_IDS.current}`);
  await page.goto(`/chantiers/${CHANTIER_IDS.search}`);
  await settle(page);
  let parts = await openPalette(page);
  await type(page, parts, "forgive typos");
  await page.keyboard.press("Enter");
  const window = page.getByRole("dialog", { name: "Edit an existing ticket" });
  await expect(window).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(window).toBeHidden();

  // Without the page itself, and kept once the application is opened again
  await page.reload();
  await settle(page);
  parts = await openPalette(page);
  const recent = parts.group("Recent").getByRole("option");
  await expect(recent).toContainText([
    "Make the search forgive typos",
    "Sprint 24",
  ]);
  await expect(recent).toHaveCount(2);
  const stored = await page.evaluate(() =>
    Object.entries(localStorage)
      .filter(([key]) => key.startsWith("todai:recent:"))
      .map(([, value]) => value),
  );
  expect(stored).toHaveLength(1);
  expect(stored[0]).not.toContain("typos");
});

test("a draft that can't be saved still asks before leaving its note", async ({
  page,
}) => {
  await openApp(page, "/today/notes", {
    failing: { save_note: "The disk is full" },
  });
  const editor = page.getByRole("main").getByRole("textbox").first();
  await editor.click();
  await page.keyboard.type("More ");
  const before = await editor.textContent();
  const parts = await openPalette(page);
  await type(page, parts, "backlog");
  expect(await editor.textContent()).toBe(before);
  await page.keyboard.press("Enter");
  await expect(page.getByRole("alertdialog")).toBeVisible();
  await expect(page).toHaveURL(/\/today\/notes$/);
});
