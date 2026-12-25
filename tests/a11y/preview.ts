import { expect, type Locator, type Page } from "@playwright/test";

export const THEMES = ["dark", "light"] as const;

/** Opens the preview of a component, e.g. `atoms/Button`: `errors` holds what it logged. */
export const openPreview = async (
  page: Page,
  name: string,
): Promise<Locator & { errors: string[] }> => {
  const errors: string[] = [];
  page.on("pageerror", (error) => errors.push(error.message));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  await page.goto(`/design-system?only=${name}`);
  const preview = page.locator(`[data-preview="${name}"]`);
  await expect(preview.locator("[data-ready]")).toBeAttached();
  return Object.assign(preview, { errors });
};

/**
 * Moves the focus as Tab does. On macOS, the Tab key of WebKit skips links and buttons unless the system says otherwise:
 * Option reverses it.
 */
export const tab = (page: Page, { back = false } = {}): Promise<void> =>
  page.keyboard.press(
    `${process.platform === "darwin" ? "Alt+" : ""}${back ? "Shift+" : ""}Tab`,
  );

/** Tabs until `target` has the focus: fails if it can't be reached. */
export const tabTo = async (page: Page, target: Locator): Promise<void> => {
  for (let i = 0; i < 40; i++) {
    if (await target.evaluate((el) => el === document.activeElement)) return;
    await tab(page);
  }
  await expect(target).toBeFocused();
};
