import AxeBuilder from "@axe-core/playwright";
import { expect, type Locator, type Page, test } from "@playwright/test";
import { THEMES } from "../preview";
import { CHANTIER_IDS, SPRINT_IDS } from "./data.ts";
import { type AppOptions, openApp, settle } from "./openApp.ts";

/** The view "Charts" of a sprint and of a chantier. */

const SPRINT = `/sprints/${SPRINT_IDS.current}`;
const CHANTIER = `/chantiers/${CHANTIER_IDS.offline}`;

const openCharts = (page: Page, path: string, options: AppOptions = {}) =>
  openApp(page, path, {
    ...options,
    storage: { "todai:planning-view": "charts", ...options.storage },
  });
const card = (page: Page, title: string) =>
  page.getByRole("region", { name: title, exact: true });
const pickView = (page: Page, name: string) =>
  page.getByRole("radio", { name }).click({ force: true });

test("the charts are a third view of a sprint, about all its tickets", async ({
  page,
}) => {
  await openApp(page, SPRINT);
  const main = page.getByRole("main");
  const people = main.getByRole("group", { name: "Whose tickets are shown" });
  const milo = people.getByRole("button", { name: /^Milo/ });
  const tags = page.getByText("Tags", { exact: true });
  await milo.click();
  await expect(tags).toBeVisible();
  await expect(main.getByText(/^Milo: 0% completed/)).toBeVisible();

  await pickView(page, "Charts");
  // Of everyone, as in the header
  await expect(
    card(page, "Progress").getByText(/^5 of 47 points completed/),
  ).toBeVisible();
  await expect(people).toHaveCount(0);
  await expect(tags).toHaveCount(0);
  await expect(main.getByText(/^Milo: 0% completed/)).toHaveCount(0);

  // The filters come back with the other views
  await pickView(page, "Board");
  await expect(milo).toHaveAttribute("aria-pressed", "true");
  await expect(tags).toBeVisible();

  // Kept for the other pages
  await pickView(page, "Charts");
  await page.goto(CHANTIER);
  await settle(page);
  await expect(card(page, "Days in the current status")).toBeVisible();
});

test("the other pages keep their list", async ({ page }) => {
  await openCharts(page, "/backlog");
  await expect(page.locator("main [data-ticket-id]").first()).toBeVisible();
  await expect(page.getByRole("region", { name: "Charts" })).toHaveCount(0);
});

test("the progress of a sprint is read day by day with the keyboard", async ({
  page,
}) => {
  await openCharts(page, SPRINT);
  const slider = card(page, "Progress").getByRole("slider");
  await slider.focus();
  await page.keyboard.press("Home");
  await expect(slider).toHaveAttribute(
    "aria-valuetext",
    /Mon 14.*Completed.*Scope.*Even pace/,
  );
  await page.keyboard.press("End");
  await expect(slider).toHaveAttribute("aria-valuetext", /Wed 16.*47/);
});

test("a sprint that didn't start tells only its scope", async ({ page }) => {
  await openCharts(page, `/sprints/${SPRINT_IDS.next}`);
  const progress = card(page, "Progress");
  await expect(
    progress.getByText("Starts on Dec 28, with 4 points"),
  ).toBeVisible();
  await expect(progress.getByRole("slider")).toHaveCount(0);
  await expect(
    card(page, "Days in the current status").getByText(
      "No ticket is in progress",
    ),
  ).toBeVisible();
});

test("a dot opens its ticket, then gets the focus back", async ({ page }) => {
  await openCharts(page, SPRINT);
  const dot = card(page, "Days in the current status").getByRole("button", {
    name: /Show the conflicts in a window/,
  });
  await expect(dot).toHaveAccessibleName(/Ines Calder.*days in “In review”/);
  await dot.focus();
  await page.keyboard.press("Enter");
  const dialog = page.getByRole("dialog");
  await expect(dialog).toContainText("Show the conflicts in a window");
  await page.keyboard.press("Escape");
  await expect(dialog).toBeHidden();
  await expect(dot).toBeFocused();
});

test("the points of each chantier lead to it", async ({ page }) => {
  await openCharts(page, SPRINT);
  const chantiers = card(page, "Points by chantier");
  await expect(chantiers.getByRole("listitem").last()).toContainText(
    "No chantier",
  );
  await chantiers.getByRole("link", { name: /Offline mode/ }).click();
  await expect(page).toHaveURL(new RegExp(`${CHANTIER}$`));
  await expect(card(page, "Usual time in each status")).toBeVisible();
});

