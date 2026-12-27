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

let checkErrors: (() => Promise<void>) | undefined;
/** As `openApp`: also checks at the end of the test that nothing went wrong. */
const openAppAt = async (page: Page, path: string, options?: AppOptions) => {
  const app = await openApp(page, path, options);
  checkErrors = async () => {
    expect(await app.unknownCommands()).toEqual([]);
    expect(app.errors).toEqual([]);
  };
};
test.afterEach(async () => {
  const check = checkErrors;
  checkErrors = undefined;
  await check?.();
});

test("the palette opens with its shortcut, closes, and gives the focus back", async ({
  page,
}) => {
  await openAppAt(page, "/backlog");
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
  await openAppAt(page, "/");
  const parts = await openPalette(page);
  const { palette, selected, group, groups } = parts;

  // The name of a page, and tickets
  await type(page, parts, "sprint");
  expect(await groups()).toEqual(["Sprints", "Pages", "Tickets", "Actions"]);
  await expect(selected).toContainText("Sprint 24");
  await expect(selected).toContainText("Current sprint");

  await type(page, parts, "milo");
  expect(await groups()).toEqual(["People", "Tickets", "Notes", "Actions"]);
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
  expect(await groups()).toEqual(["Notes", "Actions"]);
  await expect(selected).toContainText("the second library is the lightest");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/calendar\/notes\/2026-12-08$/);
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

test("the palette searches one text at a time, then the last one typed", async ({
  page,
}) => {
  await openApp(page, "/");
  const { palette, field } = await openPalette(page);
  // As slow as in a large workspace
  await page.evaluate(() => {
    const tauri = Reflect.get(window, "__TAURI_INTERNALS__");
    const { invoke } = tauri;
    const seen = { searched: [] as string[], running: 0, most: 0 };
    Object.assign(window, { seen });
    tauri.invoke = async (name: string, args: { query: string }) => {
      if (name !== "search_palette") return invoke(name, args);
      seen.searched.push(args.query);
      seen.running += 1;
      seen.most = Math.max(seen.most, seen.running);
      await new Promise((resolve) => setTimeout(resolve, 200));
      seen.running -= 1;
      return invoke(name, args);
    };
  });
  await field.pressSequentially("offline", { delay: 20 });
  await expect(field).not.toHaveAttribute("aria-busy", "true");
  await expect(palette.getByRole("option").first()).toBeVisible();
  const seen = await page.evaluate(() => Reflect.get(window, "seen"));
  expect(seen.most).toBe(1);
  expect(seen.searched[0]).toBe("o");
  expect(seen.searched.at(-1)).toBe("offline");
  expect(seen.searched.length).toBeLessThan("offline".length);
});

test("the palette stays usable when the search fails", async ({ page }) => {
  await openApp(page, "/", { failing: { search_palette: "Out of order" } });
  const parts = await openPalette(page);
  await type(page, parts, "search");
  await expect(
    parts.palette.getByText("Could not search the tickets and the notes"),
  ).toBeVisible();
  expect(await parts.groups()).toEqual(["Chantiers", "Actions"]);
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

/** Shows the ticket that `text` finds in its list, from the palette. */
const showInList = async (page: Page, text: string) => {
  const parts = await openPalette(page);
  await type(page, parts, text);
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(parts.palette).toBeHidden();
};
/** The ticket called `title` in the page: it has the focus once it's shown. */
const ticketOf = (page: Page, title: string) =>
  page.getByRole("main").locator("[data-ticket-id]", { hasText: title });

for (const [where, title, path] of [
  [
    "its sprint",
    "Round the totals the same way everywhere",
    `/sprints/${SPRINT_IDS.current}`,
  ],
  [
    "its chantier",
    "Send the attachments too",
    `/chantiers/${CHANTIER_IDS.offline}`,
  ],
  ["Today", "Fix the date picker that closes too early", "/"],
  ["the calendar", "Reply to the feedback on the release notes", "/calendar"],
]) {
  test(`the palette shows a ticket in ${where}`, async ({ page }) => {
    await openAppAt(page, "/settings/appearance");
    await showInList(page, title);
    await expect.poll(() => new URL(page.url()).pathname).toBe(path);
    await expect(ticketOf(page, title)).toBeFocused();
    await expect(ticketOf(page, title)).toBeInViewport();
  });
}

test("the palette opens a month and a week of the calendar for a ticket", async ({
  page,
}) => {
  await openAppAt(page, "/calendar", {
    change: ({ data }) => {
      const [workspace] = Object.values(data.contents);
      const [model] = workspace.tickets.filter((it) => !it.sprintId);
      workspace.tickets.push(
        ...["2026-09-08", "2026-10-06"].map((day) => ({
          ...model,
          id: `00000000-0000-4000-8000-0000${day.replaceAll("-", "")}` as never,
          title: `Paint the lighthouse of ${day}`,
          chantierId: null,
          completed: true,
          day,
        })),
      );
    },
  });
  await showInList(page, "lighthouse of 2026-10-06");
  const ticket = ticketOf(page, "Paint the lighthouse of 2026-10-06");
  await expect(ticket).toBeFocused();
  await expect(ticket).toBeInViewport();

  // Closed since, then asked for again
  const month = page.getByRole("button", { name: /^October 2026/ });
  await month.click();
  await expect(month).toHaveAttribute("aria-expanded", "false");
  await showInList(page, "lighthouse of 2026-10-06");
  await expect(ticket).toBeFocused();

  // Hidden by a search of the page
  await page.getByRole("searchbox").fill("demo");
  await settle(page);
  await showInList(page, "lighthouse of 2026-09-08");
  await page.getByRole("button", { name: "Show it" }).click();
  await expect(
    ticketOf(page, "Paint the lighthouse of 2026-09-08"),
  ).toBeFocused();
});

/** Makes the current sprint long: a hundred tickets left, then as many completed ones. */
const withBuoys: AppOptions["change"] = ({ data }) => {
  const [workspace] = Object.values(data.contents);
  const model = workspace.tickets.find(
    ({ title }) => title === "Document the offline mode",
  );
  if (!model) return;
  for (let i = 100; i < 300; i++)
    workspace.tickets.push({
      ...model,
      id: `00000000-0000-4000-8000-000000000${i}` as never,
      title: `Paint the buoy ${i}`,
      completed: i >= 200,
      position: `z${i}`,
    });
};

for (const view of ["list", "board"]) {
  test(`the palette shows a ticket far down a long ${view}`, async ({
    page,
  }) => {
    await openAppAt(page, "/", {
      storage: { "todai:planning-view": view },
      change: withBuoys,
    });
    await showInList(page, "buoy 177");
    await expect(ticketOf(page, "Paint the buoy 177")).toBeFocused();
    await expect(ticketOf(page, "Paint the buoy 177")).toBeInViewport();
    // Of the completed ones too, from the page itself
    await showInList(page, "buoy 288");
    await expect(ticketOf(page, "Paint the buoy 288")).toBeFocused();
    await expect(ticketOf(page, "Paint the buoy 288")).toBeInViewport();
  });
}

/** Makes the page know late what it shows above its list: `answer` gives it. */
const holdNotices = (page: Page) =>
  page.evaluate(() => {
    const held = Promise.withResolvers<void>();
    const tauri = (window as never as { __TAURI_INTERNALS__: Tauri })
      .__TAURI_INTERNALS__;
    type Tauri = { invoke: (name: string, ...rest: unknown[]) => unknown };
    const { invoke } = tauri;
    tauri.invoke = async (name, ...rest) => {
      if (["get_ticket_sync", "list_sprint_offers"].includes(name))
        await held.promise;
      return invoke(name, ...rest);
    };
    window.addEventListener("answer", () => held.resolve(), { once: true });
  });
const answer = async (page: Page) => {
  const notice = page.getByText("3 tickets are in this sprint in Notion");
  await expect(notice).toHaveCount(0);
  await page.evaluate(() => window.dispatchEvent(new Event("answer")));
  await expect(notice).toBeVisible();
  await settle(page);
};

test("a ticket stays in view when what's above its list comes later", async ({
  page,
}) => {
  await openAppAt(page, "/", { change: withBuoys });
  await holdNotices(page);
  await showInList(page, "buoy 177");
  const ticket = ticketOf(page, "Paint the buoy 177");
  await expect(ticket).toBeFocused();
  await expect(ticket).toBeInViewport();
  await answer(page);
  await expect(ticket).toBeFocused();
  await expect(ticket).toBeInViewport();
});

test("a ticket that was shown lets the user scroll away from it", async ({
  page,
}) => {
  await openAppAt(page, "/", { change: withBuoys });
  await holdNotices(page);
  await showInList(page, "buoy 177");
  const ticket = ticketOf(page, "Paint the buoy 177");
  await expect(ticket).toBeFocused();
  await ticket.hover();
  await page.mouse.wheel(0, -3000);
  await expect(ticket).not.toBeInViewport();
  await answer(page);
  await expect(ticket).not.toBeInViewport();
});

test("the palette tells that the filters of the page hide a ticket", async ({
  page,
}) => {
  await openAppAt(page, `/sprints/${SPRINT_IDS.current}`);
  const main = page.getByRole("main");
  const milo = main
    .getByRole("group", { name: "Whose tickets are shown" })
    .getByRole("button", { name: /^Milo/ });
  await milo.click();
  const title = "Round the totals the same way everywhere";
  await expect(ticketOf(page, title)).toBeHidden();

  await showInList(page, title);
  await expect(
    page.getByText(`“${title}” is hidden by the filters`),
  ).toBeVisible();
  await expect(milo).toHaveAttribute("aria-pressed", "true");
  await page.getByRole("button", { name: "Show it" }).click();
  await expect(milo).toHaveAttribute("aria-pressed", "false");
  await expect(ticketOf(page, title)).toBeFocused();
});

test("the palette tells that the status of a ticket hides it", async ({
  page,
}) => {
  await openAppAt(page, `/sprints/${SPRINT_IDS.current}`, {
    storage: { "todai:sprint-ticket-sort": "status" },
    change: ({ data }) => {
      for (const { statuses } of Object.values(data.contents))
        for (const status of statuses.statuses) status.isHidden = true;
    },
  });
  const title = "Round the totals the same way everywhere";
  await showInList(page, title);
  const message = page.getByText(`“${title}” is hidden by its status`);
  await expect(message).toBeVisible();
  await page
    .locator("section", { has: message })
    .getByRole("button", { name: "Configure" })
    .click();
  await expect(page.getByRole("dialog")).toBeVisible();
});

test("the palette opens the window of a ticket that no page lists", async ({
  page,
}) => {
  await openAppAt(page, "/backlog", {
    change: ({ data }) => {
      const [workspace] = Object.values(data.contents);
      const model = workspace.tickets.find(({ sprintId }) => !sprintId);
      if (model)
        Object.assign(model, {
          title: "Paint the lighthouse",
          chantierId: null,
          day: "2027-01-04",
        });
    },
  });
  await showInList(page, "paint the lighthouse");
  await expect(
    page.getByRole("dialog", { name: "Edit an existing ticket" }),
  ).toBeVisible();
  await expect(page).toHaveURL(/\/backlog$/);
});

test("the palette highlights a person in both tabs of Team View", async ({
  page,
}) => {
  await openAppAt(page, "/backlog");
  let parts = await openPalette(page);
  await type(page, parts, "milo");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/recap$/);
  const main = page.getByRole("main");
  await expect(main.getByRole("region", { name: "Milo Arden" })).toBeFocused();

  await main.getByRole("tab", { name: "Constellation" }).click();
  const nora = main.getByRole("button", { name: /^Nora Lind/ });
  await expect(nora).toHaveAttribute("aria-pressed", "false");
  parts = await openPalette(page);
  await type(page, parts, "nora");
  await page.keyboard.press("Enter");
  await expect(nora).toHaveAttribute("aria-pressed", "true");
});

test("the palette creates a ticket on the current day", async ({ page }) => {
  await openAppAt(page, "/backlog");
  const parts = await openPalette(page);
  await type(page, parts, "offline");
  await expect(parts.selected).not.toContainText("Create the ticket");
  await expect(parts.palette.getByRole("option").last()).toContainText(
    "Create the ticket “offline”",
  );

  await type(page, parts, "Varnish the rowing boat");
  await expect(parts.selected).toContainText(
    "Create the ticket “Varnish the rowing boat”",
  );
  await page.keyboard.press("Enter");
  await expect(parts.palette).toBeHidden();
  await expect(
    page.getByText("Created “Varnish the rowing boat”"),
  ).toBeVisible();
  await page.getByRole("button", { name: "Open", exact: true }).click();
  const window = page.getByRole("dialog", { name: "Edit an existing ticket" });
  await expect(window.getByLabel("Title")).toHaveValue(
    "Varnish the rowing boat",
  );
  await page.keyboard.press("Escape");
  await expect(window).toBeHidden();
  await showInList(page, "varnish the rowing");
  await expect(page).toHaveURL(/\/$/);
  await expect(ticketOf(page, "Varnish the rowing boat")).toBeFocused();
});

test("the palette keeps the text of a ticket that can't be created", async ({
  page,
}) => {
  await openApp(page, "/backlog", {
    failing: { create_ticket: "The disk is full" },
  });
  const parts = await openPalette(page);
  await type(page, parts, "Varnish the rowing boat");
  await page.keyboard.press("Enter");
  const error = parts.palette.getByText(/^Could not create.*disk is full/);
  await expect(error).toBeVisible();
  await expect(parts.field).toHaveValue("Varnish the rowing boat");
  await expect(parts.field).toBeFocused();
  await page.keyboard.type("s");
  await expect(error).toBeHidden();
});

test("the palette refreshes from Notion, with the chantier on the screen", async ({
  page,
}) => {
  await openAppAt(page, `/chantiers/${CHANTIER_IDS.offline}`);
  const asked = () =>
    page.evaluate(() =>
      window.__backend.calls
        .filter(
          ({ name, args }) =>
            name.startsWith("refresh_") &&
            Object.values(args as Record<string, unknown>).some(
              (it) => it === true || it === "asked",
            ),
        )
        .map(({ name }) => name)
        .sort(),
    );
  expect(await asked()).toEqual([]);
  let parts = await openPalette(page);
  await type(page, parts, "refresh from");
  await page.keyboard.press("Enter");
  await expect(parts.palette).toBeHidden();
  await expect(page.getByText("Up to date with Notion")).toBeVisible();
  expect(await asked()).toEqual([
    "refresh_chantiers",
    "refresh_sprints",
    "refresh_synced_tickets",
  ]);

  await openAppAt(page, "/", {
    change: ({ data }) => {
      data.providers.problems.notion = { kind: "offline" };
    },
  });
  parts = await openPalette(page);
  await type(page, parts, "refresh from");
  await page.keyboard.press("Enter");
  await expect(page.getByText("Notion could not be reached")).toBeVisible();
});

test("the palette changes the workspace and the theme", async ({ page }) => {
  await openAppAt(page, "/backlog");
  const root = page.locator("html");
  let parts = await openPalette(page);
  await type(page, parts, "theme");
  await expect(parts.group("Actions")).not.toContainText("dark theme");
  await type(page, parts, "light theme");
  await expect(parts.selected).toContainText("Use the light theme");
  await page.keyboard.press("Enter");
  await expect(root).toHaveAttribute("data-theme", "light");

  parts = await openPalette(page);
  await type(page, parts, "pottery");
  await expect(parts.selected).toContainText("Open “Pottery studio”");
  await page.keyboard.press("Enter");
  await expect(
    page
      .getByRole("complementary", { name: "Side panel" })
      .getByRole("button", { name: /Pottery studio/ }),
  ).toBeVisible();
  await openPalette(page);
  expect(await parts.groups()).not.toContain("Recent");
});

test("the palette only has what's usable without its workspace", async ({
  page,
}) => {
  await openAppAt(page, "/settings/workspace", {
    change: ({ data }) => {
      for (const workspace of data.workspaces)
        if (workspace.isActive) workspace.available = false;
    },
  });
  const parts = await openPalette(page);
  expect(await parts.groups()).toEqual(["Pages", "Actions"]);
  await expect(parts.group("Pages").getByRole("option")).toHaveText([
    /Workspaces/,
    /Backups/,
    /Integrations/,
    /Team/,
    /Appearance/,
  ]);
  await expect(parts.group("Actions").getByRole("option")).toContainText([
    "Pottery studio",
    "Use the theme of the system",
    "Use the light theme",
  ]);
  await type(page, parts, "offline");
  await expect(parts.palette.getByText("No results").first()).toBeVisible();
});

test("the palette opens again right after it closes", async ({ page }) => {
  await openAppAt(page, "/backlog");
  const { palette, field } = await openPalette(page);
  // In the page: no key of Playwright is fast enough to come before the `close` event each time
  await page.evaluate(async () => {
    document.querySelector<HTMLDialogElement>("dialog:modal")?.requestClose();
    for (let i = 0; i < 10; i++) await Promise.resolve();
    const isMac = navigator.platform.startsWith("Mac");
    dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "p",
        metaKey: isMac,
        ctrlKey: !isMac,
        cancelable: true,
      }),
    );
  });
  await expect(field).toBeFocused();
  await page.keyboard.type("sprint");
  await expect(field).toHaveValue("sprint");
  await expect(palette).toBeVisible();
});

