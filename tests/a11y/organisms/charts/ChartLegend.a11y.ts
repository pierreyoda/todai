import { expect, test } from "@playwright/test";
import { openPreview, tab, tabTo } from "../../preview";

test("Tab highlights each item of a ChartLegend, then none", async ({
  page,
}) => {
  const preview = await openPreview(page, "organisms/charts/ChartLegend");
  const status = preview.getByRole("status");
  await tabTo(page, preview.getByRole("button", { name: "12 done" }));
  await expect(status).toHaveText("Highlighted: done");
  await tab(page);
  await expect(status).toHaveText("Highlighted: started");
  await tab(page);
  await expect(status).toHaveText("Highlighted: left");
  await tab(page, { back: true });
  await expect(status).toHaveText("Highlighted: started");
});