test("each chart is also a table", async ({ page }) => {
  await openCharts(page, SPRINT);
  for (const [title, columns, row] of [
    ["Progress", ["Day", "Completed", "Scope", "Even pace"], /Wed 16.*47/],
    [
      "Days in the current status",
      ["Ticket", "People", "Status", "Days"],
      /Show the conflicts in a window.*Ines Calder.*In review/,
    ],
    ["Points by chantier", ["Chantier", "To do", "Total"], /Offline mode.*20/],
  ] as const) {
    const chart = card(page, title);
    const toggle = chart.getByRole("button", { name: "Show as a table" });
    await toggle.click();
    await expect(toggle).toHaveAttribute("aria-pressed", "true");
    const table = chart.getByRole("table");
    for (const name of columns)
      await expect(
        table.getByRole("columnheader", { name, exact: true }),
      ).toBeVisible();
    await expect(table.getByRole("row", { name: row })).toHaveCount(1);
    await toggle.click();
    await expect(table).toHaveCount(0);
  }
});

test("a ticket completed from its dot moves the progress", async ({ page }) => {
  const title = "Pick the colors of the new charts";
  await openCharts(page, SPRINT, {
    change: ({ data }) => {
      for (const { tickets } of Object.values(data.contents))
        for (const ticket of tickets)
          if (ticket.title === "Pick the colors of the new charts")
            ticket.startedAt = new Date("2026-12-14T10:00:00Z");
    },
  });
  const progress = card(page, "Progress");
  await expect(progress.getByText(/^5 of 47 points completed/)).toBeVisible();
  const dot = card(page, "Days in the current status").getByRole("button", {
    name: new RegExp(title),
  });
  await dot.click();
  const dialog = page.getByRole("dialog");
  await dialog
    .getByRole("checkbox", { name: "Completed" })
    .click({ force: true });
  await dialog.getByRole("button", { name: "Update" }).click();
  await expect(progress.getByText(/^8 of 47 points completed/)).toBeAttached();
  await expect(dot).toHaveCount(0);
});

test("the palette shows a ticket in the list, not in the charts", async ({
  page,
}) => {
  await openCharts(page, SPRINT);
  const title = "Round the totals the same way everywhere";
  await page.keyboard.press("ControlOrMeta+p");
  await page.getByRole("combobox").fill(title);
  await expect(page.getByRole("option").first()).toContainText(title);
  await settle(page);
  await page.keyboard.press("ControlOrMeta+Enter");
  await expect(
    page.locator("main [data-ticket-id]", { hasText: title }),
  ).toBeFocused();
  await expect(page.getByRole("radio", { name: "List" })).toBeChecked();
});

test("the charts tell when they're loading, and when they failed", async ({
  page,
}) => {
  await openCharts(page, SPRINT, { pending: ["get_planning_chart"] });
  await expect(page.getByText("Loading the charts…")).toBeAttached();

  await openCharts(page, CHANTIER, {
    failing: { get_planning_chart: "The database is locked" },
  });
  await expect(page.getByText("Could not load the charts")).toBeVisible();
  await page.evaluate(() => {
    window.__backend.failing = {};
  });
  await page.getByRole("button", { name: "Try again" }).click();
  await expect(card(page, "Progress")).toBeVisible();
});

test("a sprint without tickets has nothing to show", async ({ page }) => {
  await openCharts(page, SPRINT, {
    change: ({ data }) => {
      for (const content of Object.values(data.contents)) content.tickets = [];
    },
  });
  await expect(page.getByText("Nothing to show in charts yet")).toBeVisible();
  await expect(card(page, "Progress")).toHaveCount(0);
});

/** A chantier for long enough to tell when it ends: 14 tickets completed in 8 weeks. */
const forWeeks: AppOptions["change"] = ({ data }) => {
  const day = (count: number) =>
    new Date(Date.parse("2026-10-20T10:00:00Z") + count * 24 * 60 * 60_000);
  for (const { tickets, chantiers } of Object.values(data.contents)) {
    const model = tickets.find(
      ({ title }) => title === "Store the changes in a queue",
    );
    if (!model) continue;
    for (let i = 0; i < 14; i++) {
      const completedAt = day(6 + i * 3.6);
      tickets.push({
        ...model,
        id: `00000000-0000-4000-8000-0000000009${10 + i}` as never,
        title: `Part ${i + 1} of the queue`,
        sprintId: null,
        createdAt: day(i * 1.5),
        completedAt,
        dates: model.dates.map((date, step, { length }) => ({
          ...date,
          gotAt: new Date(
            completedAt.getTime() -
              (length - 1 - step) * (step + 1) * 12 * 60 * 60_000,
          ),
        })),
      });
    }
    const chantier = chantiers.find(({ id }) => id === model.chantierId);
    if (chantier?.notion?.page) chantier.notion.page.dueDay = "2027-01-15";
  }
};