/** What the palette calls each page, and its path. */
const PAGES = [
  ["Today", "/"],
  ["Notes of today", "/today/notes"],
  ["Kanban of today", "/today/kanban"],
  ["Backlog", "/backlog"],
  ["Sprints", "/sprints"],
  ["Chantiers", "/chantiers"],
  ["Team View", "/recap"],
  ["Calendar", "/calendar"],
  ["Workspaces", "/settings/workspace"],
  ["Backups", "/settings/backups"],
  ["Integrations", "/settings/integrations"],
  ["Team", "/settings/team"],
  ["Appearance", "/settings/appearance"],
] as const;

test("the palette goes from each page to the next one, with the keyboard only", async ({
  page,
}) => {
  await openAppAt(page, "/settings/appearance");
  for (const [name, path] of PAGES) {
    const parts = await openPalette(page);
    // The arrow keys go through what's found, and around it
    await type(page, parts, name);
    const first = await parts.selected.textContent();
    await page.keyboard.press("ArrowUp");
    await expect(parts.selected).toContainText("Create the ticket");
    await page.keyboard.press("ArrowDown");
    await expect(parts.selected).toHaveText(first ?? "");
    const wanted = parts
      .group("Pages")
      .getByRole("option")
      .filter({ hasText: new RegExp(`^\\s*${name}\\s*(Settings)?\\s*$`) });
    await expect(wanted).toHaveCount(1);
    for (let i = 0; i < 20; i++) {
      if ((await wanted.getAttribute("aria-selected")) === "true") break;
      await page.keyboard.press("ArrowDown");
    }
    await expect(wanted).toHaveAttribute("aria-selected", "true");
    await page.keyboard.press("Enter");
    await expect(parts.palette).toBeHidden();
    await expect(page).toHaveURL((url) => url.pathname === path);
    await settle(page);

    // Then closing it changes nothing there
    await openPalette(page);
    await page.keyboard.press("Escape");
    await expect(parts.palette).toBeHidden();
    await expect(page).toHaveURL((url) => url.pathname === path);
  }
});

