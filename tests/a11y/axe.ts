import type { Page } from "@playwright/test";
import axe, { type Result } from "axe-core";

const WCAG = ["wcag2a", "wcag2aa", "wcag21a", "wcag21aa", "wcag22aa"];

export type AxeOptions = {
  /** A selector of what to check: the whole page by default. */
  include?: string;
  /** The rules to check, by tag: `null` for all the default ones. */
  tags?: readonly string[] | null;
};

/**
 * What axe finds in the page. axe is loaded once per page: `@axe-core/playwright` loads it again, and opens another page,
 * for each analysis. The application has no frame, thus it doesn't need that.
 */
export const violationsIn = async (
  page: Page,
  { include, tags = WCAG }: AxeOptions = {},
): Promise<Result[]> => {
  if (!(await page.evaluate(() => "axe" in window)))
    await page.evaluate(axe.source);
  return page.evaluate(
    async ([selector, runOnly]) => {
      const { axe: loaded } = window as unknown as { axe: typeof axe };
      const { violations } = await loaded.run(selector ?? document, {
        resultTypes: ["violations"],
        ...(runOnly && { runOnly: [...runOnly] }),
      });
      return violations;
    },
    [include, tags] as const,
  );
};