test("a chantier tells when it's likely completed, next to its due day", async ({
  page,
}) => {
  await openCharts(page, CHANTIER, { change: forWeeks });
  const progress = card(page, "Progress");
  await expect(
    progress.getByRole("heading", {
      name: "Likely completed between Jan 6 and Jan 13",
    }),
  ).toBeVisible();
  await expect(progress.getByText("80 of 119 points completed")).toBeVisible();
  await expect(progress.getByText("Due Jan 15")).toBeVisible();
  await expect(
    progress.getByText(/^The scope before Dec 1 is an estimate/),
  ).toBeVisible();

  const slider = progress.getByRole("slider");
  await slider.focus();
  await page.keyboard.press("End");
  await page.keyboard.press("ArrowLeft");
  await expect(slider).toHaveAttribute(
    "aria-valuetext",
    /Week of Dec 7.*Completed.*Scope/,
  );
  await progress.getByRole("button", { name: "Show as a table" }).click();
  await expect(
    progress.getByRole("row", { name: /Week of Dec 7/ }),
  ).toBeVisible();
});

test("a chantier tells its usual times", async ({ page }) => {
  await openCharts(page, CHANTIER, { change: forWeeks });
  const times = card(page, "Usual time in each status");
  await expect(
    times.getByRole("heading", { name: /usually takes the longest/ }),
  ).toBeVisible();
  await expect(times.getByRole("listitem")).toHaveCount(3);
  await expect(times.getByRole("listitem").first()).toContainText("17 of 17");
  await expect(card(page, "Points by chantier")).toHaveCount(0);
});

test("a chantier gives no date without enough completed tickets", async ({
  page,
}) => {
  await openCharts(page, CHANTIER);
  const progress = card(page, "Progress");
  await expect(
    progress.getByText("Not enough completed tickets yet"),
  ).toBeVisible();
  await expect(progress.getByText("10 of 45 points completed")).toBeVisible();
  await expect(progress.getByRole("slider")).toHaveCount(0);
  await expect(
    card(page, "Usual time in each status").getByText(
      "Not enough completed tickets with dates yet",
    ),
  ).toBeVisible();
});

for (const [kind, path, last] of [
  ["sprint", SPRINT, /^Offline mode/],
  ["chantier", CHANTIER, /^Show as a table/],
] as const) {
  test(`the charts of a ${kind} are read with the keyboard only`, async ({
    page,
  }) => {
    await openApp(page, path, { change: forWeeks });
    await page.getByRole("radio", { name: "List" }).focus();
    await page.keyboard.press("ArrowRight");
    await page.keyboard.press("ArrowRight");
    await expect(page.getByRole("radio", { name: "Charts" })).toBeFocused();
    await settle(page);

    const goTo = async (target: Locator) => {
      for (let i = 0; i < 40; i++) {
        if (await target.evaluate((it) => it === document.activeElement))
          return;
        // As in Safari, Tab alone only goes to the fields
        await page.keyboard.press("Alt+Tab");
      }
      await expect(target).toBeFocused();
    };
    const progress = card(page, "Progress");
    const table = progress.getByRole("button", { name: "Show as a table" });
    await goTo(table);
    await page.keyboard.press("Space");
    await expect(progress.getByRole("table")).toBeVisible();
    await page.keyboard.press("Space");

    const slider = progress.getByRole("slider");
    await goTo(slider);
    await page.keyboard.press("Home");
    const first = await slider.getAttribute("aria-valuetext");
    await page.keyboard.press("ArrowRight");
    await expect(slider).not.toHaveAttribute("aria-valuetext", first ?? "");

    const days = card(page, "Days in the current status");
    const dot = days.getByRole("button", { name: /days? in “/ }).first();
    await goTo(dot);
    await expect(dot).toBeInViewport();
    await page.keyboard.press("Enter");
    await expect(page.getByRole("dialog")).toBeVisible();
    await page.keyboard.press("Escape");
    await expect(page.getByRole("dialog")).toBeHidden();
    await expect(dot).toBeFocused();

    const end =
      kind === "sprint"
        ? card(page, "Points by chantier").getByRole("link", { name: last })
        : card(page, "Usual time in each status").getByRole("button", {
            name: last,
          });
    await goTo(end);
    await expect(end).toBeInViewport();
  });
}

for (const theme of THEMES) {
  for (const [kind, width] of [
    ["sprint", 1280],
    ["sprint", 640],
    ["chantier", 1280],
    ["chantier", 640],
  ] as const) {
    test(`the charts of a ${kind} are accessible in ${theme}, ${width}px wide`, async ({
      page,
    }) => {
      await page.setViewportSize({ width, height: 900 });
      const { errors, unknownCommands } = await openCharts(
        page,
        kind === "sprint" ? SPRINT : CHANTIER,
        { theme, change: forWeeks },
      );
      await expect(card(page, "Usual time in each status")).toBeVisible();
      const { violations } = await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"])
        .analyze();
      expect(violations).toEqual([]);
      expect(errors).toEqual([]);
      expect(await unknownCommands()).toEqual([]);
      const overflow = await page
        .getByRole("region", { name: "Charts" })
        .evaluate((it) => it.scrollWidth - it.clientWidth);
      expect(overflow).toBeLessThanOrEqual(0);
    });
  }
}