for (const path of [
  `/sprints/${SPRINT_IDS.current}`,
  `/chantiers/${CHANTIER_IDS.offline}`,
])
  test(`the palette opens a page from ${path.split("/")[1]}'s details`, async ({
    page,
  }) => {
    await openAppAt(page, path);
    const parts = await openPalette(page);
    await type(page, parts, "calendar");
    await page.keyboard.press("Enter");
    await expect(page).toHaveURL(/\/calendar$/);
  });

const savedNotes = (page: Page) =>
  page.evaluate(() =>
    window.__backend.calls
      .filter(({ name }) => name === "save_note")
      .map(({ args }) => (args as { content: string }).content),
  );

test("the palette saves a draft before it opens another page or workspace", async ({
  page,
}) => {
  for (const [text, isLeft] of [
    ["backlog", () => expect(page).toHaveURL(/\/backlog$/)],
    [
      "pottery",
      () =>
        expect(
          page
            .getByRole("complementary", { name: "Side panel" })
            .getByRole("button", { name: /Pottery studio/ }),
        ).toBeVisible(),
    ],
  ] as const) {
    await openAppAt(page, "/today/notes");
    await page.getByRole("main").getByRole("textbox").first().click();
    await page.keyboard.type("Kiln ");
    const parts = await openPalette(page);
    await type(page, parts, text);
    await page.keyboard.press("Enter");
    await isLeft();
    expect((await savedNotes(page)).at(-1)).toContain("Kiln ");
  }
});

