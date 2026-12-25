import { expect, test } from "@playwright/test";

test("Inter comes from the application, never from Google", async ({
  page,
}) => {
  const hosts = new Set<string>();
  page.on("request", (request) => hosts.add(new URL(request.url()).hostname));
  await page.goto("/design-system?only=atoms/Button");
  await expect(page.getByRole("button", { name: "primary" })).toBeVisible();

  const loaded = await page.evaluate(async () => {
    await document.fonts.ready;
    return [...document.fonts].some(
      ({ family, status }) => family.includes("Inter") && status === "loaded",
    );
  });
  expect(loaded).toBe(true);
  expect([...hosts]).toEqual(["127.0.0.1"]);
});
