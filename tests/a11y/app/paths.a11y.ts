import { expect, type Locator, type Page, test } from "@playwright/test";
import { tab, tabTo } from "../preview";
import { openApp } from "./openApp";

/*
 * What a day is made of, from start to end, with the keyboard only: nothing here points or gives the focus by itself.
 * Moving a ticket is in `tickets.a11y.ts`.
 */

const TITLE = "Water the plants";

/** Moves in an open menu with the arrows until `item` has the focus. */
const arrowTo = async (page: Page, item: Locator) => {
  await expect(item).toBeVisible();
  for (let i = 0; i < 30; i++) {
    if (await item.evaluate((it) => it === document.activeElement)) return;
    await page.keyboard.press("ArrowDown");
  }
  await expect(item).toBeFocused();
};

test("a ticket is created, completed, then deleted", async ({ page }) => {
  const { errors } = await openApp(page, "/");
  await tabTo(page, page.getByRole("combobox", { name: "New ticket" }));
  await page.keyboard.type(TITLE);
  await page.keyboard.press("Enter");
  const ticket = page.locator("[data-ticket-id]", { hasText: TITLE });
  await expect(ticket).toBeVisible();

  const checkbox = ticket.getByRole("checkbox").last();
  await tabTo(page, checkbox);
  await page.keyboard.press("Space");
  await expect(checkbox).toBeChecked();
  // It's among the completed ones now, still with the focus
  await expect(checkbox).toBeFocused();
  await expect(
    page
      .getByRole("list", { name: "To do", exact: true })
      .locator("[data-ticket-id]", { hasText: TITLE }),
  ).toHaveCount(0);

  await tabTo(
    page,
    page.getByRole("button", { name: `Actions for “${TITLE}”` }),
  );
  await page.keyboard.press("Enter");
  await arrowTo(page, page.getByRole("menuitem", { name: /^Delete/ }));
  await page.keyboard.press("Enter");
  // In place, and still with the focus
  await expect(page.getByRole("menuitem", { name: "Confirm" })).toBeFocused();
  await page.keyboard.press("Enter");
  await expect(ticket).toHaveCount(0);
  // Not lost with the ticket: on one next to it
  await expect(page.locator("[data-ticket-id] :focus")).toHaveCount(1);
  expect(errors).toEqual([]);
});

test("a note is written from the side panel, and is still there after another page", async ({
  page,
}) => {
  const { errors } = await openApp(page, "/");
  const panel = page.getByRole("complementary", { name: "Side panel" });
  const editor = page.locator("main textarea");
  await tabTo(page, panel.getByRole("link", { name: /^Notes/ }));
  await page.keyboard.press("Enter");
  await expect(editor).toBeVisible();

  await tabTo(page, editor);
  await page.keyboard.press("Meta+ArrowDown");
  await page.keyboard.type("\n\nCall the harbor back");
  await expect(
    page.getByText("Call the harbor back", { exact: true }).last(),
  ).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(editor).not.toBeFocused();
  // On to what follows it, rather than back to the start of the page
  await tab(page);
  await expect(page.locator("main :focus")).toHaveCount(1);
  await expect(page.getByText(/^Saved/)).toBeVisible();

  await tabTo(page, panel.getByRole("link", { name: "Backlog" }));
  await page.keyboard.press("Enter");
  await expect(page).toHaveURL(/\/backlog$/);
  await tabTo(page, panel.getByRole("link", { name: /^Notes/ }));
  await page.keyboard.press("Enter");
  await expect(editor).toHaveValue(/Call the harbor back$/);
  expect(errors).toEqual([]);
});