test("a draft that can't be saved asks before the palette opens a workspace", async ({
  page,
}) => {
  await openApp(page, "/today/notes", {
    failing: { save_note: "The disk is full" },
  });
  const workspace = page
    .getByRole("complementary", { name: "Side panel" })
    .getByRole("button", { name: /Harbor|Pottery studio/ });
  await page.getByRole("main").getByRole("textbox").first().click();
  await page.keyboard.type("Kiln ");
  const parts = await openPalette(page);
  await type(page, parts, "pottery");
  await page.keyboard.press("Enter");
  const question = page.getByRole("alertdialog");
  await expect(question).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(question).toBeHidden();
  await expect(workspace).toContainText("Harbor");
  await expect(page.getByRole("main")).toContainText("Kiln");
});

test("the palette shows the note that was open, until it's emptied", async ({
  page,
}) => {
  await openAppAt(page, "/today/notes");
  let parts = await openPalette(page);
  expect(await parts.groups()).toEqual(["Pages"]);
  await type(page, parts, "backlog");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/backlog$/);
  parts = await openPalette(page);
  await expect(parts.group("Recent").getByRole("option")).toHaveText([/Note/]);
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/today\/notes$/);

  await page.getByRole("main").getByRole("textbox").first().click();
  await page.keyboard.press("ControlOrMeta+a");
  await page.keyboard.press("Backspace");
  parts = await openPalette(page);
  await type(page, parts, "backlog");
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/backlog$/);
  await openPalette(page);
  await expect.poll(parts.groups).toEqual(["Pages"]);
});
